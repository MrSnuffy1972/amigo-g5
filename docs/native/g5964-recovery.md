# Game 5964 (action fighter (1988)(firebird)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05964). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (902432 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 21 raw-word lines |
| Functions named and described | pass, 458 of 458 named (0 author symbols), 458 of 458 described (174 by rule, 261 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5018 of 5018 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10670 of 10670 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 282987 |
| code | 45624 |
| data | 43159 |
| padding | 1254 |
| unused | 529408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Action Fighter (1988)(Firebird).adf:fam.prg | 1 | 10523 | 444 |
| Action Fighter (1988)(Firebird).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 135 | 12 |

## Cases handled

- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Action Fighter (1988)(Firebird).adf:fam.prg

- `set_display_mode`: Writes the value 16 to a global memory location and then executes a trap instruction before branching to another address.
- `setup_display_and_audio`: Sets up display registers, initializes copper lists, configures bitplane and display window parameters, and calls multiple initialization routines for various hardware components.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `update_game_state_3`: Checks conditions on global variables and updates game state based on comparisons and bit tests, then calls other routines and jumps back to itself.
- `update_game_state_2`: Updates global game state variables based on conditional checks and arithmetic operations, then performs multiple subroutine calls to handle game logic and rendering.
- `frag_move_moveq_clr_bsr_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 3 to a fixed memory address, then loads 1 into d0, then copies d0 to a fixed memory address, then copies 0 to a fixed memory address, then clears a fixed memory address, then calls another routine, then returns.
- `initialize_data_structures`: Clears and initializes several global variables with specific values, performs arithmetic operations on data, and populates multiple data structures with predefined values through memory writes.
- `update_game_counter`: Increments a byte value, compares it with constants, and based on conditions either returns or clears the byte while decrementing and calling another routine.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `check_collision_data`: Validates collision parameters and performs coordinate calculations before returning a combined value from registers d0 and d1.
- `frag_moveq_movem_bsr_bcs_move_lea_rts`: Short code fragment that loads 9 into d7, then saves registers on the stack, then calls another routine, then branches if the carry flag is set, then copies the memory at a1 to d0, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d7, then restores saved registers from the stack, then returns.
- `increment_global_four_times`: Adds one, two, three, and four successively to four consecutive 16-bit words in a global variable and returns.
- `transform_and_update_data`: Applies arithmetic and bitwise operations to a 16-bit value using data from a table, then stores the result back to that table.
- `update_animation_state_2`: Updates an animation state variable based on conditional checks and resets it when reaching a certain value.
- `decode_nibble_data`: Reads four nibble values from a table using d2 as a base index, then stores the resulting bytes at specific offsets within a destination buffer.
- `update_entity_positions_and_states`: Loops over 43 entity slots of 98 bytes each, starting at a global table.
- `update_coordinates_loop`: Processes a loop of 43 items to update coordinate values based on data from a table, clearing the first word of each item when certain conditions are met.
- `frag_move_jsr_rts`: Short code fragment that copies 193 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then calls another routine, then returns.
- `perform_collision_check`: Executes collision detection logic between two structures, updating their target pointers and copying relevant fields when a collision occurs.
- `frag_cmpi_beq_cmpa_bne_moveq_move_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then compares a1 with 46728, then branches if the last result was not zero, then loads 0 into d0, then copies a fixed memory address to d0, then copies d0 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then returns.
- `clear_target_pointer`: Clears the target pointer field in a structure and returns immediately if the field is already zero.
- `update_structure_offsets`: Updates offset values in multiple structures based on data from global variables and performs conditional operations depending on various flags.
- `process_sprite_rendering`: Checks sprite state and calls rendering routines based on specific conditions, then iterates through a table to process sprite data with conditional logic.
- `copy_encoded_data_blocks`: Copies encoded data blocks to specific memory locations using a helper routine, performing the operation twice with different parameters.
- `load_and_divide_value`: Loads a value from a global pointer, divides it by 13000, compares the result with another global variable, and updates the global variable if they are not equal.
- `format_and_render_number`: Formats a number into a buffer using a library routine, then calls two rendering functions to display the formatted number on screen.
- `format_and_render_score`: Formats a score value into a buffer using a library routine, then calls two rendering functions to display the formatted score on screen.
- `format_and_render_lives`: Formats a lives value into a buffer using a library routine, then calls two rendering functions to display the formatted lives count on screen.
- `process_table_entries_5`: Processes five iterations of table data by reading words from two source tables and calling a routine with specific parameters, then updating table pointers and incrementing a counter.
- `transfer_data_block_3`: Transfers data from two source tables to a target area in blocks of 16 words, processing 3 iterations with conditional logic based on a global variable.
- `transfer_single_data_block`: Calculates an address offset based on a global variable, then transfers data from a source table to a target area using a library routine.
- `transfer_multiple_data_blocks`: Processes multiple data blocks by dividing a value and transferring data in iterations, with conditional logic that updates addresses and calls rendering functions.
- `update_game_state`: Increments a counter, performs conditional checks on game state variables, updates global values with arithmetic operations, and calls other routines to modify game configuration.
- `manage_game_state`: Increments a global counter and performs conditional checks based on its value.
- `frag_subq_bpl_clr_bsr_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then calls another routine, then returns.
- `frag_addq_cmpi_bne_clr_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 21, then branches if the last result was not zero, then clears a fixed memory address, then calls another routine, then returns.
- `frag_movem_bsr_moveq_move_asl_lea_movea`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads 0 into d2, then copies a fixed memory address to d2, then shifts d2 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `initialize_structure_fields`: Initializes all fields of a structure with fixed values and copies a global variable address to a specific offset in the structure.
- `setup_structure_with_defaults`: Sets up a structure with default values including coordinates, flags, and pointers, then initializes a second structure with different parameters.
- `configure_structure_parameters`: Configures structure fields with specific values for size, position, and flags, then sets up a second structure with additional parameters.
- `check_conditions_and_jump`: Tests global variables and branches based on their values, then performs a jump through a table lookup using a shifted index from another global variable.
- `update_object_state_6`: Updates object state variables including a timer and status flags, performs conditional operations based on global settings, and manages object lifecycle through decrementing counters and flag checks.
- `frag_move_jsr_rts_cmp_bne`: Short code fragment that copies 30 to the memory at an offset from a0, then copies 1 to a fixed memory address, then copies d0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 16 to d0, then copies 0 to d1, then calls another routine, then returns, then compares d7 with 2, then branches if the last result was not zero.
- `initialize_object_state_2`: Sets initial values for object state variables including a timer, a status flag, and a counter, then calls another routine to perform further initialization.
- `frag_lea_cmpi_bge_bne_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then compares a fixed memory address with 4, then branches if the comparison was greater or equal, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 28 to the memory at an offset from a0, then returns.
- `clear_and_check_object`: Clears specific fields in two structures and performs a conditional check on a byte value in the second structure, branching based on the result.
- `update_object_timer_2`: Decrements a 16-bit timer field at offset 14 of a structure and clears specific fields if the timer reaches zero.
- `decrement_and_clear`: Decrements a 16-bit value at offset 14 of a structure and clears the structure fields if the value reaches zero.
- `frag_move_jsr_rts_2`: Short code fragment that copies 36 to the memory at an offset from a0, then copies 38 to the memory at an offset from a0, then copies 1 to a fixed memory address, then copies d0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 16 to d0, then copies 0 to d1, then calls another routine, then returns.
- `frag_cmp_bne`: Short code fragment that compares d7 with 2, then branches if the last result was not zero.
- `frag_move_jsr_rts_3`: Short code fragment that copies 44 to the memory at an offset from a0, then copies 46 to the memory at an offset from a0, then copies 1 to a fixed memory address, then copies d0 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then copies 16 to d0, then copies 0 to d1, then calls another routine, then returns.
- `update_global_counter`: Updates a global counter based on input values and performs conditional adjustments, then stores results to structure offsets.
- `accumulate_and_compare`: Accumulates values from registers into a global variable and compares the result against a threshold.
- `update_object_state_12`: Loads a value from a global variable, processes it through bitwise operations, and updates object state based on conditional checks involving another global variable and memory offsets.
- `validate_game_state`: Tests a byte value against 2 and branches if not equal, then checks another byte at a fixed offset in memory and branches if zero, followed by a conditional branch based on a byte value at an offset from a0.
- `validate_object_state`: Tests conditions on a global variable and structure fields, updates object state based on comparisons, and performs conditional memory writes.
- `validate_and_update_object`: Tests conditions on a global variable and structure fields, updates object state based on comparisons, and performs conditional memory writes to initialize object data.
- `check_game_state_conditions`: Tests various global variables for specific conditions and branches based on their values, updating one variable when a condition is met.
- `frag_addq_bra`: Short code fragment that adds 3 to a fixed memory address, then jumps to another point in the code.
- `frag_btst_beq_cmpi_addq_bra`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 32, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `decrement_and_update`: Decrements a global variable and updates object properties based on its value and other global state, then performs conditional updates to object position and flags.
- `frag_btst_beq_cmpi_blt_move_bra`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was zero, then compares the memory at an offset from a0 with 40, then branches if the comparison was less, then copies 0 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_btst_beq_cmpi_bgt_move_rts`: Short code fragment that tests bit 3 of a fixed memory address, then branches if the last result was zero, then compares the memory at an offset from a0 with 248, then branches if the comparison was greater, then copies 1 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then returns.
- `frag_lea_cmpi_bge_bne_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then compares a fixed memory address with 4, then branches if the comparison was greater or equal, then compares a fixed memory address with 3, then branches if the last result was not zero, then copies 40 to the memory at an offset from a0, then copies 42 to the memory at an offset from a0, then returns.
- `clear_target_pointers`: Clears target pointer fields in two structures and resets a global variable to zero before proceeding with further operations.
- `update_collision_state`: Updates collision-related flags and timer values based on bit states and comparison results involving a global variable and structure offsets.
- `set_collision_flag`: Sets a collision flag and updates a timer value when specific conditions are met regarding bit states and comparison results.
- `initialize_object_data_2`: Clears several object data fields and performs a series of operations including subtraction, addition, and memory writes to initialize object properties.
- `setup_rendering_parameters`: Initializes various object parameters by clearing memory locations and setting specific values in memory.
- `clear_and_reset_globals`: Clears multiple global variables and resets counters in a table of 32 entries, then performs conditional operations based on state flags before returning.
- `update_channel_state`: Updates channel state based on a global variable's value, initializes multiple data structures, and performs conditional operations depending on the global variable's content.
- `frag_lea_move_moveq_cmp_beq_addq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies a fixed memory address to d1, then loads 0 into d2, then compares d1 with an indexed entry from a1, then branches if the last result was zero, then adds 1 to d2, then jumps to another point in the code.
- `initialize_projectile_data`: Initializes projectile data structures by copying values from lookup tables, setting up position and velocity components, then updates related object properties.
- `initialize_projectile`: Initializes projectile data by setting up position, velocity, and status fields for multiple projectile entries, then configures additional properties for each entry.
- `process_projectile_collision`: Processes projectile collisions by checking bit states, updating counters, performing calculations with lookup table data, and initializing new object states.
- `setup_object_properties`: Sets up object properties including position, velocity, and flags by copying data from lookup tables and performing arithmetic operations on coordinates.
- `frag_lea_move_tst_bne_subi_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies d0 to d2, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then tests d2, then branches if the last result was not zero, then subtracts 8 from d0, then calls another routine, then returns.
- `update_channel_state_2`: Updates channel state based on a global variable's value, initializes multiple data structures, and performs conditional operations depending on the state.
- `manage_channel_state_2`: Reads a global variable, performs conditional operations based on its value, and writes structured data to memory locations.
- `update_enemy_states`: Processes enemy object states by checking conditions, updating positions, and managing animation frames based on collision data and global variables.
- `decrement_counter`: Decrements a word value at a fixed memory address and performs conditional operations based on the result, including updating a global variable and calling other routines.
- `check_game_state`: Evaluates multiple global variables through comparisons and conditional branches to determine if the game should proceed with specific operations or return early.
- `initialize_audio_buffer`: Clears a memory buffer of 32 words and sets up audio channel parameters by copying data from a global variable, shifting its value, and storing the result.
- `update_sprite_data`: Updates sprite configuration values based on game state variables and table lookups, or clears the sprite data if certain conditions are met.
- `process_object_animation_state`: Reads an animation state index from a structure field, checks collision data, then branches on the value (0 through 6) to manage channel state, increment a score-like counter by 100, and write different word values (28, 30, 52, 48, 34, 22, 28, 50, 42, 32, 26) to offsets 6 and 104 of the object structure depending on the current state and a secondary condition.
- `update_object_state_2`: Updates object state based on global variables and performs conditional operations including arithmetic shifts, memory writes, and state transitions.
- `channel_initialize`: Initializes channel data by setting up various memory locations with specific values based on conditions, then calls a routine to handle channel state management.
- `update_fighter_state_2`: Updates fighter state based on collision checks and global flags, then initializes projectile data structures.
- `update_fighter_state_5`: Updates fighter state based on global conditions and performs conditional operations including decrementing a counter, clearing flags, and setting new values in structure fields.
- `frag_move_rts_cmp_bne_cmpi_blt`: Short code fragment that copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns, then compares d7 with 2, then branches if the last result was not zero, then compares the memory at an offset from a0 with 64, then branches if the comparison was less.
- `set_fighter_state`: Sets a global flag to 1, stores a word value at an offset, and clears another flag in a structure.
- `update_fighter_state_4`: Updates fighter movement and state based on position checks and global variables, modifying coordinates and flags accordingly.
- `update_movement_parameters`: Updates movement parameters including counters, flags, and velocity values based on comparison results and table lookups when certain conditions are met.
- `update_action_state`: Updates action state based on global conditions and stores computed values to a structure.
- `frag_btst_andi_subi`: Short code fragment that tests bit d0 of d1, then masks d2 with 3, then subtracts 5 from d4, then tests bit d2 of d5.
- `manage_game_object_state`: Initializes game object state variables including position and flag values, then performs conditional updates based on global game state and object properties.
- `frag_move_rts_2`: Short code fragment that copies 6 to a fixed memory address, then returns.
- `frag_addi_bsr_rts`: Short code fragment that adds 1000 to a fixed memory address, then calls another routine, then returns.
- `frag_move_clr_jsr_rts`: Short code fragment that copies 300 to a fixed memory address, then clears a fixed memory address, then copies 19 to d0, then copies 1 to d1, then calls another routine, then returns.
- `frag_addq_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then calls another routine, then returns.
- `frag_addi_cmpi_ble_move_bsr_rts`: Short code fragment that adds 10 to a fixed memory address, then compares a fixed memory address with 999, then branches if the comparison was less or equal, then copies 999 to a fixed memory address, then calls another routine, then returns.
- `initialize_audio_channels_2`: Sets up audio channel states by calling a function multiple times with different parameters, storing a byte value to a global variable before each call.
- `update_spawn_parameters`: Updates spawn parameters based on table lookups and conditions, then writes new values to a data structure.
- `process_collision_detection`: Performs collision detection logic between two structures, updates target pointers and copies fields when collision occurs, clears specific memory locations based on conditions.
- `clear_sprite_flags`: Clears sprite flags in a lookup table by iterating through entries and setting specific word values to zero when certain conditions are met.
- `update_fighter_state`: Updates fighter state variables including position, velocity, and flags based on collision data and input conditions, then initializes related structure fields with computed values.
- `process_projectile_collision_2`: Checks collision conditions for projectile structures, updates target pointers and coordinates, and manages collision-related state flags based on global variables and structure properties.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `check_and_spawn_effect`: Checks conditions based on global variables and position data, then copies position coordinates to a buffer and initializes multiple parameters including flags and timers.
- `check_and_spawn_projectile`: Checks conditions based on global flags and distance calculations, then initializes projectile rendering data and audio settings if conditions are met.
- `setup_rendering_data`: Initializes rendering data by setting multiple fields in a structure including flags, coordinates, and pointers, then calls an audio function to update channel state.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `clear_and_update_audio`: Clears specific memory locations in a structure and sets a flag byte, then calls an audio function with predefined values, potentially looping back to clear again.
- `update_fighter_state_3`: Decrements a counter in a global variable, updates table data based on a lookup, and manages fighter animation states and properties.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `process_fighter_logic`: Processes fighter logic based on global conditions, updates position and state variables, and manages fighter appearance and behavior.
- `check_condition_and_dispatch`: Reads a global variable and performs conditional checks against it, then dispatches execution based on the result using a jump table.
- `update_object_timer`: Decrements a word value at offset 16 of the structure in a0, clears it if negative, and loads a new address into a1 when a specific condition is met.
- `update_collision_state_2`: Checks collision parameters and updates object state based on validation results, then initializes a new object structure with specific values.
- `frag_lea_tst_bne_cmpi_ble_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then tests a fixed memory address, then branches if the last result was not zero, then compares the memory at an offset from a1 with 192, then branches if the comparison was less or equal, then copies 0 to the memory at an offset from a1, then copies 0 to the memory at an offset from a0, then returns.
- `validate_object_conditions`: Tests various conditions related to object state and position, clearing the object if conditions are not met or proceeding with further processing.
- `frag_tst_bne_cmpi_ble_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then compares the memory at an offset from a0 with 192, then branches if the comparison was less or equal, then copies 0 to the memory at an offset from a0, then returns.
- `initialize_data_block`: Clears a block of memory starting at a0 with a length of 1567 bytes, then copies data from multiple locations to another structure while updating counters and performing conditional operations.
- `copy_and_initialize_data`: Copies data from one memory location to another in a loop, updating counters and performing byte operations until reaching a limit.
- `frag_jsr_andi_asl_addi_rts`: Short code fragment that calls another routine, then masks d7 with 31, then shifts d7 left by 4, then adds 32 to d7, then returns.
- `check_and_execute`: Validates conditions using global variables and performs a table jump based on a byte value, then executes the selected routine.
- `initialize_object_data_3`: Clears a global variable, calls another routine, and initializes multiple fields in a data structure including words, bytes, and pointers with specific values.
- `update_object_state_3`: Loads a data pointer, calls another routine, checks if a word at the data pointer is zero, and increments a byte counter until it reaches 16.
- `set_object_fields`: Initializes object fields in a structure using values from a table, sets specific flags, and manages object state based on input parameters.
- `update_object_fields`: Updates multiple fields in a data structure with values from a table, increments counters, and manages object state flags.
- `frag_lea_moveq_tst_beq_addq_cmp_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then tests the memory at an offset from a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then adds 1 to d0, then compares d0 with 16, then branches if the last result was not zero, then returns.
- `frag_jsr_andi_bne_move_bra`: Short code fragment that calls another routine, then masks d7 with 1, then branches if the last result was not zero, then copies 32 to d1, then jumps to another point in the code.
- `initialize_object_data`: Writes a series of 16-bit and 8-bit values to memory locations starting at the address in a0, including a pointer to a global variable and various control flags.
- `increment_and_check_counter`: Loads a pointer to a data structure, initializes a counter to zero, checks if a word value at offset 0 is zero, and increments the counter if not, continuing until the counter reaches 16.
- `frag_jsr_andi_bne_move_bra_2`: Short code fragment that calls another routine, then masks d7 with 1, then branches if the last result was not zero, then copies 32 to d1, then jumps to another point in the code.
- `initialize_object_data_v2`: Writes a series of 16-bit and 8-bit values to memory locations starting at the address in a0, including a pointer to a global variable and various control flags, with different values than routine R1.
- `increment_and_check_counter_v2`: Loads a pointer to a data structure, initializes a counter to zero, checks if a word value at offset 0 is zero, and increments the counter if not, continuing until the counter reaches 16.
- `frag_jsr_andi_bne_move_bra_3`: Short code fragment that calls another routine, then masks d7 with 1, then branches if the last result was not zero, then copies 32 to d1, then jumps to another point in the code.
- `initialize_object_data_v3`: Writes a series of 16-bit and 8-bit values to memory locations starting at the address in a0, including a pointer to a global variable and various control flags, with different values than routines R1 and R3.
- `frag_bsr_lea_moveq_tst_beq_addq_cmp_bne`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads 0 into d0, then tests the memory at an offset from a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then adds 1 to d0, then compares d0 with 16, then branches if the last result was not zero, then returns.
- `frag_cmp_bgt_jsr_andi_bne_move_bra`: Short code fragment that compares d0 with 10, then branches if the comparison was greater, then calls another routine, then masks d7 with 1, then branches if the last result was not zero, then copies 48 to d1, then jumps to another point in the code.
- `populate_object_array`: Initializes an object structure with several 16-bit and 8-bit values, then loops four times to copy data from a table into the structure and update various fields.
- `process_object_list_2`: Iterates through a list of objects, advancing to the next object when a condition is met, and returns when reaching the end of the list.
- `initialize_object_data_v4`: Writes a series of 16-bit and 8-bit values to memory locations starting at the address in a0, including a pointer to a global variable and various control flags, with different values than previous routines.
- `initialize_object_structure`: Initializes an object structure with default values and advances to the next object in a sequence when a condition is met.
- `initialize_object`: Sets multiple fields in a data structure pointed to by a0, including a 16-bit value, several bytes, and a pointer to a global variable, then returns.
- `process_object_update`: Calls another routine, loads a data pointer, initializes a byte counter to zero, checks if a word at the data pointer is zero, and increments a byte counter until it reaches 16.
- `frag_cmp_bgt_jsr_andi_bne_move_bra_2`: Short code fragment that compares d0 with 14, then branches if the comparison was greater, then calls another routine, then masks d7 with 1, then branches if the last result was not zero, then copies 32 to d1, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `initialize_object_data_v6`: Writes a series of 16-bit and 8-bit values to memory locations starting at the address in a0, including a pointer to a global variable and various control flags, with different values than previous routines, then performs additional operations on a second structure.
- `setup_object_parameters`: Sets up object parameters including coordinates, flags, and pointers, then advances to the next object in a sequence when reaching the end.
- `initialize_object_data_v7`: Writes a series of 16-bit and 8-bit values to memory locations starting at the address in a0, including a pointer to a global variable and various control flags, with different values than previous routines.
- `configure_object_properties_2`: Calls another routine, loads a data pointer, initializes a byte counter to zero, checks if a word at the data pointer is zero, and increments a byte counter until it reaches 16.
- `configure_object_properties`: Configures various properties of an object including position, size, flags, and pointers, then initializes multiple related objects with similar settings.
- `check_conditions_and_update`: Checks multiple global variables for specific values and updates a counter if conditions are met.
- `frag_tst_bmi_beq_addi_bsr_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 50 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_object_collision`: Performs collision detection and cleanup for game objects, updating their state and target pointers based on collision results and global conditions.
- `frag_clr_tst_beq_addq_bra`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 2, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra`: Short code fragment that adds 50 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `handle_object_cleanup`: Tests a global byte variable, clears a long word at offset 32 of the structure in a0, tests another global word variable, and updates multiple fields based on conditional checks.
- `handle_object_update`: Processes object updates based on timing conditions, copying data from a table and setting state flags when certain conditions are satisfied.
- `frag_tst_bne_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `clear_object_state`: Clears several fields in a structure including a byte at offset 62, words at offsets 14 and 16, sets a byte at offset 80 to 255, and initializes other values.
- `frag_cmpi_bne_tst_bmi_beq_addi_bsr_bra`: Short code fragment that compares the memory at an offset from a0 with 255, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 200 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_object_collision_2`: Checks for collisions between game objects and updates their state flags accordingly.
- `frag_clr_tst_beq_addq_bra_2`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_2`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 3, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_2`: Short code fragment that adds 200 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `update_object_flags`: Updates object state flags based on conditional checks and global variables, then performs calculations on object fields before returning.
- `update_object_state`: Updates object state by copying values from a referenced structure, performing calculations, and setting new state flags based on timing conditions.
- `decrement_and_execute`: Decrements a value in memory and executes a function pointer if certain conditions are satisfied.
- `frag_tst_bne_clr_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `update_object_position`: Clears specific fields in a structure, increments a value at offset 4, sets multiple memory locations with predefined values, and calls another routine when a condition is met.
- `frag_tst_bmi_beq_addi_bsr_bra_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 200 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_object_collision_3`: Performs collision detection and updates object state based on collision results, clearing specific memory fields and modifying counters and status flags.
- `frag_clr_tst_beq_addq_bra_3`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_3`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 3, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_3`: Short code fragment that adds 200 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `initialize_object_state_3`: Clears a 32-bit value at offset 32 of the structure in a0, tests a word at offset 62 of global data, and if it's non-zero, adds 200 to a global long variable, calls another routine, increments a global byte variable, copies a word from offset 2 of a0 to a global word variable, clears a 32-bit value at offset 32 of the structure in a1, then branches to a common exit.
- `calculate_distance_and_set_flags`: Calculates a distance value based on global data and current position, then sets flags in memory based on comparison results with predefined thresholds.
- `frag_move_bra`: Short code fragment that copies 3 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmp_blt_move_bra`: Short code fragment that compares d0 with 3, then branches if the comparison was less, then copies 1 to the memory at an offset from a0, then compares d0 with 10, then branches if the comparison was less, then copies 6 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_cmpi_bgt_rts`: Short code fragment that copies 3 to the memory at an offset from a0, then compares the memory at an offset from a0 with 192, then branches if the comparison was greater, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_tst_bmi_beq_addi_bsr_bra_3`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 300 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_object_collision_4`: Performs collision detection and updates object properties based on collision results, including clearing target pointers and modifying object state variables.
- `frag_clr_tst_beq_addq_bra_4`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_4`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 3, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_4`: Short code fragment that adds 300 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_4`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `setup_object_properties_2`: Clears a 32-bit value at offset 32 of the structure in a0, tests a word at offset 62 of global data, and if it's non-zero, adds 300 to a global long variable, calls another routine, increments a global byte variable, copies a word from offset 2 of a0 to a global word variable, clears a 32-bit value at offset 32 of the structure in a1, then branches to a common exit.
- `compute_position_and_update`: Computes a position value using global data and current coordinates, then updates flags based on comparison results with threshold values.
- `frag_cmp_blt_move_cmpi_bgt_rts`: Short code fragment that compares d0 with 2, then branches if the comparison was less, then copies 1 to the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 192, then branches if the comparison was greater, then returns.
- `frag_clr_rts_3`: Short code fragment that clears the memory at an offset from a0, then returns.
- `reset_object_properties`: Clears several fields in a structure including words at offsets 14 and 16, sets a byte at offset 80 to 255, initializes memory with a specific value, and calls another routine when a condition is met.
- `frag_tst_bmi_beq_addi_bsr_bra_4`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 400 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `update_object_state_7`: Updates object state variables including position and flags based on global conditions, then performs conditional clearing of object data and returns a calculated value.
- `frag_clr_tst_beq_addq_bra_5`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_blt_addi_bsr_move_bra`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 1, then branches if the comparison was less, then adds 400 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_5`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `configure_object_parameters_2`: Clears a 32-bit value at offset 32 of the structure in a0, tests a word at offset 62 of global data, and if it's non-zero, adds 400 to a global long variable, calls another routine, increments a global byte variable, copies a word from offset 2 of a0 to a global word variable, clears a 32-bit value at offset 32 of the structure in a1, then branches to a common exit.
- `frag_clr_move_addq_sub_bpl_bra`: Short code fragment that clears the memory at an offset from a0, then copies a fixed memory address to d0, then adds 8 to d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was not negative, then copies 0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_cmpi_bgt_rts_2`: Short code fragment that copies 1 to the memory at an offset from a0 (2 times in a row), then compares the memory at an offset from a0 with 192, then branches if the comparison was greater, then returns.
- `frag_clr_rts_4`: Short code fragment that clears the memory at an offset from a0, then returns.
- `update_object_collision_state`: Checks whether an object at offset 26 equals 255 and its flag at offset 80 is non-negative, then performs collision checks against other objects based on a global state variable.
- `frag_cmpi_bne_tst_bmi_beq_addi_bsr_bra_2`: Short code fragment that compares the memory at an offset from a0 with 255, then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 1000 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `check_object_state`: Examines an object's state and updates its properties based on a counter, including modifying position and status fields.
- `frag_clr_tst_beq_addq_bra_6`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_5`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 11, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_5`: Short code fragment that adds 1000 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_6`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `update_object_state_8`: Updates an object's state based on a counter, clears specific fields in a structure, and modifies object properties including position and status flags.
- `update_object_state_4`: Updates an object's state based on a counter, copies data from a table to another structure, and modifies object properties including position and status flags.
- `frag_clr_rts_5`: Short code fragment that clears the memory at an offset from a0, then returns.
- `configure_object_parameters`: Clears several fields in a structure, increments a value at offset 4 by 12, sets multiple memory locations with predefined values, and initializes additional parameters for object configuration.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_tst_bmi_beq_addi_bsr_bra_5`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 150 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_object_collision_5`: Checks for collisions between game objects and updates their state accordingly, including clearing certain fields and modifying position coordinates based on global conditions.
- `frag_clr_tst_beq_addq_bra_7`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_6`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 7, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_6`: Short code fragment that adds 150 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_7`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `update_object_state_5`: Updates object position coordinates and clears specific fields in a structure based on global variable conditions, then performs boundary checks and flag updates.
- `update_position_and_state`: Updates position coordinates and checks boundary conditions, setting flags based on coordinate values and performing arithmetic operations on data from a table.
- `set_initial_values_and_check_bounds`: Sets initial values in memory locations and performs boundary checks on coordinate values before clearing a flag if conditions are met.
- `frag_clr_rts_6`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_tst_bmi_beq_addi_bsr_bra_6`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 50 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `update_object_state_9`: Updates object state variables including counters and flags based on global conditions, then performs conditional resets and adjustments to object properties.
- `frag_clr_tst_beq_addq_bra_8`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_7`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 10, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_7`: Short code fragment that adds 50 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_8`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `adjust_object_movement`: Clears a 32-bit value at offset 32 of the structure in a0, tests a word at offset 62 of global data, and if it's non-zero, adds 50 to a global long variable, calls another routine, increments a global byte variable, copies a word from offset 2 of a0 to a global word variable, clears a 32-bit value at offset 32 of the structure in a1, then branches to a common exit.
- `update_position_and_set_flags`: Updates a position value by adding data from global variables, then sets multiple flags based on conditional tests with threshold values.
- `frag_clr_rts_7`: Short code fragment that clears the memory at an offset from a0, then returns.
- `update_object_timing`: Compares a word value at a specific offset with -1, branches if not equal, loads a byte from a global variable into a register, adds it to a word value at offset 4 of a structure, and performs conditional branching based on sign and another global variable.
- `clear_collision_fields_2`: Clears two longword values at offsets 20 and 20 of structures pointed to by a0 and a1, then performs a series of conditional comparisons on a word value at offset 6 of the structure in a1, branching based on those comparisons.
- `update_object_fields_3`: Increments a byte value at offset 94 in a structure, updates several word values in another structure based on comparison results, and modifies global variables and memory locations.
- `load_and_compare`: Loads a value from a global variable, performs a comparison with a constant, and branches based on the result.
- `frag_clr_rts_8`: Short code fragment that clears the memory at an offset from a0, then returns.
- `adjust_object_timing`: Clears specific fields in a structure, decrements a value at offset 4 by 4, sets a byte at offset 12 to 24, initializes memory with predefined values, and calls another routine when a condition is met.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_move_add_tst_bmi_beq_addi_bs`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then adds d0 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 300 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `clear_collision_fields_3`: Loads a memory address into a register, calls another routine, branches if the result is not zero, clears two longwords at offsets 20 of two structures, then performs conditional comparisons on word values at offset 6 of a structure.
- `update_object_counter`: Increments a byte value at offset 94 of a structure, compares it with a constant, and updates several fields in that structure based on the comparison result, including modifying word values at specific offsets.
- `animate_object_state`: Updates animation state by incrementing a counter, comparing it with a global value, and copying data from a table when the values match, while also handling conditional logic based on the comparison result.
- `update_animation_state_3`: Updates animation state by reading a counter, incrementing it, masking to 3 bits, using the result as an index into a table to copy several fields to another structure, then clearing a byte in that structure.
- `frag_clr_rts_9`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_ori`: Short code fragment that merges 1 into d6, then merges 1 into d4, then merges 1 into d5, then merges 1 into d6, then merges 1 into d1.
- `frag_cmpi_beq_rts`: Short code fragment that compares the memory at an offset from a0 with 255, then branches if the last result was zero, then compares the memory at an offset from a0 with 304, then branches if the last result was zero, then compares the memory at an offset from a0 with 305, then branches if the last result was zero, then returns.
- `frag_move_bra_2`: Short code fragment that copies 308 to d1, then jumps to another point in the code.
- `check_and_copy_data`: Checks a condition based on a global variable and a value at a specific offset, then copies data from one memory location to another if the condition is met.
- `frag_move_clr_bsr_rts`: Short code fragment that copies the memory at an offset from a0 to the memory at an offset from a1 (2 times in a row), then clears the memory at an offset from a1, then copies 6 to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies d1 to d0, then calls another routine, then returns.
- `frag_tst_bmi_beq_addi_bsr_bra_7`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was zero, then adds 200 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `process_projectile_collision_3`: Checks for collisions between projectiles and targets, updating their states and clearing certain fields when a collision occurs.
- `frag_clr_tst_beq_addq_bra_9`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_8`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 11, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_move_bra_8`: Short code fragment that adds 200 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_9`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `update_projectile_state`: Updates projectile position and state, increments counters, clears certain structure fields, and modifies multiple memory locations with predefined values based on conditional checks.
- `update_projectile`: Updates projectile state and position, checks for collision, and manages animation frames.
- `frag_clr_rts_10`: Short code fragment that clears the memory at an offset from a0, then returns.
- `modify_object_coordinates`: Clears several fields in a structure, increments values at offsets 2 and 4, sets multiple memory locations with predefined values, modifies parameters at offset 28, and calls another routine when a condition is met.
- `frag_lea_moveq_tst_beq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d3, then tests the memory at an offset from a1, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d3, then returns.
- `setup_object_coordinates`: Pushes a0 onto the stack, adds words at offsets 2 and 4 of the structure in a0 to d1 and d2 respectively, copies global word variables to d3 and d4, adds 12 to d3 and 8 to d4, moves a1 into a0, calls another routine, stores a fixed address at offset 48 of the structure in a0, moves a0 into a1, calls another routine, pops a0 from the stack and returns.
- `setup_object_defaults`: Initializes several fields in a structure with specific values including a word at offset 0, words at offsets 6 and 8, bytes at offsets 10, 11, and 12, and sets up memory locations with predefined values.
- `initialize_object_state`: Sets up initial object state values including a counter, coordinates, flags, and pointers, then calls a graphics routine with fixed parameters.
- `process_table_entries`: Processes entries in a table by calling functions pointed to by table entries and updating memory locations based on loop iterations.
- `validate_coordinates_and_clear_flags`: Validates coordinate values against threshold ranges and clears flags if validation passes, otherwise sets flags to indicate invalid conditions.
- `frag_cmpi_bgt_tst_bne_rts`: Short code fragment that compares the memory at an offset from a0 with 192, then branches if the comparison was greater, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_clr_rts_11`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then returns.
- `validate_and_process_input`: Checks input conditions against global variables, performs calculations, and updates multiple state flags before jumping to a dynamic address based on indexed data.
- `setup_sprite_attributes`: Initializes sprite attribute fields including coordinates, flags, and pointers by copying values from a source table with conditional logic based on index values.
- `initialize_sprite_attributes`: Initializes sprite attribute fields including coordinates, flags, and pointers, performing arithmetic operations on coordinate values and updating multiple memory locations.
- `initialize_table_entries`: Initializes table entries with specific values and performs a loop to set multiple memory locations with predefined data patterns.
- `frag_move_lea_dbra_addq_rts`: Short code fragment that copies d2 to the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d1, then adds 6 to d2, then loops back while counting down d0, then returns.
- `populate_table_with_data`: Populates a table with initial data values, then iterates through table entries to update memory locations with specific values and function pointers.
- `set_object_properties`: Sets specific byte and word values in a data structure at a fixed offset from a0, including clearing a word value and setting multiple byte flags.
- `frag_move_lea_dbra_addq_rts_2`: Short code fragment that copies d2 to the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d1, then adds 5 to d2, then loops back while counting down d0, then returns.
- `populate_object_attributes`: Populates object attributes by copying data from two tables, setting various flags and values while iterating through multiple entries.
- `frag_move_lea_dbra_addi_rts`: Short code fragment that copies d2 to the memory at an offset from a0, then copies the memory at a3 (advancing a3) to the memory at an offset from a0 (2 times in a row), then copies a1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d1, then adds 8 to d2, then loops back while counting down d0, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `setup_projectile_data`: Sets up projectile data structure with initial position, velocity, and state flags, then copies data from two source tables to initialize object properties.
- `configure_explosion_effect`: Configures explosion effect parameters by copying values from predefined tables, setting up object state with specific flags and initial values.
- `initialize_enemy_pattern`: Initializes enemy pattern data structure with position, velocity, and state information, then copies data from two source tables to set up object properties.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `process_object_list`: Iterates through a list of objects, executes a function pointer if the object is active, then calls another routine with an index based on a counter value.
- `process_enemy_collision`: Checks for collision between enemy structures and updates their state, including target pointers and counters.
- `update_enemy_counter`: Increments a counter in a structure and updates related state values based on the counter's progression, then performs conditional operations depending on the counter's value.
- `update_enemy_state`: Updates enemy object state by checking conditions and modifying counters, then performs conditional operations based on position values to control animation.
- `update_animation_state`: Updates animation state by modifying flags and counters, then performs conditional operations based on position values to control animation progression.
- `configure_render_parameters`: Clears specific memory locations, updates coordinate values, sets up pointer addresses, and configures rendering parameters for multiple sprite entries before calling a graphics routine.
- `update_enemy_behavior`: Updates enemy object state based on frame counters and global conditions, modifying position, status flags, and triggering actions.
- `frag_clr_tst_beq_addq_bra_10`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_9`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 6, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_bra`: Short code fragment that adds 5000 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_10`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `update_object_fields_2`: Updates multiple fields in a structure including counters, pointers, and status flags, then performs conditional operations based on global variables and object properties.
- `frag_tst_beq_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `update_status_byte`: Sets a specific byte value in a global variable and performs a loop that updates data in a table based on conditions, then branches to a common exit point.
- `copy_and_update_coordinates`: Copies word values from offsets 2 and 4 of a structure to offsets 2 and 4 of another structure, then adds fixed constants to those copied values.
- `toggle_and_count`: Toggles a bit flag, increments a counter, and performs conditional operations based on the counter value to control state transitions.
- `frag_cmpi_blt_move_rts`: Short code fragment that compares the memory at an offset from a0 with 88, then branches if the comparison was less, then copies 0 to the memory at an offset from a0, then returns.
- `update_enemy_state_2`: Checks conditions based on a counter and status byte, updates multiple memory locations with predefined values, and performs conditional operations including incrementing a counter and modifying specific fields in a structure.
- `frag_clr_tst_beq_addq_bra_11`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmpi_bge_move_jsr_bra_10`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 8, then branches if the comparison was greater or equal, then copies 22 to d0, then copies 0 to d1, then calls another routine, then jumps to another point in the code.
- `frag_addi_bsr_addq_bra_2`: Short code fragment that adds 5000 to a fixed memory address, then calls another routine, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_bra_11`: Short code fragment that clears the memory at an offset from a0, then clears the memory at an offset from a1 (2 times in a row), then jumps to another point in the code.
- `update_object_state_10`: Increments a counter in a structure, clears specific fields, updates multiple memory locations with predefined values, and performs conditional operations based on global variables and structure offsets.
- `initialize_and_process_object`: Tests a byte at offset 80 of a structure and branches if it's non-zero.
- `frag_bchg_move_lea_bmi_bra`: Short code fragment that flips bit 0 of the memory at an offset from a0, then copies d1 to d0, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d0, then branches if the last result was negative, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bchg_addq_cmpi_bne_clr_rts`: Short code fragment that flips bit 0 of the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 86, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `update_collision_state_3`: Updates collision-related state fields in a data structure based on comparisons with fixed values, then performs conditional modifications to position and status fields depending on calculated differences.
- `frag_cmp_bge_move_bra`: Short code fragment that compares d0 with 16, then branches if the comparison was greater or equal, then copies 405 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then copies 6 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 404 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `setup_and_copy_object_data`: Initializes several fields in a structure with specific values including words at offsets 6, 14, and 16, and bytes at offsets 18 and 19.
- `clear_collision_fields`: Clears two longword fields at offsets 32 and 36 of the structure in a0, then tests the word at offset 6 of the structure in a1 against values 109 and 122, updating a counter in a global variable based on the comparison results.
- `update_and_modify_counters`: Increments a byte at offset 94 of a structure and compares it with a global value.
- `frag_tst_beq_subq_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_moveq_move_tst_bne_cmpi_bgt_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then compares the memory at an offset from a0 with 44, then branches if the comparison was greater, then copies 1 to the memory at an offset from a0, then returns.
- `frag_cmpi_blt_move_rts_2`: Short code fragment that compares the memory at an offset from a0 with 84, then branches if the comparison was less, then copies 0 to the memory at an offset from a0, then returns.
- `check_enemy_condition`: Compares values at specific offsets of a structure and branches based on the results, updating fields in the structure before returning.
- `update_enemy_state_3`: Updates enemy state based on collision conditions and increments a counter at offset 94 of the structure.
- `update_render_settings`: Increments a global counter, modifies rendering parameters based on conditional checks, and updates multiple memory locations with specific values before branching to another routine.
- `check_conditions_and_update_2`: Tests multiple global variables for zero values and branches to different locations based on the results.
- `update_object_state_11`: Tests a bit in a global variable and conditionally toggles it, then performs a loop that calls another routine multiple times, followed by conditional updates to fields in the structure pointed to by a0 based on its position.
- `frag_move_tst_bne_cmpi_bgt_rts`: Short code fragment that copies 1 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then compares the memory at an offset from a0 with 48, then branches if the comparison was greater, then copies 1 to the memory at an offset from a0, then returns.
- `frag_cmpi_blt_move_rts_3`: Short code fragment that compares the memory at an offset from a0 with 208, then branches if the comparison was less, then copies 0 to the memory at an offset from a0, then returns.
- `adjust_render_settings`: Clears certain memory locations, updates coordinate values, modifies data pointers with decrement operations, and configures rendering parameters for multiple sprite entries before calling a graphics routine.
- `clear_memory_blocks_2`: Clears multiple memory blocks by calling various copy and clear routines, then sets a global variable to zero before returning.
- `update_game_state_4`: Updates global game state variables based on conditional checks and arithmetic operations, then performs multiple subroutine calls to handle game logic.
- `frag_bsr_bcc_jmp`: Short code fragment that calls another routine, then branches if the carry flag is clear, then calls another routine (2 times in a row), then jumps to another point in the code.
- `clear_and_initialize_lists`: Clears multiple object lists by setting their first word to zero, then initializes another list with specific values including a word counter and data from a table.
- `update_position_loop`: Updates position values in a loop by adding and subtracting a word value from a table, then sets a flag and returns.
- `setup_render_parameters`: Sets up rendering parameters by calling several routines, updating a global variable to one, and performing operations on tile data and input values.
- `configure_sprite_data`: Configures sprite data by calculating addresses, copying values from tables, and processing input data through multiple operations before calling other routines.
- `process_tile_sequence`: Processes a sequence of tile data by calling various routines, handling conditional branches based on global variable values, and performing operations on tile parameters.
- `frag_clr_move_cmpi_bne_btst_dbra_rts`: Short code fragment that clears a fixed memory address, then copies 499 to d0, then compares a fixed memory address with 1, then branches if the last result was not zero, then clears a fixed memory address, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `copy_memory_block`: Copies 318 longwords from a source address calculated using a global variable to a fixed destination address at a fixed address, using a loop that processes 10 longwords per iteration.
- `clear_large_memory_block`: Loads an address into a0 and clears 256 longwords sequentially from that address.
- `update_movement_data`: Calls three different routines with varying parameters to update movement-related data, then processes bit flags from input to modify a global value using lookup tables.
- `initialize_render_tiles`: Initializes tile rendering parameters by calling a routine multiple times with different parameters, setting up data structures for tile display operations.
- `setup_sprite_parameters`: Sets up sprite parameter values in two memory locations, initializing specific fields with predefined constants and clearing other fields before returning.
- `process_tile_data`: Processes tile data by calculating a destination address based on input coordinates, copying 8 bytes of source data to the destination address, and handling both even and odd coordinate cases with different memory access patterns.
- `copy_tile_rows`: Calls a copy routine multiple times with varying loop counts to copy tile data rows, processing 4, 14, and 4 more rows in sequence with incrementing row indices.
- `copy_tile_segments`: Calls a copy routine multiple times with varying loop counts to copy tile data segments, processing 4, 3, 1, 3, and 9 segments in sequence with incrementing row indices.
- `calculate_deltas_and_signs`: Calculates differences between coordinate values, stores the results, and determines sign flags based on comparison results, storing the signs in specific memory locations.
- `update_coordinates_and_flags`: Updates coordinate values and flag states based on comparison results, then returns with modified register values after performing arithmetic operations and conditional branching.
- `calculate_and_update_values`: Calculates updated values based on division operations and table lookups, updating multiple fields in a structure with computed results and performing conditional arithmetic.
- `load_and_process_table_values`: Loads values from a table based on input parameters, processes them through multiplication operations, and stores the results in specific memory locations including a sign flag.
- `format_number_to_buffer`: Formats a number into a buffer by storing a termination marker, then converting the number to decimal digits in reverse order and storing each digit in the buffer.
- `decrement_word_until_odd_zero`: Takes a word from a register, subtracts one, then repeatedly decrements it while skipping odd values until it reaches minus one, at which point it returns.
- `write_hyphens_and_toggle_flag`: Writes a sequence of hyphen characters to a buffer, then toggles a bit flag in a global variable before and after calling another routine.
- `fetch_and_shift_byte_value`: Fetches a byte from memory, shifts it left by one bit, uses the result as an index to access another memory location, and returns a byte value from that location.
- `frag_bsr_lea_moveq_add_dbra_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads 7 into d2, then adds the memory at a0 (advancing a0) to d0, then adds the memory at a0 (advancing a0) to d1, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `process_byte_sequence`: Calls another routine, loads a fixed memory address into a0, loads the value 7 into d2, adds bytes from memory at a0 to d0 and d1 while advancing a0, calls another routine, adjusts a0 by adding 2, then loops back while counting down d2 before returning.
- `process_input_sequence`: Processes input sequence by modifying a counter, updating state variables based on bit tests, and performing conditional operations including arithmetic and memory updates before looping back to process more input.
- `copy_and_compare`: Copies data from one memory location to another in a loop, then compares a value with a global variable and branches based on the result.
- `format_and_copy_data`: Calculates an address based on a global variable and a constant, performs multiple operations including copying data between buffers with offset calculations, formats a number into a buffer, and copies specific byte values from one location to another.
- `frag_bclr_ori`: Short code fragment that clears bit d0 of the memory at a0, then merges 32 into d0, then merges 176 into d0, then merges 64 into d0.
- `update_and_process_counter`: Subtracts two bytes from global memory locations, stores the result on the stack, increments a counter if it's positive, checks various conditions involving global variables and counters, and updates multiple global variables based on calculations with table lookups.
- `load_and_copy_data`: Calculates an address using a global variable and table lookup, then copies 16 longwords from one location to another in a loop.
- `copy_and_process_data`: Copies data between memory locations with offset calculations, then uses a byte value to index into another table and copies the resulting data to a destination.
- `blit_pattern_data`: Writes bitmap pattern data to graphics hardware registers for display rendering, using a global variable to determine pattern offsets and sizes.
- `clear_and_blit`: Clears memory regions and performs multiple bit-block transfers using hardware registers, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32767 to a fixed memory address (2 times in a row), then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_rts`: Short code fragment that copies 33664 to a fixed memory address, then copies 49192 to a fixed memory address, then copies 8192 to the status register, then copies 32767 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 46570 to a fixed memory address, then returns.
- `increment_and_handle_interrupt`: Increments a global byte counter, saves all registers to the stack, calls several routines in sequence, restores registers from the stack, sets an interrupt request bit, and returns with a combined register value.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 4313 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_bclr_bset_rts`: Short code fragment that clears bit 0 of a fixed memory address, then clears bit 7 of a fixed memory address, then sets bit 7 of a fixed memory address (4 times in a row), then returns.
- `frag_move_cmp_blt_beq_clr_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the comparison was less, then compares d0 with a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_move_cmp_blt`: Short code fragment that copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the comparison was less.
- `frag_bchg_rts`: Short code fragment that flips bit 0 of a fixed memory address, then flips bit 7 of a fixed memory address (5 times in a row), then returns.
- `frag_cmpi_bne_clr_rts`: Short code fragment that compares a fixed memory address with 99, then branches if the last result was not zero, then clears a fixed memory address, then compares a fixed memory address with 99, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `init_bitplane_and_display_window`: Writes the bitplane modulo, control, collision, data-fetch and display window registers to set up a full-screen low-resolution playfield.
- `frag_move_rts_5`: Short code fragment that copies 33856 to a fixed memory address, then copies 65535 to a fixed memory address (2 times in a row), then copies 2544 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_moveq_lea_move_bsr_dbra_rts`: Short code fragment that loads 43 into d0, then loads the address of a fixed memory address into a0, then copies d0 to the stack, then calls another routine (3 times in a row), then copies the top of the stack to d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares the memory at an offset from a0 with 1, then branches if the last result was zero, then returns.
- `process_sprite_data`: Processes sprite rendering data by calculating memory offsets based on position and orientation, then performs bit manipulation operations on graphical data using shift and rotate functions before storing results back to memory.
- `frag_cmpi_beq_rts_3`: Short code fragment that compares the memory at an offset from a0 with 2, then branches if the last result was zero, then returns.
- `render_sprite_masked`: Processes sprite data to render masked graphics by performing bit manipulation operations on pixel data from two source tables, applying rotation and logical operations to destination memory locations based on calculated offsets and shift values.
- `render_sprite_masked_2`: Processes sprite rendering data by masking and rotating pixel bits across multiple memory locations, then updates pointers for subsequent iterations.
- `frag_moveq_lea_move_bsr_dbra_rts_2`: Short code fragment that loads 43 into d0, then loads the address of a fixed memory address into a0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `frag_cmpi_beq_rts_4`: Short code fragment that compares the memory at an offset from a0 with 1, then branches if the last result was zero, then returns.
- `frag_moveq_btst_bne_lea_adda_move_bra`: Short code fragment that loads 0 into d0, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a1, then adds the memory at an offset from a0 to a1, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `clear_memory_blocks`: Clears four 16KB memory blocks starting at an address calculated from a global table and a register value, using a loop that decrements a counter.
- `process_bitwise_operations`: Processes 16 rows of 4-word data from one global area, performing bitwise OR operations on each row and then inverting the result, storing back to another global area.
- `combine_word_data`: Processes 32 rows of 4-word data from one global area, performing bitwise OR operations on each row and storing the results to another global area.
- `apply_bitwise_masking`: Applies a bitwise mask to memory locations based on input values, using a loop that processes 8 bytes of data from a source table and modifies corresponding bits in a target area.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `copy_source_to_destination`: Calculates a destination address based on the values in d0 and d1, then enters a loop that copies 8 bytes of data from a source buffer to four different offsets in the destination buffer for each byte read from a0 until a byte containing 255 is encountered.
- `copy_word_data_with_masking`: Copies word data from a source table to a target area, applying bitwise masking operations during the copy process, using a loop that processes 16 words per iteration.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `transfer_word_data`: Transfers word data from a source table to a target area without masking, processing 16 words per iteration in a loop that continues until all input values are processed.
- `clear_8k_block`: Writes zero to a block of memory starting at the address in A0, repeating 512 times over 16 longwords each.
- `copy_8k_block`: Copies 512 blocks of 16 longwords from the address in a0 to the address in a1.
- `interleave_copy_blocks`: Copies 800 groups of 20 words from A0 into four interleaved destination areas based at A1, writing every fifth word to each area.
- `frag_movem_lea_moveq_move_dbra_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads 15 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_lea_asl_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then shifts d1 left by 1, then copies d0 to an indexed entry from a0, then calls another routine, then returns.
- `process_input_values`: Processes input values by comparing them against thresholds and incrementing corresponding bits in a global variable based on the comparisons, using nested loops to handle multiple iterations.
- `decrement_bits`: Decrements specific bit fields in a sequence of words stored in a global area, based on whether certain bit patterns are non-zero, using nested loops for multiple iterations.
- `frag_lea_moveq_clr_dbra_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine, then returns.
- `copy_sixteen_words_doubled`: Copies sixteen words from a fixed source table to a global area, doubling each word by shifting left one bit.
- `frag_cmpi_bne_move_rts`: Short code fragment that compares a fixed memory address with 66, then branches if the last result was not zero, then copies 2144 to a fixed memory address, then copies 2688 to a fixed memory address, then copies 3232 to a fixed memory address, then copies 3776 to a fixed memory address, then returns.
- `frag_move_asl_rts`: Short code fragment that copies the memory at a0 to d0, then shifts d0 left by 1, then copies d0 to a fixed memory address (4 times in a row), then returns.
- `frag_move_asl_rts_2`: Short code fragment that copies the memory at a0 to d0, then shifts d0 left by 1, then copies d0 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 54366 to a fixed memory address, then copies 127 to a fixed memory address, then copies 137 to a fixed memory address, then calls another routine, then returns.
- `update_state_variables`: Updates state variables based on the value of a global byte, setting different values and clearing flags according to comparison results with specific constants.
- `set_flag_bits`: Sets specific bits in a global variable based on comparisons with input values and bit tests, using conditional branches to determine which bits to set depending on the input conditions.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `update_animation_counter`: Increments a byte counter and resets it to zero when it reaches ten, while toggling a bit in another global variable.
- `handle_keyboard_input`: Reads the keyboard serial register and processes its value by rotating and inverting bits before storing it in a global variable.
- `read_joystick_input`: Reads joystick and mouse input data from hardware registers, processes the bit patterns to determine movement directions and button states, and stores the combined result in a global variable.
- `frag_move_lsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then copies 52224 to a fixed memory address, then returns.
- `adjust_global_bytes_and_set_flags`: Adjusts two bytes of a global word by subtracting their own values, tests bits of the result, and conditionally sets bits in the global word.
- `initialize_audio_channels`: Sets up audio DMA and interrupt configuration registers, clears multiple audio volume registers, and initializes several global byte variables to zero.
- `manage_channel_state`: Saves registers to stack, calculates an address using a shift operation, compares a value at that address, stores input values to global variables, calls another routine, and manages bit flags in a global variable based on input parameters.
- `evaluate_global_conditions`: Calls a routine to initialize audio hardware, then tests three global variables for zero or non-zero values and performs conditional calls based on these tests, finally loading a byte from memory into d0 and calling two more routines.
- `frag_move_rts_6`: Short code fragment that copies 55482 to a fixed memory address, then returns.
- `process_interrupt_queue`: Processes interrupt queue entries by checking interrupt status bits, updating state flags in structures, and setting up pointers for interrupt handlers based on the current entry index.
- `initialize_channel_tables_from_index`: Sets DMA and interrupt registers, clears four global bytes, uses a value in d0 to index a table to set up three channel structures with pointers and flags, fills a buffer with an incrementing byte pattern, and writes initial values including a final byte.
- `check_and_combine_flags`: Loads an address into a0, tests a byte at that address, and branches if it's zero.
- `set_flag_and_return`: Sets a byte value to 1 at a specific memory location and returns immediately without performing any other operations.
- `process_channel_data`: Reads and interprets channel sequence data, updating internal state and configuration values based on parsed commands, then returns a processed value.
- `setup_channel_data`: Reads a byte from memory, performs bit masking and arithmetic operations to calculate an index, uses that index to look up a value in a table, and stores a calculated address in a structure.
- `update_channel_sequence`: Processes channel sequence data by reading from memory locations, performing bit operations and arithmetic calculations, and updating pointers and counters in a structure based on the current state.
- `initialize_channel_structure`: Sets up a channel structure with values from another structure, configures DMA and interrupt registers, initializes various fields including a pointer to a handler routine, and sets up timer values for audio playback.
- `frag_lea_bsr`: Short code fragment that loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6, then calls another routine, then loads the address of a location in the code into a6.
- `configure_dma_and_interrupts`: Configures DMA and interrupt settings based on channel data, updates timer values in hardware registers, and decrements a counter before jumping to a handler routine when the counter reaches zero or negative.
- `advance_byte_with_limit`: Adds a byte from a structure in a5 to a byte at an offset in a structure in a6, and if the result is negative, clamps it to a limit byte from a5 and stores a callback pointer in a6.
- `advance_byte_with_limit_2`: Adds a byte value from one structure to a byte in another structure, clamps the result to a limit if it goes below zero, compares with another value, and updates the target byte when the comparison fails.
- `frag_tst_bne_lea_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a6, then returns.
- `update_byte_with_limit`: Adds a byte value from one structure to a byte in another structure, and if the result is negative, clamps it to a limit byte from the second structure.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1657 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### Action Fighter (1988)(Firebird).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_move_rts`: Small routine of 2 instructions that copies (a2)+ to (a1)+, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `process_joystick_input`: Reads joystick and mouse input data from hardware registers, performs bitwise operations on the data, and stores the resulting button state in a global variable.
- `frag_btst_beq_bset_move_lsl_eor_bra`: Short code fragment that tests bit 1 of d0, then branches if the last result was zero, then sets bit 3 of a fixed memory address, then copies d0 to d1, then shifts d1 left by 1, then exclusive-ors d0 into d1, then tests bit 9 of d1, then branches if the last result was zero, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_btst_beq_bset_move_bra`: Short code fragment that tests bit 1 of d1, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then copies a fixed memory address to d0, then tests bit 9 of d0, then branches if the last result was zero, then sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `test_and_set_bits`: Tests a bit in a register, branches if zero, sets a specific bit in a global memory location, performs bitwise operations on the register value, and sets another bit based on the result.
- `frag_btst_beq_bset_movem_rts`: Short code fragment that tests bit 1 of d1, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_move_lsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then shifts d0 right by 8, then copies d0 to a fixed memory address, then copies 52224 to a fixed memory address, then returns.
- `adjust_global_bytes_and_set_flags_2`: Adjusts two bytes of a global word by subtracting their own values, tests bits of the result, and conditionally sets bits in the global word.
- `initialize_audio_registers`: Writes fixed values to multiple audio volume registers and clears several global byte variables related to audio configuration.
- `process_interrupt_event_data`: Reads a pointer from offset 24 of the structure in a0, computes an address by adding 2 plus a signed word at offset 10 of the pointed-to block to a base pointer at offset 6, and stores the result as a long at offset 14.
- `process_blitter_list_entry`: Reads a blitter command descriptor from a pointer at offset 24 of the structure in a0, computes a source address by adding two bytes and a word from the descriptor, stores it at offset 14 and a word from offset 12 into offset 18.
