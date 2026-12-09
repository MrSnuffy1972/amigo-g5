# Game 3628 (fighting soccer (1990)(activision)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03628). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (949392 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 819 raw-word lines |
| Functions named and described | pass, 277 of 277 named (0 author symbols), 277 of 277 described (101 by rule, 176 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 6032 of 6032 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9236 of 9236 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 12778 |
| code | 34260 |
| data | 885936 |
| padding | 34 |
| unused | 16384 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Fighting Soccer (1990)(Activision).adf:bootblock | 1 | 14 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8798 | 255 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 424 | 20 |

## Cases handled

- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: custom-format (non-DOS) disk, 1726 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 5743 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 289 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target, 1 branch displacement, 1 displacement
- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: blocks 22-22 (bytes 11264-11776) outside the filesystem hold data, not code (opcode density 0.039, entropy 3.94)
- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: blocks 24-120 (bytes 12288-61952) outside the filesystem hold data, not code (opcode density 0.014, entropy 4.98)
- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: blocks 122-130 (bytes 62464-67072) outside the filesystem hold data, not code (opcode density 0.026, entropy 4.73)
- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: blocks 147-996 (bytes 75264-510464) hold 16 packed streams (BK: ByteKiller, C: Compact) found by scanning, 86% of the bytes
- fighting soccer (1990)(activision)/Fighting Soccer (1990)(Activision).adf: blocks 1000-1008 (bytes 512000-516608) outside the filesystem hold data, not code (opcode density 0.011, entropy 5.03)
- 2 packed track region(s), 388096 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Fighting Soccer (1990)(Activision).adf:bootblock

- `frag_lea_movea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a fixed memory address into a6, then copies a6 to a4, then copies 511 to d0, then copies the memory at a5 (advancing a5) to the memory at a6 (advancing a6), then loops back while counting down d0, then jumps to the address in a4.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 65536 to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_clr_rts_cmpi_blt`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns, then compares a fixed memory address with 2, then branches if the comparison was less, then clears a fixed memory address, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies 16 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then masks d0 with 16, then branches if the last result was zero, then returns.
- `swap_variables`: Exchanges values between pairs of global variables and stores certain variable contents to fixed memory offsets.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (cmp.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_8`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_9`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_10`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `copy_globals`: Copies global variables to themselves and performs a bitwise NOT operation on one of them, then returns.
- `fill_memory_blocks`: Fills memory blocks with values from a table, first incrementing addresses by 162, then decrementing them back to their original positions.
- `update_buffer_with_condition`: Updates a buffer byte by adding values from a table and a register, with conditional calls to another routine when a global variable is not equal to 99.
- `conditional_calls`: Performs conditional calls to another routine when a global variable is not equal to 99, then returns.
- `check_and_loop`: Reads a global variable and if not equal to 99, calls another routine four times before returning.
- `copy_word_table_entries`: Copies word values from a table into memory locations pointed to by a register, using an index multiplied by sixteen.
- `frag_lea_moveq_not_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 39 into d0, then inverts the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then copies 0 to a fixed memory address, then returns.
- `process_player_positions`: Processes player coordinate data by dividing word values by ten, then passes the results along with memory addresses to another routine for further handling.
- `process_short_table_entries`: Processes short values from a table by shifting them left, storing the result in one location and a modified version in another, then returns.
- `update_counters_and_conditions`: Updates counters based on multiple conditions, modifies global variables when certain thresholds are met, and calls another routine before returning.
- `blit_sprite_rows`: Performs multiple bit-block transfers to draw sprite rows by loading source addresses from a table and setting up transfer parameters including size, control words, and destination pointers.
- `process_input_bits`: Processes bits from a global variable by masking and shifting, then stores the result in multiple locations and returns.
- `read_joystick_port_0`: Reads joystick port 0 data, processes button states, updates counters based on conditions, and writes a byte to memory before returning.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then returns.
- `read_joystick_port_1`: Reads joystick port 1 data, processes button states, updates counters based on conditions, and writes a byte to memory before returning.
- `wait_for_vblank`: Waits for vertical blank by polling a hardware register until a counter reaches zero, then returns.
- `frag_move_ror_dbra_clr_rts`: Short code fragment that copies the status register to the stack, then copies 65535 to a fixed memory address, then copies d0 to the stack, then copies 65535 to d0, then rotates d0 right by 8, then loops back while counting down d0, then copies the top of the stack to d0, then clears a fixed memory address, then copies the top of the stack to the status register, then returns.
- `initialize_graphics_dma`: Configures graphics DMA channels by setting up control registers, clearing display buffers, and initializing sprite-related data structures.
- `update_sprite_animation`: Reads sprite animation data from a table based on input coordinates, updates sprite position fields in a structure, and calculates new sprite pointers using bit shifts and additions before calling another routine to process the updated data.
- `update_sprite_position_2`: Updates sprite position coordinates by reading from a table and adding calculated values, then calls another routine to process the updated coordinates.
- `calculate_sprite_offset`: Calculates sprite offset values based on input parameters and global state, then stores the results in multiple memory locations before calling a final processing routine.
- `fall_through_entry_11`: Entry point part-way through straight-line code: runs one instruction (sub.b) and then falls through into the code that follows, with no return of its own.
- `initialize_sprite_data`: Sets up sprite-related fields in a data structure, including clearing a word field, copying pointers, loading word values from memory locations, and performing bit operations on a global variable before storing the results at specific offsets.
- `frag_btst_bne_tst`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then tests bit 4 of the memory at an offset from a0, then branches if the last result was not zero.
- `frag_bsr`: Short code fragment that calls another routine.
- `update_sprite_position`: Updates sprite coordinates based on input values and global variables, then stores the resulting position and related data into a structure pointed to by a6.
- `copy_graphics_data`: Copies 32 sets of eight 32-bit values from a memory location offset by 512 bytes from a3 into a memory area pointed to by a2, with each set being duplicated four times consecutively.
- `validate_coordinates`: Checks if two coordinate values from a structure fall within specific ranges and updates a global variable with a processed value when they do.
- `frag_addq_move_rts`: Short code fragment that adds 4 to a7, then copies the memory at an offset from a0 to a fixed memory address (2 times in a row), then returns.
- `fall_through_entry_12`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `process_input_range`: Validates input coordinates against boundary conditions and performs arithmetic operations on them before storing the result in a global variable.
- `initialize_graphics_data`: Sets up various graphics-related registers and memory locations with predefined values using offsets from two different base pointers.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_moveq_or_dbra_move_rts`: Short code fragment that loads 255 into d0, then merges d0 into d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `update_sprite_position_3`: Calculates and updates sprite position values based on input parameters and global state, storing intermediate results in memory locations before returning.
- `calculate_sprite_offset_2`: Computes sprite position offsets based on input parameters and global state, then stores the results in memory locations before returning.
- `update_player_movement`: Updates player sprite coordinates based on input values and global variables, then stores the resulting position and related data into a structure.
- `store_and_process_input`: Stores a value from the input register into a global variable and passes a right-shifted version of that value to another routine.
- `setup_graphics_blitting`: Configures blitter registers with specific patterns and coordinates for graphics processing, then calls additional routines to complete the setup.
- `apply_bitmask`: Applies bitwise AND and OR operations between data values and masks, updating memory locations through pointer arithmetic.
- `frag_move_ori`: Short code fragment that copies a location in the code to the memory at a0, then copies the memory just below a2 (moving a2 down) to a fixed memory address, then merges 50 into d0, then merges 90 into d0, then merges 130 into d0, then merges 90 into d0, then merges 130 into d0, then merges 0 into d0.
- `update_sprite_pattern`: Processes two input values to determine pattern offsets and updates sprite data at multiple memory locations using bit manipulation operations.
- `set_bit_pattern`: Sets specific bit patterns in two memory areas based on a shift value from a register, using bitwise OR operations with precomputed masks.
- `setup_pixel_processing`: Configures pixel processing by setting a target address in a global variable and iterates through a table of word values, calling another routine for each pair of values until encountering a negative value.
- `process_pixel_mask`: Processes pixel data by performing bitwise operations on memory addresses calculated from input coordinates, applying mask patterns to modify pixel values in four separate memory regions.
- `process_pixel_data`: Processes pixel data by performing bitwise AND and OR operations on data pointed to by multiple address registers, with each operation affecting four consecutive words of data.
- `modify_color_values`: Modifies color values by combining bitwise AND and OR operations on data from multiple sources, with some operations applied to specific word offsets in the target memory regions.
- `frag_bsr_jsr`: Short code fragment that calls another routine (4 times in a row).
- `set_color_register`: Reads vertical position data from a hardware register, compares it to a threshold value of 110, and writes a color value to another hardware register based on the comparison result.
- `validate_collision_conditions`: Checks collision-related conditions by comparing values from global variables against specific thresholds, and when conditions are met, calls another routine twice with different parameters.
- `update_collision_masks`: Processes collision data by reading from a table and updating mask values in memory based on bitwise operations with negated and combined flags, then advances to the next entry in the table.
- `initialize_game_dma`: Configures graphics DMA channels by setting up control registers, clearing display buffers, and initializing sprite-related data structures.
- `frag_moveq_lea_move_dbra_rts`: Short code fragment that loads 255 into d7, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then copies d7 to the memory at a0, then copies the memory at a1 to the memory at a0, then copies d7 to the memory at a2, then loops back while counting down d7, then returns.
- `update_object_state`: Updates an object's state based on its properties and performs position calculations, then increments a counter and masks it to seven bits.
- `initialize_collision_flags`: Sets collision detection flags in two structures and initializes a pointer to a global table, then searches through the table for entries with non-zero values.
- `check_collision`: Tests for collision between two objects by comparing their coordinates against threshold values, and returns a value based on a lookup table.
- `update_position_bounds`: Adjusts position values with smoothing and clamps them within specified minimum and maximum bounds for both X and Y coordinates.
- `set_movement_flags`: Clears movement flags in multiple structures and sets a specific flag byte based on various conditions related to object states.
- `update_object_states`: Updates object states by performing bitwise operations on a global variable, then repeatedly calls another routine while decrementing a counter, processing data in a loop structure.
- `decrement_counter_2`: Loads a word value from a global variable, checks if it's zero, and decrements it if not.
- `check_collision_2`: Checks for collision conditions between game objects by comparing coordinates and status flags, then updates global rendering parameters based on the results.
- `frag_lea_moveq_btst_bne_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 11 into d0, then tests bit 2 of the memory at an offset from a0, then branches if the last result was not zero, then copies d0 to the memory at an offset from a0, then loops back while counting down d0, then returns.
- `interpolate_lookup_values`: Performs lookup operations on a table using indexed values, multiplies results by a parameter, and returns the computed values as a 64-bit result.
- `update_animation_state`: Updates animation state by decrementing a counter and handling frame transitions, then performs coordinate calculations and updates hardware registers.
- `frag_movea_bsr_move_bpl`: Short code fragment that copies a location in the code to a0, then calls another routine, then copies a location in the code to a0, then calls another routine, then copies a fixed memory address to d0, then branches if the last result was not negative, then copies a location in the code to a0.
- `activate_object_state`: Checks multiple conditions related to object state and input, then sets specific flags and writes values to hardware registers when conditions are met.
- `process_game_logic`: Processes game logic by checking multiple conditions involving memory values and flags, performing calculations based on coordinates and global variables, then calling other routines to update state and handle collisions.
- `frag_move_rts_2`: Short code fragment that copies 34676 to a fixed memory address, then copies 34698 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 65535 to a fixed memory address, then copies an address to a fixed memory address, then copies 753 to a fixed memory address, then copies 428 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 34736 to a fixed memory address, then copies 34758 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 65535 to a fixed memory address, then copies an address to a fixed memory address, then copies 753 to a fixed memory address, then copies 428 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 34812 to a fixed memory address, then copies 34834 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 65535 to a fixed memory address, then copies an address to a fixed memory address, then copies 5649 to a fixed memory address, then copies 428 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 34910 to a fixed memory address, then copies 34928 to a fixed memory address, then copies a location in the code to a fixed memory address, then copies 65535 to a fixed memory address, then copies an address to a fixed memory address, then copies 5649 to a fixed memory address, then copies 428 to a fixed memory address, then returns.
- `setup_render_parameters`: Initializes various rendering parameters by copying addresses and values to global variables, including setup for display list entries.
- `clear_object_flags`: Clears specific flags in a table of objects when certain conditions are met, including clearing movement flags and setting a bit in the object's state.
- `process_object_frames`: Processes object frames in a loop, updating counters and calling another routine to handle position calculations, with conditional logic based on frame values.
- `calculate_screen_position`: Computes a screen position value by combining various hardware register values with table indices and multipliers, then stores the result back to a register.
- `validate_screen_position`: Validates screen position conditions by checking multiple flags and registers, then calls another routine to calculate a value and sets a bit if the result exceeds a threshold.
- `initialize_screen_elements`: Initializes screen elements by setting up pointers in a data structure, clearing specific memory locations, and iterating through nested loops to configure multiple entries with function pointers and offsets.
- `update_position_counter`: Updates a position counter by adding fifty, then clears it when it reaches four hundred, returning a value from a global variable.
- `check_collision_distance`: Calculates the squared distance between two structures and updates collision flags if the distance exceeds a threshold.
- `update_game_state_3`: Updates game state variables based on conditional checks and calculations involving global data, then returns an integer result.
- `frag_sub_bpl_neg_mulu_add_rts`: Short code fragment that subtracts the memory at an offset from a0 from d0, then branches if the last result was not negative, then negates d0, then subtracts the memory at an offset from a0 from d1, then branches if the last result was not negative, then negates d1, then multiplies d0 by d0 (unsigned), then multiplies d1 by d1 (unsigned), then adds d1 to d0, then returns.
- `calculate_coordinates`: Calculates coordinate values by performing arithmetic operations and table lookups, then stores the results in memory locations with bit manipulation.
- `set_collision_flags`: Sets collision flags and updates various registers based on screen position validation, then initializes specific hardware values for collision handling.
- `clear_struct_fields`: Clears four 16-bit fields in a data structure, advancing through memory by 320 bytes each iteration for two repetitions.
- `initialize_distance_pairs`: Initializes distance pair values in two tables with specific indices and performs conditional updates based on comparison results.
- `update_distance_pairs`: Updates distance values between two sets of coordinates and their corresponding indices in separate tables, then performs sorting on the distance values using another routine.
- `sort_pairs`: Performs a series of comparisons and swaps on pairs of values in two arrays, continuing until no more swaps occur.
- `decrement_timer`: Decrements a timer value stored at a global location and sets it to another value when the timer reaches zero.
- `loop_and_toggle`: Performs a loop of 49 iterations, calling multiple routines each time, and toggles a bit in a data structure before returning.
- `initialize_coordinates`: Clears specific word-sized memory locations and sets a global variable to negative one, then calculates coordinate values using table lookups and stores them in memory locations.
- `calculate_coordinates_2`: Calculates coordinate values by performing arithmetic operations including table lookups and additions, then stores the results in specific memory locations.
- `update_object_state_2`: Checks a condition and updates multiple memory locations with specific values when the condition is met, then clears a global variable and sets predefined values in other memory locations.
- `scale_and_store_coordinates`: Reads two 16-bit values from a table using an index, scales them with a fixed-point multiplication, adds offset values from a structure, and stores the results to two global variables.
- `process_input`: Checks conditions based on memory values and performs calculations using a lookup table, storing results at fixed memory addresses.
- `decrement_counter`: Decrements a global counter and returns its previous value, or performs several clear operations on structure fields when certain conditions are met.
- `boundary_check`: Performs boundary checks on position coordinates and calls other routines to update state variables based on the results of these checks.
- `frag_move_rts_6`: Short code fragment that copies a location in the code to a fixed memory address (2 times in a row), then returns.
- `update_state`: Updates game state variables based on boundary checks and increments counters when certain conditions are met.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0.
- `handle_collision`: Checks for collision conditions between objects and updates memory locations with specific values when conditions are satisfied.
- `update_animation_state_2`: Updates an animation state counter and handles conditional logic based on global variables, including modifying a counter and setting flags in a structure.
- `bit_operation`: Processes bit operations on a global variable and updates it based on comparison results with other values, or modifies a counter in certain conditions.
- `validate_position`: Validates position coordinates against boundary limits and updates multiple game state variables accordingly.
- `update_bounds`: Updates boundary values in a data structure based on comparison results, cycling through array elements with specific offset increments.
- `validate_and_adjust_coordinates`: Checks if a coordinate value falls within specific bounds and adjusts it based on comparison with another value, then updates related global variables.
- `adjust_coordinates`: Adjusts coordinate values by adding or subtracting five, performs bitwise AND operations, and stores fixed values at memory locations.
- `position_constraint`: Enforces position constraints by clamping a coordinate value between specific bounds, then loads data from a table into a global variable and calls another routine.
- `update_counters`: Updates counter variables based on conditional checks and bitwise operations, modifying values in memory with modulo arithmetic.
- `collision_detection`: Detects collisions based on multiple conditions involving structure fields and coordinates, then sets specific values in global variables before calling another routine.
- `process_animation_frames`: Processes animation frame data for 12 object instances, executing up to four animation commands per instance before updating pointers and advancing to the next object.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_movea_rts`: Short code fragment that jumps to another point in the code, then copies the memory at a1 to a1, then returns, then copies the memory at a1 (advancing a1) to a2, then jumps to the address in a2, then returns.
- `frag_tst_bne_btst`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a0, then branches if the last result was not zero.
- `angle_calculation`: Calculates an angle value by performing arithmetic operations on coordinate differences and using the result as an index into a lookup table to set a field in a structure.
- `normalize_coordinates`: Performs iterative right shifts on two input values until they fall below seven, then uses the final shifted values as an index into a lookup table to retrieve and return a byte value.
- `validate_collision_distance`: Performs distance calculations between coordinates and compares them against threshold values, returning early if the distance is within bounds, otherwise updating object state and performing random number operations.
- `adjust_vertical_position`: Adjusts the vertical position of an object based on global thresholds and status flags, with conditional modifications to movement and state variables.
- `clear_field`: Clears a specific field in a structure based on position boundary checks, but does nothing when certain conditions are not met.
- `initialize_game_variables`: Clears specific global variables and sets multiple word-sized values in memory locations, including coordinates and flags.
- `initialize_game_state`: Clears a global variable, sets multiple word values in global memory locations, and calls two routines to finalize initialization.
- `initialize_structure`: Clears a large memory block to zero, initializes various fields of a data structure with specific values including coordinates, flags, and pointers, then sets additional fields based on a global variable's value.
- `frag_ori_subi_move`: Short code fragment that merges 3 into d1, then subtracts 17 from the memory at a3, then copies an indexed entry from a1 to d0, then copies the memory just below a3 (moving a3 down) to d2, then copies the memory just below a1 (moving a1 down) to d1.
- `rotate_bits`: Cycles bits between two word registers through a series of rotate operations, alternating between left and right rotations on each register for a total of 16 bit movements.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `bit_rotation`: Performs bit rotation operations on data from multiple lookup tables and writes the results to memory locations starting at a fixed address.
- `frag_lea_moveq_subi_lsl_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 31 into d0, then subtracts 8192 from the memory at a0, then shifts  left by the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 24 into d0, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_moveq_clr_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 11 into d0, then clears the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then loops back while counting down d0, then loads the address of a location in the code into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `copy_sprite_data`: Copies sprite-related data from multiple source tables to corresponding destination tables, processing 16 and 51 entries in two separate loops with structured data movement.
- `initialize_game_object`: Initializes game object coordinates and flags based on input parameters, clears specific memory locations, and sets boundary values for object positioning.
- `update_game_boundary_2`: Compares a global variable against a threshold value and sets a bit in memory when the condition is met.
- `update_game_boundary`: Checks a global variable against a threshold and updates memory locations with specific values when the condition is met, then performs multiple coordinate calculations and updates.
- `frag_movea_tst_bne_move_rts`: Short code fragment that copies a location in the code to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 30 to a fixed memory address, then returns.
- `frag_movea_tst_bne_move_rts_2`: Short code fragment that copies a location in the code to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 30 to a fixed memory address, then returns.
- `frag_movea_tst_bne_move_rts_3`: Short code fragment that copies a location in the code to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 30 to a fixed memory address, then returns.
- `update_game_state`: Checks a condition against a global variable and updates multiple memory locations with specific values when the condition is met, then clears some registers and returns.
- `set_flags_and_values`: Sets specific bits in two memory locations and writes predefined word values to corresponding memory addresses, then returns.
- `validate_coordinates_2`: Compares two coordinate differences with a fixed threshold value of 15 and continues looping until both differences fall within this range, then returns.
- `value_update`: Updates two global variables with minimum values from random number generation, then adds fixed offsets to these variables and returns.
- `frag_move_tst_bne_beq_rts`: Short code fragment that copies the status register to the stack, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then copies the top of the stack to the status register, then returns.
- `clamp_coordinates`: Clamps two coordinate values between specified minimum and maximum thresholds using conditional jumps and moves.
- `set_boundary_coordinates`: Loads boundary values into memory locations pointed to by adjusted pointers, calls another routine with these values, and stores the results back to memory.
- `coordinate_validation`: Validates coordinate values against boundary limits by repeatedly adjusting them until they fall within acceptable ranges, then performs additional checks before returning.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 11 into d0, then clears the memory at an offset from a0 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `frag_lea_moveq_move_bsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 11 into d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `copy_memory_blocks`: Copies data between memory locations using a loop of 8000 iterations, then calls several graphics and DMA initialization routines.
- `perform_bitwise_operations`: Executes nested loops performing bitwise NOT, AND, and OR operations on memory locations with specific offsets, then returns.
- `initialize_game_objects`: Initializes game object states by setting up sprite pointers, clearing flags, and calling multiple initialization routines with different parameters.
- `initialize_sprite_data_2`: Copies coordinate data from a source table to two sprite structures, updates their positions with offset values, and handles conditional position adjustments based on a global variable.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `jump_to_frag_move_bra_2`: Jump stub: passes control straight on to frag_move_bra_2.
- `frag_move_bra_2`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `handle_interrupt_context`: Saves registers to stack, performs memory operations involving pointers and data swapping, then restores registers and returns from interrupt.
- `initialize_game_variables_2`: Clears specific global variables and sets multiple word-sized values in memory locations, including coordinates and flags.
- `setup_game_dma_channels`: Configures graphics DMA channels by setting up control registers, clearing display buffers, and initializing sprite-related data structures.
- `frag_move_or_andi_beq_add_movea_jmp`: Short code fragment that copies a fixed memory address to d0, then merges a fixed memory address into d0, then masks d0 with 128, then branches if the last result was zero, then copies a location in the code to d0, then adds d0 to d0 (2 times in a row), then copies a location in the code to a0, then jumps to the address in a0.
- `frag_bset_bne_addq_rts`: Short code fragment that sets bit 0 of a fixed memory address, then sets bit 1 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_bset_bne_addq_rts_2`: Short code fragment that sets bit 0 of a fixed memory address, then sets bit 1 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_bset_bne_addq_rts_3`: Short code fragment that sets bit 0 of a fixed memory address, then sets bit 1 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_bset_bne_addq_rts_4`: Short code fragment that sets bit 0 of a fixed memory address, then sets bit 1 of a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_bset_bne_clr_move_rts`: Short code fragment that sets bit 0 of a fixed memory address, then sets bit 1 of a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address (3 times in a row), then copies 99 to a fixed memory address, then returns.
- `update_animation_frame`: Checks flags and decrements/increments a counter, calls a function with the counter value, copies data from a table to memory locations, and returns.
- `initialize_game_state_2`: Initializes global game variables, configures DMA control registers, and sets up graphics display buffers.
- `execute_function_table`: Selects and executes a function from a table based on a global variable, then copies 16 words from one memory location to another.
- `set_debug_values`: Shifts a value in a register right by one bit, sets multiple global variables to specific byte values, and returns the modified register value.
- `initialize_global_variables`: Writes predefined word values to multiple global memory locations and returns.
- `initialize_game_vars`: Sets multiple global variables to specific word values and clears certain memory locations.
- `reset_game_vars`: Clears several global variables and assigns new word values to various memory locations.
- `copy_and_decrement`: Copies data from one memory area to another, then performs decrement operations on word values based on bit masks.
- `copy_and_increment`: Copies data between memory areas and performs increment operations on word values depending on bit comparisons.
- `bitwise_pattern_write`: Writes pattern data to a memory location using bitwise AND and OR operations with rotated values based on bit positions.
- `frag_move_bsr_rts`: Short code fragment that copies 40 to a fixed memory address, then calls another routine, then returns.
- `coordinate_transform`: Performs coordinate transformations by calling another routine with different parameter combinations.
- `frag_movem_bsr_add_subq_bne_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds d4 to d0, then adds d5 to d1, then subtracts 1 from d6, then branches if the last result was not zero, then returns.
- `bitwise_pattern_merge`: Merges pattern data using bitwise operations and rotates values before applying AND/OR operations to memory locations.
- `rotate_and_store`: Rotates bits through multiple iterations and stores results in a table, handling carry propagation during rotation.
- `process_input_data`: Copies a byte value to a global variable, calculates an address using multiplication and addition operations, then processes data in a loop until encountering a zero byte.
- `process_bitwise_operations_2`: Selects a jump address based on a bit test, performs a loop of bitwise operations using that address, then increments a pointer before returning.
- `conditional_bitwise_operation`: Performs conditional bitwise operations on data from memory using dynamically calculated jump addresses based on bit shifts.
- `process_bitwise_operations`: Processes two bitwise operations using values from a table indexed by a global variable's upper and lower nibbles, then decrements a loop counter.
- `frag_and_rts`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_or_and_rts`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_and_or_rts`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_2`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_2`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_3`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_3`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_4`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_4`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then returns.
- `frag_or_and_rts_5`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then returns.
- `frag_and_or_rts_5`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then returns.
- `frag_or_and_rts_6`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then returns.
- `frag_and_or_rts_6`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then returns.
- `frag_or_and_rts_7`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then returns.
- `frag_and_or_rts_7`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (3 times in a row), then returns.
- `frag_or_rts`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then returns.
- `bitwise_memory_update`: Updates memory locations with bitwise AND operations using rotated values from input registers.
- `rotate_and_combine`: Rotates two word values right by 8 bits and performs bitwise operations on memory locations with the rotated values, storing results at specific offsets from a base address.
- `rotate_and_mask`: Rotates two word values right by 8 bits and applies bitwise AND operations to memory locations with one value while ORing with another, storing results at specific offsets from a base address.
- `rotate_and_or`: Rotates two word values right by 8 bits and performs bitwise OR operations on memory locations with the first value while applying AND operations with the second, storing results at specific offsets from a base address.
- `rotate_and_mask_or`: Rotates two word values right by 8 bits and applies bitwise AND operations to memory locations with one value while ORing with the other, storing results at specific offsets from a base address.
- `update_collision_masks_2`: Updates collision detection masks for two game objects by combining bit patterns from registers with existing mask values at specific offsets, then performs the same operation on a second set of offsets.
- `update_pixel_mask`: Updates pixel mask bits in two memory locations using bitwise AND and OR operations with data from two registers, then repeats the same operations on a second memory location.
- `update_pixel_data`: Updates pixel data at multiple memory locations using bitwise OR and AND operations with values from two registers, then returns.
- `update_pixel_mask_2`: Updates pixel mask data at multiple offsets in a memory block using bitwise AND and OR operations with rotated register values, then returns.
- `update_graphics_bits`: Updates graphic bits at multiple offsets in a memory structure using bitwise OR and AND operations with data from two registers, then performs the same operations on the next structure element.
- `update_pixel_bits`: Modifies byte values at specific offsets relative to a pointer using bitwise AND and OR operations with data from two registers, then repeats the same operations with an incremented pointer.
- `update_bitmask_a`: Processes two 16-bit values and performs bitwise OR and AND operations on memory locations with offsets of 0, 40, 80, and 120 relative to a pointer in a1.
- `update_bitmask_b`: Processes two 16-bit values and performs bitwise AND and OR operations on memory locations with offsets of 0, 40, 80, and 120 relative to a pointer in a1.
- `update_graphics_bits_2`: Updates graphics bit patterns for two related data structures by performing bitwise OR and AND operations on specific offsets, then swaps the byte order of input values before applying the operations.
- `update_pixel_mask_3`: Updates pixel mask data at multiple offsets in a memory block using rotated values from two registers, then performs similar updates at an incremented address.
- `update_bitmask_e`: Processes two 16-bit values and performs bitwise OR operations on memory locations with offsets of 0, 40, 80, and 120 relative to a pointer in a1.
- `update_collision_mask`: Updates a collision mask by applying a bitwise operation to multiple memory locations using a calculated bit pattern, then advances pointers through a structured data layout.
- `setup_blitter_dma`: Configures blitter registers for DMA transfer operations using data from memory locations and sets up the blitter control registers including source, destination, and size parameters.
- `update_collision_mask_2`: Copies data between memory locations in a loop, calls another routine with a counter value, clears memory locations in another loop, and copies data from one area to another.
- `frag_moveq_move_bsr_dbra_rts`: Short code fragment that loads 63 into d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loops back while counting down d0, then returns.
- `copy_tile_data`: Copies 32 blocks of tile data from a source table to a destination buffer with specific offsets and increments for each block.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 15 into d0, then copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `frag_lea_moveq_move_dbra_bsr_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads 11 into d0, then copies an address to the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine, then copies a location in the code to d0, then jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `initialize_game_state_4`: Initializes game state variables including DMA transfer parameters and audio channel settings, then enters a loop that processes input flags and updates global variables based on input conditions.
- `process_game_loop`: Executes a loop of 128 iterations while processing input data, updating global variables and calling several game state management routines.
- `update_game_state_2`: Updates game state by processing input flags, managing loop counters, and modifying a global variable with bitwise negation.
- `initialize_match_state`: Initializes match-related global variables and copies tile buffer contents, then performs a loop of audio and display updates.
- `initialize_match`: Initializes match-related data by setting up global variables and copying tile buffer contents, then performs a loop of audio and display updates while managing a counter.
- `update_tile_buffer`: Copies tile data blocks from a source table to a destination buffer using specific offsets and increments for each block, while performing loop iterations controlled by decrementing counters in registers.
- `initialize_game_state_3`: Initializes game state variables including DMA transfer parameters and audio channel settings, then enters a loop that processes input flags and updates display buffers based on game conditions.
- `check_input_and_dma`: Checks a global input flag and conditionally toggles it before setting up DMA transfer parameters and initiating audio channel configuration.
- `initialize_dma_transfer`: Sets up DMA transfer parameters using values from tables, copies data between memory regions, and configures audio channel registers before enabling DMA transfers.
- `frag_lea_moveq_tst_bmi_bset_move_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d1, then tests the memory at a0, then branches if the last result was negative, then sets bit 3 of d1, then copies d1 to a fixed memory address, then returns.
- `setup_audio_channel`: Initializes audio channel registers by loading waveform data, setting up volume and period values, and enabling DMA transfers for sound output.
- `fall_through_entry_13`: Entry point part-way through straight-line code: runs one instruction (bchg.b) and then falls through into the code that follows, with no return of its own.
- `process_audio_data`: Updates a global counter with an increment value, compares it against a threshold, and resets it when the threshold is exceeded while also updating audio channel parameters.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_audio_system`: Checks interrupt status registers and initializes audio channels by setting up DMA control registers when specific conditions are met, then returns.
- `handle_interrupts`: Checks for pending interrupts, processes them based on interrupt flags, updates audio channel lengths, and manages interrupt enable and request registers.
- `initialize_audio_registers`: Writes specific values to audio control registers, configures DMA channels, and calls another routine to complete audio system setup.
- `initialize_audio_hardware`: Writes specific values to hardware control registers for audio system initialization, sets up interrupt vectors, and configures interrupt enable and request registers.
- `frag_move_rts_7`: Short code fragment that copies the status register to the stack, then copies 9984 to the status register, then copies 15 to a fixed memory address, then copies the top of the stack to the status register, then returns.
- `initialize_audio_channels`: Initializes audio channels by setting up DMA control registers and configuring volume levels for multiple audio streams.
- `load_and_swap`: Loads two 32-bit values from memory locations calculated using a register value as an index, then returns the values in reversed order.
- `frag_bset_move_bra`: Short code fragment that sets bit 1 of the memory at an offset from a2, then copies d3 to a fixed memory address, then jumps to another point in the code.
- `update_audio_channel`: Sets a bit in memory, checks the result, copies bytes from one location to another, updates word values, and branches based on the outcome.
- `frag_addq_move_bra`: Short code fragment that adds 2 to a1, then copies a1 to the memory at a2, then jumps to another point in the code.
- `decode_audio_data`: Shifts byte values into a register, calculates an address using the register value, and stores the calculated address in memory before branching.
- `decode_audio_data_2`: Reads four bytes from a buffer, combines them into a long integer, and updates pointers and registers for audio processing.
- `frag_movea_movem_move_bra`: Short code fragment that copies the memory at an offset from a2 to a0, then copies several registers to or from memory, then copies a1 to the memory at a2, then copies a0 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_asl_movea_movem_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then shifts d2 left by 8, then copies the memory at a1 (advancing a1) to d2, then copies the memory at an offset from a2 to a0, then copies several registers to or from memory (3 times in a row), then jumps to another point in the code.
- `decrement_and_store`: Decrements a word value in a table and stores the updated value back to the same location, then updates two pointers in a control structure.
- `unpack_color_data`: Extracts and processes 32-bit color values from a source buffer by shifting and assembling bytes into longword format.
- `frag_move_asl_movem_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d2, then shifts d2 left by 8, then copies d2 to the memory at an offset from a2, then copies several registers to or from memory, then jumps to another point in the code.
- `frag_moveq_move_beq_divu_movem_bra`: Short code fragment that loads 0 into d2, then copies the memory at a1 (advancing a1) to d2, then copies d2 to the memory at an offset from a2, then branches if the last result was zero, then copies 64 to d1, then divides d1 by d2 (unsigned), then copies d1 to the memory at an offset from a2, then copies several registers to or from memory, then jumps to another point in the code.
- `frag_moveq_move_movem_bra`: Short code fragment that loads 0 into d2, then copies the memory at a1 (advancing a1) to d2, then copies d2 to the memory at an offset from a3, then copies several registers to or from memory, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 7 of the memory at an offset from a2, then jumps to another point in the code.
