# Game 13 (Arkanoid v1.7 NTSC 1136): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00013). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922958 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 285 of 285 named (0 author symbols), 285 of 285 described (68 by rule, 206 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4691 of 4691 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 131946 bytes, 109 functions |
| Independent decoder cross-check (Ghidra against capstone) | 13791 of 13791 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 146980 |
| code | 47072 |
| data | 728903 |
| padding | 3 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 216 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5970 | 141 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 39 | 22 |
| Arkanoid_v1.7_NTSC_1136.hdf:Arkanoid.2#unpacked | 1 | 7566 | 109 |

## Cases handled

- Arkanoid_v1.7_NTSC_1136/Arkanoid_v1.7_NTSC_1136.hdf: hard-disk image (AmigaDOS OFS, 832 blocks): its filesystem parses and all 7 files in it are byte-identical to the extracted tree Arkanoid_v1.7_NTSC_1136_hdf, which is recovered file by file; no block outside the filesystem holds data
- Arkanoid_v1.7_NTSC_1136/Arkanoid_v1.7_NTSC_1136_hdf/ArkanoidNTSC/Arkanoid.2: high-entropy data file (8.00 bits/byte), classified as packed data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 4536 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Arkanoid.2: code lead from fmtread (131946 bytes, code), 46 of 47 windows confirmed in reference RAM at an address: recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `setup_display_copy_and_jump`: Sets up display, bitplane and blitter registers, clears the sixteen colour registers and copies a block of data into low memory.
- `xor_scramble_block_if_ok`: Calls a loader-table entry and, when that call succeeds, makes two further calls and XORs 230 bytes starting at a shared variable with a decreasing counter.
- `call_loader_entry_between_steps`: Calls one routine, then a loader-table entry at a fixed offset, then another routine.
- `xor_scramble_global_block`: XORs 230 bytes starting at a shared variable with a decreasing counter and returns 230.
- `xor_fixed_block_if_ok`: Calls a loader-table entry and, when that call succeeds, makes two further calls and XORs 230 bytes at a fixed address with a decreasing counter, returning 230.
- `invoke_via_global_pointer`: It invokes another routine, then writes a fixed value through a pointer derived from a global variable, then invokes that same routine again before returning.
- `xor_scramble_fixed_block`: XORs 230 bytes starting at a fixed address with a decreasing counter and returns 230.
- `repeat_call_count_times`: Calls one routine as many times as the count in the input word, counting down to zero.
- `repeat_call_while_counter_within`: Calls a routine repeatedly, counting up from one until the counter passes the value that routine returns.
- `fade_palette_by_ratio`: Scales each 4-bit colour component of a source table by a ratio, dividing by a value from another routine, and writes the results to the colour registers in turn.
- `wait_for_flag_edge`: Waits for the lowest bit of a shared variable to become set and then clear again, so it waits for one complete change of that flag.
- `frag_pea_bra_move_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code, then copies a fixed memory address to the stack, then adds 4 to the top of the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `check_paddle_collision_2`: Tests if a paddle collision occurs by comparing paddle and ball positions, updates a global variable with a speed value based on the comparison result, and returns.
- `update_ball_collision`: Processes ball collision detection with game elements and updates collision state flags.
- `check_paddle_collision`: Tests if a paddle is within a certain distance of a moving object in both X and Y directions, and sets a flag in a global variable when the conditions are met.
- `update_brick_hit`: Processes brick hit data by calculating coordinates, updating global storage with position and size information, and managing a linked list of brick records.
- `update_brick_coordinates`: Processes brick hit coordinates by calculating and storing position and size information in a global buffer, then updates the buffer pointer when reaching a limit.
- `handle_brick_hit`: Calculates brick hit coordinates, updates global storage with position and size information, manages a linked list, and performs graphics updates.
- `update_brick_status`: Clears a bit in a global variable and updates brick-related data using calculated coordinates, then performs a graphics update and checks input conditions before returning.
- `update_brick_graphics`: Updates brick graphics by clearing pixel bits in a pattern based on calculated coordinates and then copying pixel data from one memory area to another using precalculated offsets.
- `clear_pixel_pattern`: Clears a series of byte values in a memory pattern starting at an address calculated from input coordinates and a global table, writing zero bytes at multiple offsets within that pattern.
- `frag_move_neg_andi_jmp`: Short code fragment that copies the memory at an offset from a0 to d0, then negates d0, then masks d0 with 1023, then jumps to another point in the code.
- `frag_move_neg_subi_andi_jmp`: Short code fragment that copies the memory at an offset from a0 to d0, then negates d0, then subtracts 512 from d0, then masks d0 with 1023, then jumps to another point in the code.
- `update_game_state_flags`: Updates game state flags in memory based on comparison results between a global variable and input values, setting specific bit patterns in hardware registers and memory locations.
- `frag_tst_bgt_move_ori_rts`: Short code fragment that tests d2, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then merges 32832 into the memory at an offset from a0, then tests d3, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then merges 32784 into the memory at an offset from a0, then returns.
- `frag_move_subq_cmp_blt_ori_rts`: Short code fragment that copies a fixed memory address to d6, then subtracts 1 from d6, then compares d2 with d6, then branches if the comparison was less, then copies 65535 to the memory at an offset from a5, then merges 32800 into the memory at an offset from a0, then returns.
- `frag_tst_bgt_move_ori_rts_2`: Short code fragment that tests d2, then branches if the comparison was greater, then copies 1 to the memory at an offset from a5, then merges 32832 into the memory at an offset from a0, then returns.
- `update_object_graphics`: Updates graphics data for multiple objects by copying structured memory blocks based on flags, then processes a secondary object with detailed pattern data replication.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_ball_position`: Updates the ball's position and velocity based on collision detection and movement logic, modifying coordinates and speed components stored in the structure referenced by a0.
- `process_velocity`: Processes velocity components by adding scaled values to position coordinates and handling boundary collisions with subroutine calls, updating the structure in a0 with new position and velocity data.
- `initialize_game_objects_2`: Initializes game object data structures by setting up memory pointers, clearing counters, and processing sprite grid data while configuring DMA channels for graphics operations.
- `initialize_game_state`: Sets a global variable to a fixed value, then calls another routine and sets another global variable to a specific value.
- `setup_graphics_buffers`: Configures graphics buffer settings by clearing specific memory locations, initializing global variables, and setting up blitter operations for display rendering.
- `setup_sprite_data`: Initializes sprite data by loading word values from global variables, performing arithmetic operations on them, and calling multiple routines to process sprite rendering and collision detection.
- `initialize_sprites`: Initializes sprite data structures by clearing memory, then processes a grid of tile values to create sprite entries for active tiles.
- `process_sprite_grid`: Processes a grid of sprite data by checking flags, updating counters, and calling other routines for sprite rendering operations.
- `fill_memory_table`: Fills a memory table with pointers to rows of data, then processes input data to copy values or repeat sequences based on sign and count.
- `copy_sprite_pattern`: Copies sprite pattern data from a lookup table to target memory locations using calculated offsets and performs multiple memory writes.
- `copy_sprite_data`: Copies sprite pattern data from a lookup table to a target location, calculating offsets based on coordinates and performing multiple writes.
- `setup_blitter_operation`: Configures blitter registers for pattern generation by loading coordinates and bitmasks, then calls another routine to perform blitter operations.
- `update_pattern_coordinates`: Loads pattern generation coordinates from global variables and passes them to another routine for blitter configuration, performing this operation twice with different source addresses.
- `load_and_call`: Loads word values from two global variables, adjusts them with immediate constants, sets a register to 3, then calls another routine with these values as parameters.
- `validate_sprite_index`: Checks if a sprite index value is within valid range and calls another routine if the condition is met.
- `configure_blitter_dma`: Sets up blitter parameters for DMA operations by calculating memory addresses and calling another routine to perform the operation.
- `execute_multiple_blits`: Performs multiple blitting operations in a loop by calling another routine with calculated parameters, repeating based on a counter value.
- `frag_movem_movea_move_roxr_rts`: Short code fragment that saves registers on the stack, then copies an address to a0, then copies the memory at a0 to d0, then copies d0 to d1, then rotates d1 right through the extend flag by 8, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then restores saved registers from the stack, then returns.
- `update_paddle_position`: Updates the horizontal position of a paddle based on joystick input and boundary checks, then clears a flag bit and sets a new position value in global memory.
- `check_collision`: Checks for collisions between objects and updates position values based on comparison results, handling boundary conditions and setting flags.
- `read_joystick_input`: Reads joystick input from hardware registers, processes movement deltas, and stores computed differences to global variables for further use.
- `create_sprite_entry`: Creates a sprite entry by checking conditions, updating counters, calling a graphics routine, and storing calculated position values in memory.
- `set_sprite_flag`: Sets specific bits in sprite flags for two objects, decrements a counter, and updates memory pointers with a fixed value for both objects.
- `update_object_state`: Updates an object's state by checking a condition, calling another routine, and modifying position values based on comparison results.
- `update_player_input`: Validates input conditions and updates player-related global variables with specific values before calling other routines.
- `frag_movea_tst_beq_move_moveq_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then tests the memory at an offset from a0, then branches if the last result was zero, then copies 255 to the memory at an offset from a0, then copies 255 to the memory at an offset from a1, then loads 0 into d0, then returns, then loads 255 into d0, then returns.
- `frag_clr_move_bsr_tst_bne_add_rts`: Short code fragment that clears the memory at an offset from a0, then copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then calls another routine, then tests the memory at an offset from a0, then branches if the last result was not zero, then adds the memory at an offset from a0 to d1, then copies d1 to the memory at an offset from a0, then returns.
- `handle_game_state_transition`: Processes game state transitions by checking a global variable against multiple values and calling different routines based on the comparison results.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 255 to the memory at an offset from a0, then copies 255 to the memory at an offset from a1, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `frag_moveq_bsr_rts`: Short code fragment that loads 2 into d0, then calls another routine, then returns.
- `frag_move_lea_beq_subq_bsr_adda_dbra_rt`: Short code fragment that copies 6 to d1, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then calls another routine, then adds 62 to a0, then loops back while counting down d1, then returns.
- `initialize_collision_data`: Checks a specific memory address for a particular value and updates two structures with either of two predefined addresses based on the comparison result, then clears a word at offset 36 in both structures and sets a global variable to -1.
- `initialize_game_object`: Compares a memory address with a specific value and updates two structures with either of two predefined addresses based on the comparison result, then clears a word at offset 36 in both structures, calls a function, and sets a global variable to -1.
- `frag_movea_addq_rts`: Short code fragment that copies a fixed memory address to a0, then adds 2 to the memory at an offset from a0, then returns.
- `copy_sprite_coordinates`: Copies sprite coordinate and status data between structures while managing a counter and checking bit flags in a global variable to determine which entries to copy.
- `copy_sprite_data_3`: Copies sprite coordinate and status data from one structure to another, iterating through up to eight entries while managing a counter and decrementing a loop variable.
- `frag_bsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `frag_clr_lea_move_tst_beq_adda_dbra_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then copies 7 to d0, then tests the memory at an offset from a0, then branches if the last result was zero, then copies 1 to the memory at an offset from a0, then adds 62 to a0, then loops back while counting down d0, then returns.
- `clear_active_flags`: Tests a global variable for zero value and if not zero, updates two structures with a predefined address, clears a word at offset 36 in both structures, then clears the global variable and another related variable.
- `reset_game_timer`: Tests a global variable for zero value and if not zero, updates two structures with a predefined address, clears a word at offset 36 in both structures, then clears the global variable.
- `frag_movea_move_clr_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 255 to the memory at an offset from a0, then copies 255 to the memory at an offset from a1, then clears a fixed memory address, then returns.
- `create_sprite_entry_2`: Creates a sprite entry in memory by setting bit flags, writing coordinate data, calculating division values, and calling another routine for additional processing.
- `update_player_lives`: Validates an input parameter against a limit, checks two bit flags in memory, sets the same bit flags in two different memory locations, decrements a counter, and if it reaches zero, increments another value and calls a function.
- `frag_lea_move_tst_beq_bra_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 7 to d1, then tests the memory at an offset from a0, then branches if the last result was zero, then copies 1 to the memory at an offset from a0, then jumps to another point in the code, then adds 62 to a0, then loops back while counting down d1, then returns.
- `initialize_game_objects`: Clears and initializes multiple game object structures with specific values, including clearing word and longword fields, copying data from global variables, setting fixed values, and calculating byte offsets.
- `setup_display_buffer`: Clears two words at specific memory locations, copies values from global variables to other memory locations, and sets a word at a specific offset to zero.
- `initialize_sprite_data`: Writes predefined values to multiple memory locations, setting initial sprite properties including width, height, and various flags for three different sprite structures.
- `frag_movem_lea_suba_moveq_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then subtracts a2 from a2, then loads 41 into d0, then loads 25 into d1, then loads 5 into d2, then calls another routine, then restores saved registers from the stack, then returns.
- `setup_data_blocks`: Configures data block pointers and stores specific memory addresses in sequential locations, performing multiple operations to set up data structures for further processing.
- `process_data_segments`: Processes multiple data segments by calling a subroutine to calculate values, then stores the results into global variables at specific memory locations.
- `configure_object_parameters`: Sets up object parameters by calling multiple subroutines to process data blocks, then writes fixed values to specific memory locations and calls another routine with a parameter.
- `populate_object_table`: Populates an object table with data from global variables, clears several fields, sets specific values including a word from a global variable, and updates counters through a loop.
- `load_data_blocks`: Loads multiple data blocks by calling a subroutine to process data, then performs additional operations on specific memory locations using pointers from global variables.
- `setup_collision_data`: Sets up collision data structures by copying values from a table, storing word values to global variables, calling a subroutine to process data, and then copying multiple words from one location to another.
- `populate_object_tables`: Initializes two object tables by copying addresses and clearing specific word offsets in both tables, then populates multiple entries with data from predefined memory locations.
- `process_data_block`: Clears a series of words in memory, stores input values to specific memory locations, performs multiplication and addition operations on input data, and copies data between memory regions based on calculated offsets.
- `calculate_checksum`: Calculates a checksum by adding bytes from a data block, multiplies values from the data block to compute a total, and then iteratively adds bytes from multiple memory regions to produce a final combined result.
- `wait_for_bit_clear`: Checks if a specific bit in a data word is clear, looping until either the bit becomes clear or a counter reaches zero.
- `update_audio_and_dma`: Updates audio volume and DMA settings for four channels based on global variables and register states, then processes collision data and display configuration.
- `configure_dma_registers`: Configures DMA registers by setting specific memory locations with predefined values, performs bit operations on hardware registers, and returns immediately after completing the setup.
- `handle_collision_data`: Processes collision-related data based on flags and stores computed values to memory locations depending on the input parameters.
- `validate_object_states`: Validates object states by comparing a global counter against a threshold, then performs bit testing operations on object structures and updates various fields based on the results.
- `initialize_object_data`: Initializes object data structures by setting bit flags, copying pointers, clearing fields, and updating global counters with calculated values.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `update_active_objects`: Updates active object states by checking bit flags, setting new bit flags, decrementing a counter, and returning updated register values.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `update_brick_collision`: Updates brick collision detection state and manages projectile spawning based on game object positions and global counters.
- `update_brick_status_2`: Updates brick collision status bits based on input parameter and performs decrement operation on a global counter, then stores pointer values in memory locations.
- `update_collision_mask`: Processes pixel data from two source tables based on bit manipulation and writes combined results to a target memory location, using shift and rotate operations to determine which pixels to combine.
- `frag_movem_lea_andi_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a2, then masks d2 with 255, then copies an indexed entry from a2 to d2, then calls another routine, then restores saved registers from the stack, then returns.
- `update_collision_mask_2`: Processes pixel collision data by reading from two source tables, combining bits with OR operations, inverting the result, and writing back to a target memory location.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then returns.
- `rotate_and_process`: Rotates a 32-bit value left by four bits and processes it in a loop with a counter, setting a specific bit and calling another routine when conditions are met.
- `process_collision_data_2`: Processes collision data by reading bytes from a source pointer, calling different subroutines based on a condition, and updating parameters in a linked stack frame before returning.
- `read_collision_bytes`: Reads bytes from a buffer, processes them based on specific conditions, and advances the buffer pointer until reaching a termination marker.
- `copy_pixel_data`: Copies pixel data from one memory location to another using calculated offsets based on input coordinates and table values, repeating this operation four times.
- `copy_pixel_data_2`: Copies pixel data from a source buffer to a destination location while advancing the source pointer until it encounters a zero byte, then calls another routine with updated coordinates.
- `copy_pixel_data_3`: Copies pixel data from a source buffer to a destination location while advancing the source pointer until it encounters a zero byte, then calls another routine.
- `copy_pattern_data`: Reads pattern data from two source addresses, combines the bytes using bitwise OR, and writes the result to two destination addresses.
- `frag_move_lsl_lsr_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then shifts d0 left by 2, then shifts d1 right by d0, then copies d1 to d0, then returns.
- `process_collision_geometry`: Processes collision geometry data by calculating coordinates and dimensions, calling routines to set up blitter parameters for drawing operations, and updating global variables based on conditional checks.
- `frag_moveq_movem_bsr_addq_dbra_rts`: Short code fragment that loads 6 into d2, then loads 0 into d0, then saves registers on the stack, then loads 17 into d1, then calls another routine, then restores saved registers from the stack, then adds 1 to d0, then loops back while counting down d2, then returns.
- `update_score_and_level`: Updates game score and level values based on comparisons with threshold constants, performs binary-coded decimal arithmetic operations, and modifies global state variables accordingly.
- `calculate_collision_position`: Calculates collision position coordinates by reading from tables, performing arithmetic operations, and calling another routine with calculated parameters.
- `bcd_add_16bit`: Performs binary-coded decimal addition on 16-bit values through a series of byte-wise operations and rotates, returning the result in d0.
- `bcd_subtract_16bit`: Performs binary-coded decimal subtraction on 16-bit values using byte-wise operations with borrow handling and rotations, returning the result in d0.
- `setup_sprite_rendering`: Saves registers to the stack, calls a routine with predefined parameters, loads addresses into registers, and then calls another routine with specific values before restoring the saved registers and returning.
- `shift_collision_data`: Shifts collision detection data by moving entries from multiple tables and updates related parameters.
- `load_sprite_data`: Loads sprite-related data from various memory locations using indexed addressing, performs multiple subroutine calls with different parameters, and returns without modifying global state.
- `configure_sprite_rendering`: Sets up sprite rendering parameters by clearing a global flag, processing sprite grid data through multiple subroutine calls, and configuring blitter operations for graphics display.
- `update_sprite_position`: Updates sprite position coordinates in a local data structure by incrementing values at specific offsets, then calls routines to process sprite rendering and handle special conditions based on data comparisons.
- `update_sprite_coordinates`: Updates sprite position coordinates in a data structure by incrementing values at specific offsets, then calls another routine to process pixel data.
- `update_position_loop`: Updates position coordinates in a data structure by incrementing a value at offset -4 twice, using a loop that runs two iterations.
- `calculate_coordinate_sum`: Performs arithmetic operations on hexadecimal values using bit manipulation and rotation instructions, then calculates a coordinate sum based on indexed memory accesses and global variables.
- `convert_hex_to_bcd_string`: Converts a 32-bit hexadecimal value to a BCD string representation stored in memory, returning the length of the resulting string.
- `convert_bcd_to_decimal`: Converts a BCD-encoded value into its decimal equivalent by processing each digit and accumulating the result.
- `increment_and_check`: Increments a counter stored in a global variable and checks corresponding entries in a table, clearing or setting a flag based on the result.
- `setup_blitter_rectangle`: Configures blitter parameters for drawing rectangles by calculating dimensions and coordinates, then calls another routine to perform the actual blitting operation with specified parameters.
- `handle_dma_interrupts`: Processes DMA interrupt requests by checking channel status, updating counters, and configuring hardware registers for video display.
- `configure_dma_display`: Sets up DMA channels for video display operations, including configuring bit planes and clearing flags before enabling display.
- `compute_position_flags`: Computes position-related flags and values by combining input coordinates with bitwise operations and storing results in memory.
- `setup_display_data`: Prepares display data structures for video rendering by computing coordinates, setting up pointers, and configuring various flags based on input parameters.
- `initialize_display_buffers`: Initializes two display buffer structures with the same value by copying a 16-bit word to multiple memory locations using indexed addressing.
- `initialize_custom_registers`: Writes a global variable value to multiple custom register locations and clears color registers.
- `calculate_movement_parameters`: Processes input data to compute movement values using table lookups and bit operations, then stores results in structure fields.
- `set_movement_flags`: Checks two global variables for zero values and sets specific structure fields to one if both are non-zero.
- `update_coordinates`: Processes coordinate values by adding them to position data, performing conditional checks on global variables, and updating the structure with new coordinates.
- `process_dma_parameters_2`: Processes DMA transfer parameters by adding coordinate values, performing conditional checks on global variables, and calling a library routine with calculated parameters when certain conditions are met.
- `process_dma_parameters`: Processes DMA transfer parameters by adding coordinate values, performing conditional checks on global variables, and calling a library routine to execute the transfer before looping back to process additional data.
- `process_dma_transfer`: Processes DMA transfer parameters by adding coordinate values, performing conditional checks on global variables, and calling a library routine with updated parameters.
- `setup_blitter_pattern`: Configures blitter registers for pattern generation based on input coordinates and bitmasks, then performs multiple blitter operations to draw a pattern, updating DMA and interrupt control registers before returning.
- `frag_mulu_andi_lsr_ext_add_rts`: Short code fragment that multiplies d1 by the memory at a0 (unsigned), then masks d0 with 65520, then shifts d0 right by 3, then sign-extends d0, then adds d1 to d0, then returns.
- `setup_blitter_coordinates`: Sets up blitter coordinates and parameters by loading values from stack offsets, then calls another routine to perform blitter operations with these parameters.
- `setup_dma_blit`: Configures DMA blitting parameters using calculated values from input coordinates and direction flags, then performs a series of blits by updating blitter pointers and waiting for interrupt signals before restoring DMA and interrupt states.
- `configure_dma_blit`: Configures DMA blitting parameters using calculated values from input coordinates and direction flags, then calls another routine to execute the actual DMA transfer operation.
- `frag_move_bset_bsr_rts`: Short code fragment that copies d4 to the stack, then sets bit 3 of d4, then calls another routine, then copies the top of the stack to d4, then returns.
- `frag_move_bclr_bsr_rts`: Short code fragment that copies d4 to the stack, then clears bit 3 of d4, then calls another routine, then copies the top of the stack to d4, then returns.
- `setup_blitter_dma`: Configures blitter registers for DMA transfer operations and waits for completion interrupt.
- `frag_bset_movea_not_rts`: Short code fragment that sets bit 15 of d0, then copies d0 to a0, then inverts d0, then copies d0 to a0, then returns.
- `setup_blitter_dma_loop`: Sets up blitter DMA parameters in a loop, updating destination addresses and waiting for interrupts.
- `frag_bset_movea_not_rts_2`: Short code fragment that sets bit 15 of d0, then copies d0 to a0, then inverts d0, then copies d0 to a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `stub_return_no_work`: Consists only of a return instruction, so it does nothing when called.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_return_routine`: It is an empty routine that returns immediately without touching any data or hardware.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `do_nothing`: This routine contains no instructions and does nothing.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `do_nothing_2`: The routine contains no instructions; it does nothing and simply returns.
- `mark_empty_routine`: This routine contains no instructions and does nothing.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### Arkanoid_v1.7_NTSC_1136.hdf:Arkanoid.2#unpacked

- `initialize_system`: Initializes system hardware registers including interrupt controllers and DMA configuration, sets up coprocessor pointers, and calls multiple initialization routines to prepare the game environment.
- `copy_graphics_data`: Copies graphics data from global memory locations to specific buffer addresses using a library routine.
- `transfer_pixel_data`: Transfers pixel data between multiple memory locations, performing bit manipulation and data copying operations.
- `copy_palette_data`: Copies palette data from one memory location to another using a loop with word-sized transfers.
- `setup_dma_parameters`: Initializes DMA parameters for a graphics operation and calls a library routine to perform the transfer.
- `copy_pixel_patterns`: Copies pixel data patterns from source locations to destination buffers using multiple loops with incrementing pointers, performing byte-by-byte transfers with specific offset calculations.
- `update_pixel_buffer`: Updates pixel buffer entries at specific offsets with provided data values from multiple memory locations.
- `clear_and_load_table_data`: Clears a global variable and loads data from a table into a structure when a condition is met, then sets the global variable to a fixed value.
- `initialize_ball_entry_2`: Sets up ball entry data by configuring flags, copying position and velocity values, and invoking update routines to process the ball state.
- `check_and_execute`: Loads a function pointer from a global variable, executes it, and checks the result.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_clr_movem_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_move_clr_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address (2 times in a row), then clears a fixed memory address, then calls another routine, then copies 16 to a fixed memory address, then loads the address of a location in the code into a0, then calls another routine, then clears a fixed memory address, then returns.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 16 to a fixed memory address, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `frag_lea_bsr_rts_3`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then returns.
- `clear_object_attributes`: Clears various object attributes in two memory structures and sets specific flags when certain conditions are met.
- `set_object_flags`: Sets specific flag values in two memory structures at predetermined offsets with predefined constants.
- `loop_execute_calls`: Executes a function call up to three times while decrementing a counter, then checks conditions and branches based on results.
- `initialize_game_state_2`: Initializes game state variables by reading joystick input, calling a routine to process the input, and clearing several memory locations before setting a global flag to indicate initialization completion.
- `update_collision_mask_4`: Processes pixel collision data by reading from source tables, combining bits with OR operations, inverting the result, and writing back updated values while managing global state variables.
- `load_and_check_pointer`: Loads a pointer from a global address into a register, compares it with a value from another global address, and branches if the loaded value is greater.
- `frag_bsr_moveq_lea_rts`: Short code fragment that calls another routine (2 times in a row), then loads 100 into d0, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `initialize_brick_properties`: Initializes brick data structures with position, velocity, and timing values, then calls another routine to process the brick properties and updates global variables.
- `frag_movea_movem_rts`: Short code fragment that copies a fixed memory address to a7, then restores saved registers from the stack, then returns.
- `initialize_structures`: Sets specific memory locations in two data structures with a fixed address and clears a word-sized field in each structure.
- `update_graphics_and_flags`: Updates graphics registers, initializes multiple data structures with a common address and clears specific fields, then sets byte flags in two structures.
- `calculate_collision_data`: Processes collision-related values from a structure, performs arithmetic operations including division and bit manipulation, stores the result in a global variable, then calls another routine twice with different parameters.
- `process_collision_data_4`: Loads collision-related values from a structure, performs arithmetic operations including division and bit manipulation, and stores the results.
- `setup_blitter_patterns`: Configures blitter patterns for drawing operations by calling routines to set up DMA parameters with specific coordinates, then performs multiple blitting operations based on conditional checks.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then copies 576 to d0, then clears a fixed memory address, then loads the address of a location in the code into a0, then calls another routine, then returns.
- `setup_collision_handlers`: Prepares and invokes a collision handling routine twice with specific parameters, using addresses from predefined locations and a fixed value of -1 as the first argument.
- `setup_dma_display`: Sets up DMA display by writing to hardware registers, calling another routine for pixel pattern copying, and performing conditional checks on vertical position values.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_ori_movem_move_subq_bsr_bra`: Short code fragment that merges 32772 into the memory at an offset from a0, then saves registers on the stack, then copies d2 to d0, then copies d3 to d1, then subtracts 2 from d0, then calls another routine, then restores saved registers from the stack, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `handle_brick_collision`: Tests brick collision properties and updates brick status when conditions are met, including horizontal and vertical distance checks against specific bit patterns.
- `check_brick_collision_2`: Tests if a pixel in a brick pattern at given coordinates is set, and if so, sets a flag in a structure.
- `update_ball_collision_2`: Processes ball collision detection with game elements, adjusting velocity and position parameters based on proximity checks and threshold comparisons, then updates global state variables accordingly.
- `check_brick_collision`: Tests brick collision properties and updates brick status when conditions are met, including horizontal and vertical distance checks against brick positions.
- `update_collision_data`: Updates collision-related data in memory based on input coordinates and a status flag, then writes pixel pattern information to a global buffer.
- `update_collision_data_2`: Updates collision-related data in memory based on input coordinates and a status flag, then writes pixel pattern information to a global buffer.
- `update_brick_collision_2`: Processes brick collision data to update pixel values in two memory regions based on calculated coordinates and bit patterns, then copies data between corresponding memory locations.
- `clear_tile_pattern`: Clears pixel data in a tile pattern by writing zero bytes to multiple memory locations calculated from input coordinates, then returns.
- `update_ball_position_2`: Updates ball position and handles collision detection with walls and bricks, modifying velocity components and coordinates based on game state.
- `initialize_level_data`: Sets a global variable to point to a table, clears another global variable, initializes a structure with data from the table, and sets a flag in a global structure.
- `generate_particle_effects`: Creates particle effects by storing position and color data in a buffer, with loop control based on bit testing of input values and conditional color assignments.
- `generate_particles`: Creates particle effects by storing position and color data in a buffer, with loop control based on bit testing of input values.
- `copy_sprite_data_2`: Copies sprite data from source to destination using a loop that processes multiple entries based on dimensions stored in global variables.
- `draw_tile_pattern`: Draws tile patterns by copying pixel data from a lookup table to screen memory locations, handling 4 rows of pixels per call.
- `process_collision_data`: Processes collision data entries in a loop, calling another routine for each non-zero entry until all entries are processed.
- `update_game_state`: Updates a game state variable based on a condition check, then calls another routine if the condition is met.
- `draw_game_object`: Draws game objects using a loop that processes multiple entries, calling a graphics routine with calculated coordinates and parameters.
- `frag_movem_movea_move_roxr_rts_2`: Short code fragment that saves registers on the stack, then copies an address to a0, then copies the memory at a0 to d0, then copies d0 to d1, then rotates d1 right through the extend flag by 8, then copies d0 to a fixed memory address, then copies d1 to a fixed memory address, then restores saved registers from the stack, then returns.
- `update_paddle_position_2`: Updates the horizontal position of a paddle based on joystick input and boundary checks, while managing collision detection with game elements and setting flags for subsequent processing.
- `read_joystick_input_2`: Reads joystick input from hardware registers, calculates movement deltas, and stores results in global variables for further processing.
- `update_game_object`: Updates game object state by checking conditions, modifying flags, calling a graphics routine, and updating coordinates and pointers based on object type.
- `set_active_flag`: Sets a bit in two global variables based on a register value, then updates related data structures and decrements a counter.
- `check_and_update_position`: Checks if a global variable is less than or equal to a modified value from a structure, and if so, sets a bit in the structure and updates another value in the structure.
- `initialize_ball_entry`: Initializes ball entry data by setting flags, copying position and velocity values, and calling update routines to process the ball state.
- `update_brick_data_2`: Processes brick data structures by iterating through them, copying specific word values from source to destination locations, and updating counters based on conditional logic.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (4 times in a row), then returns.
- `initialize_screen_elements`: Initializes screen elements by clearing a global variable, looping through memory locations, and setting specific flags based on conditions.
- `clear_active_objects`: Checks a global variable and if non-zero, writes a fixed value to specific offsets in two structures, clears a counter in each structure, and then clears the global variable and another related variable.
- `clear_alternate_objects`: Checks another global variable and if non-zero, writes a different fixed value to specific offsets in two structures, clears a counter in each structure, and then clears the global variable.
- `frag_movea_move_clr_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 255 to the memory at an offset from a0, then copies 255 to the memory at an offset from a1, then clears a fixed memory address, then returns.
- `initialize_brick_data`: Initializes brick data structures with position, velocity, and timing values, then calls a subroutine to process the brick properties.
- `clear_brick_structure`: Clears and initializes multiple brick structure fields with default values including coordinates, flags, and timing data.
- `initialize_graphics_data`: Saves registers to the stack, initializes several words in a fixed memory location with zero, copies values from global variables to specific offsets, and then restores the registers.
- `initialize_collision_data_2`: Saves registers to the stack, writes fixed values to multiple memory locations at specific offsets, clears certain words in those locations, and then restores the registers.
- `process_sprite_data`: Processes sprite data by calling a subroutine with specific parameters to handle sprite rendering and positioning.
- `initialize_sprite_tables`: Initializes sprite table entries by copying data from source addresses and storing specific values in designated memory locations.
- `initialize_data_blocks`: Initializes multiple data blocks by calling helper routines to process structures, storing results in global variables, and managing register contents during the operation.
- `setup_sprite_attributes`: Sets up sprite attributes including position, flags, and timing values by calling initialization subroutines and storing computed results.
- `initialize_sprite_frames`: Initializes sprite frame data by copying source addresses, calling a subroutine to process sprite data, and setting various frame properties.
- `setup_sprite_animation`: Sets up sprite animation data by processing multiple sprite entries, copying attribute values, and storing computed results in memory.
- `populate_object_tables_2`: Copies data from fixed addresses into structures pointed to by global variables, uses a loop to populate arrays with calculated values, and sets specific word values in multiple locations.
- `process_data_structure`: Saves registers to the stack, clears a series of words in a structure, stores parameters in specific offsets, performs multiplication and addition operations, and copies data between memory regions.
- `calculate_checksum_2`: Calculates a checksum by summing bytes from a data structure and nested arrays, storing the result in two 32-bit registers before returning.
- `update_game_objects`: Updates game object states including audio volumes, positions, and sprite attributes while managing object lifecycle and DMA configurations.
- `update_game_object_2`: Updates game object data based on input parameters, storing values in tables referenced by global variables and handling conditional logic for different object states.
- `allocate_and_initialize_slot`: Checks a global counter against 4, then scans two structures (pointed to by pointers from global variables) for the first slot whose bit is clear in a status byte at offset 310.
- `deallocate_slot_and_decrement_count`: Takes a slot index in d0, checks it is less than 4, then verifies that bit at offset 310 is set in both structures pointed to by global pointers.
- `update_brick_collision_3`: Updates brick collision detection state and manages projectile spawning based on game logic.
- `update_brick_collision_4`: Processes brick collision detection for two brick rows, updates collision flags and decrementing a counter, then initializes new brick objects with specific properties.
- `update_collision_mask_3_2`: Processes pixel collision data by reading from two source tables, combining bits with OR operations, inverting the result, and writing back.
- `update_collision_mask_3`: Processes pixel collision data by reading from two source tables, combining bits with OR operations, inverting the result, and writing back to a target memory location.
- `frag_lea_bsr_rts_4`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_5`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then returns.
- `rotate_and_execute`: Rotates a 32-bit value left by four bits and executes a function pointer for each bit set in the rotated value, incrementing a counter until it reaches zero.
- `process_collision_data_3`: Reads pixel collision data from two source tables, combines bits using OR operations, inverts the result, and writes it back.
- `process_collision_entry`: Reads three bytes from a table, processes them in a loop until finding a null terminator, and calls another routine for each entry.
- `copy_pixel_pattern`: Copies a pixel pattern from one memory location to another using multiplication and bit shifting for coordinate calculations, repeating the operation four times with incrementing pointers.
- `copy_pattern_loop`: Processes a sequence of bytes from a source pointer, copying each byte to a global variable and calling another routine with incremented coordinates until a null terminator is encountered.
- `copy_pattern_sequence`: Copies a sequence of bytes from a source pointer to a global variable while calling another routine with incremented coordinates.
- `render_block_collision`: Processes pixel collision data from two source tables, combines bits using OR operations, inverts the result, and writes it back to memory locations determined by bitplane calculations.
- `frag_moveq_movem_bsr_addq_dbra_rts_2`: Short code fragment that loads 6 into d2, then loads 0 into d0, then saves registers on the stack, then loads 17 into d1, then calls another routine, then restores saved registers from the stack, then adds 1 to d0, then loops back while counting down d2, then returns.
- `update_ball_velocity`: Updates ball movement parameters based on collision detection and velocity thresholds, modifying position and speed values in a data structure while incrementing a counter.
- `calculate_collision_position_2`: Calculates collision position coordinates by reading from tables, performing arithmetic operations, and calling another routine with calculated parameters to process collision detection.
- `bcd_add_words`: Performs binary-coded decimal addition on word-sized values across multiple byte operations, adjusting intermediate results and combining them into a final 32-bit result.
- `process_collision_data_5`: Reads pixel collision data from two source tables, combines bits using OR operations, inverts the result, and writes it back.
- `initialize_collision_data_3`: Clears a word-sized memory location, then performs multiple calls to another routine with specific parameters including addresses from fixed locations and counters.
- `process_ball_collision`: Updates ball collision state and position data, then performs pixel-level collision checks against two display areas before returning.
- `update_paddle_positions`: Updates the horizontal position of two paddle structures by incrementing their x-coordinate values, then returns to the caller.
- `convert_number_to_string`: Converts a 32-bit value into a decimal string representation, storing the result in memory and returning the length of the string.
- `update_sprite_dma`: Configures DMA settings for a sprite using data from a structure, updates sprite position and attributes in custom hardware registers, and manages bit flags in a global variable.
- `update_brick_data`: Processes brick coordinates and updates corresponding data structures in memory based on game state, then returns the original coordinates.
- `update_brick_properties`: Calculates and stores brick movement and collision properties based on input data, including horizontal speed, vertical position, and animation frame, then updates related structure fields.
- `initialize_ball_velocity`: Sets the ball's horizontal and vertical velocity components to one, initializes a counter at offset 38, and updates a status flag at offset 12 of the structure pointed to by a0.
- `blit_block_pattern`: Configures bitmap block transfer parameters for rendering a pattern of blocks, sets up hardware registers for bitplane operations, and performs multiple block transfers with alternating patterns based on input coordinates and dimensions.
- `frag_bset_movea_not_rts_3`: Short code fragment that sets bit 15 of d0, then copies d0 to a0, then inverts d0, then copies d0 to a0, then returns.
