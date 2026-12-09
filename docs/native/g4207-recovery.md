# Game 4207 (las-vegas (1987)(anco)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04207). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 31 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 261 of 261 named (0 author symbols), 261 of 261 described (85 by rule, 173 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1121 of 1121 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7688 of 7688 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 395753 |
| code | 35164 |
| data | 62002 |
| padding | 7817 |
| unused | 400384 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Las-Vegas (1987)(Anco).adf:run | 2 | 687 | 14 |
| Disk-Validator | 1 | 332 | 1 |
| Ram-Handler | 1 | 1020 | 43 |
| usa0 | 1 | 3 | 1 |
| Las-Vegas (1987)(Anco).adf:test | 1 | 4876 | 171 |
| Las-Vegas (1987)(Anco).adf:wait | 2 | 392 | 12 |
| Las-Vegas (1987)(Anco).adf:NoFastMem | 9 | 319 | 18 |
| Las-Vegas (1987)(Anco).adf:bootblock | 1 | 59 | 1 |

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Las-Vegas (1987)(Anco).adf:run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_game_state_5`: Initializes multiple fields in a data structure based on indexed table lookups and performs bit manipulation on a global variable.
- `update_game_state_13`: Reads a byte from a table using a counter as index, stores it in a structure, increments another counter, and updates multiple fields in the same structure based on calculations involving the counter and table values.
- `update_game_counter`: Increments a game counter stored at offset 16 of a structure, updates a related state field at offset 76, and writes a byte value from a buffer to a calculated memory location based on these counters.
- `update_game_state`: Updates various game state fields including counters, flags, and memory locations based on calculated offsets.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `initialize_structure_fields`: Initializes multiple fields in a data structure pointed to by a1, including setting a counter to zero and copying values from another structure.
- `initialize_structure_2`: Initializes fields in a data structure pointed to by a1, including setting a counter to zero and copying values from another structure.
- `initialize_structure`: Initializes fields in a data structure pointed to by a1, including setting a counter to zero and copying values from another structure.
- `shift_and_store`: Loads a long value from memory at offset 0 of a1, shifts it left by two bits, then uses the result as an index to read a long value from memory at offset 12 of a0 and stores it in d1.
- `update_structure_fields`: Loads data from an array using a shifted index, stores results to multiple offsets in a structure, and performs conditional operations based on counter values.

### Disk-Validator

- `initialize_disk_validator`: Sets up disk validation parameters including buffer offsets, counters, and status flags.

### Ram-Handler

- `initialize_memory`: Sets up memory structures for a data buffer and initializes counters and flags.
- `load_and_execute`: Loads a value from a global variable at offset 25c relative to a2, uses it as an index to access a table, then executes two function calls through global pointers while updating a pointer in a4.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `read_and_execute`: Loads a long value from memory at offset 0 of a1, shifts it left by two bits, then uses the result as an index to read a long value from memory at offset 0 of a0 and stores it in d1.
- `update_and_call`: Loads a long value from memory at offset 0 of a1, shifts it left by two bits, then uses the result as an index to read a long value from memory at offset 12 of a0 and stores it in d1.
- `compute_and_compare`: Loads a long value from memory at offset 616 of a2, shifts it right by nine bits, adds one to the result, then stores this value in memory at offset 4 of a1.
- `initialize_memory_block`: Copies data from an array using a shifted index, sets fixed values at specific offsets, and makes two library calls with different parameters.
- `copy_and_process_data`: Copies memory from one location to another, performs a shift operation, reads from an array using the shifted value, and makes a library call with specific parameters.
- `frag_move_lsl_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a1 to d2, then copies an indexed entry from a0 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `transfer_and_calculate`: Copies data from array entries using shifted indices, performs bit operations, makes a library call, and handles conditional branching based on result values.
- `frag_move_cmp_bne_lsl_bra`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_lsl_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_nop_tst_bne_move_moveq_bra`: Short code fragment that pauses for one no-operation step, then tests d2, then branches if the last result was not zero, then copies 232 to the memory at an offset from a2, then loads 0 into d1, then jumps to another point in the code.
- `copy_and_loop_2`: Copies data between arrays using shift operations to compute indices, updates memory locations with computed values, and clears a specific field in the source structure before branching to another location.
- `copy_and_loop`: Computes array indices using shift operations, copies data from one array to another, updates memory locations with computed values, and performs a loop that continues until a counter reaches a specific value.
- `copy_and_update_arrays`: Calculates array indices using shift operations, copies data between arrays, updates memory locations with computed values, and performs loop control operations.
- `load_and_branch_2`: Loads values from memory locations, performs arithmetic operations on pointers, stores computed results, and branches conditionally based on a test result.
- `load_and_branch`: Loads long values from memory at offsets 20, 4, and 8 of a1 into d3, d2, and d1 respectively.
- `frag_move_moveq_lea_jsr_tst_bne_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `check_and_continue_2`: Loads long values from memory at offsets 20 and 8 of a1 into d2 and d1 respectively.
- `frag_moveq_movea_jsr_move_tst_bne_bra`: Short code fragment that loads 24 into d1, then loads 68 into d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies 221 to the memory at an offset from a2, then loads 0 into d1, then jumps to another point in the code.
- `initialize_and_copy`: Loads a long value from memory at offset 8 of a1, shifts it left by two bits, then uses the result as an index to read a long value from memory at offset 12 of a0 and stores it in d3.
- `update_counter_and_copy`: Updates a counter value, performs conditional checks, copies byte values between memory locations, and makes library calls with different parameters.
- `process_and_branch`: Loads values from memory locations, makes library calls with different parameters, and performs conditional branches based on result comparisons.
- `frag_move_moveq_lea_jsr_tst_bne_bra_2`: Short code fragment that copies the memory at an offset from a1 to d2, then copies the memory at a1 to d1, then loads 28 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `check_and_continue`: Performs conditional checks on data values, compares against fixed constants, and branches to different locations based on comparison results.
- `frag_move_moveq_bra`: Short code fragment that copies 212 to d1, then copies d1 to the memory at an offset from a2, then loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_add_move_lsl_bra`: Short code fragment that loads 3 into d1, then adds the memory at a1 to d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to the memory at an offset from a2, then jumps to another point in the code.
- `update_and_check_2`: Computes a value by adding a field to a register, shifts the result left by two bits, uses it as an index to read from memory, performs a library call, and branches based on the test result.
- `update_and_check`: Loads a long value from memory at offset 608 of a2, shifts it left by two bits, then uses the result as an index to read a long value from memory at offset 0 of a0 and stores it in d1.
- `validate_and_set_flag_2`: Reads a byte value from an array, stores it to memory, performs comparisons with fixed constants, and branches based on the comparison results.
- `frag_moveq_move_bra`: Short code fragment that loads 1 into d1, then copies d1 to the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_and_compare`: Loads data from an array using shifted indices, makes a library call, applies bitwise operations, and performs multiple conditional comparisons with different constants.
- `frag_addq_move_cmp_bge_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was greater or equal, then loads 255 into d1, then jumps to the address in a6.
- `load_and_store_counter`: Loads a value from memory at offset 1836 of a4 into a4, then calls a routine and stores the result in memory at offset 8 of a1.
- `update_counter_3`: Updates a counter value by incrementing it and comparing against another value, branching to different locations based on the comparison result.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `frag_move_moveq_lea_jsr_tst_bne_bra_3`: Short code fragment that copies d3 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `process_memory_operations`: Performs multiple memory read and write operations with various offsets, including clearing and setting specific memory locations, and handles conditional jumps based on test results.
- `frag_nop_clr_move_bra`: Short code fragment that pauses for one no-operation step, then clears the memory at an offset from a1, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_and_increment`: Copies data between memory locations using calculated offsets, increments a counter, and loops back to process the next element until reaching a limit.

### usa0

- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### Las-Vegas (1987)(Anco).adf:test

- `initialize_system`: Initializes system libraries and allocates memory for graphics resources, setting up display and audio hardware registers while configuring global variables for subsequent game operations.
- `frag_move_cmpi_beq_rte`: Short code fragment that copies 128 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then returns from the exception.
- `frag_move_rte`: Short code fragment that copies 0 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 128 to a fixed memory address, then returns from the exception.
- `initialize_disk_validator_2`: Initializes disk validation routines by setting up audio registers, clearing status flags, and configuring DMA channels.
- `initialize_game_state_11`: Initializes multiple global variables with specific values and configures input handling by clearing a bit in a hardware register, then enters a loop that processes sprite data and updates game state variables based on comparisons.
- `initialize_game_state_2`: Initializes multiple global variables with specific values and configures input handling by clearing a bit in a hardware register, then enters a loop that updates state based on comparisons and conditional branches.
- `initialize_game_objects`: Initializes game object positions and states by setting coordinates and counters, then performs conditional checks on object statuses before jumping to a state update routine.
- `update_game_state_6`: Updates game state variables including counters and flags based on conditional checks, then performs graphics rendering operations.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `initialize_game_state_13`: Initializes game state variables based on a condition value, storing byte values from registers to specific memory locations.
- `initialize_game_state_12`: Initializes game state variables based on a condition value, storing byte values from registers to specific memory locations.
- `update_game_state_21`: Updates game state variables including counters and flags, performs arithmetic operations on position values, and manages memory locations for sprite rendering.
- `frag_clr_move_cmp_bne_movea`: Short code fragment that clears d0, then copies 0 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then clears d0, then copies 28908 to a0.
- `check_and_update_state`: Compares a byte value from a table with a global variable, updates a word-sized counter in global memory based on the comparison result, and jumps to another routine if values match.
- `update_frame_counter`: Updates a frame counter in global memory based on the value of another global variable, with specific thresholds triggering different counter values, then calls another routine twice and decrements the counter.
- `update_game_state_7`: Updates a game state counter and performs conditional operations based on its value, including setting global variables and calling other routines.
- `setup_audio_channel_3`: Configures audio parameters for a channel by writing multiple values to global variables at specific offsets, then jumps to another routine.
- `initialize_audio_channel_2`: Sets up audio parameters including sample address, volume, period, and length, configures interrupt and DMA control registers, then enables audio output.
- `update_counter`: Increments a global counter and compares it to three, resetting it to one if the comparison is false.
- `initialize_audio_channel`: Sets up audio parameters including sample address, volume, period, and length, configures interrupt and DMA control registers, then enables DMA for audio output.
- `frag_cmpi_bne_move_jmp`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 176 to a fixed memory address, then copies 177 to a fixed memory address, then jumps to another point in the code, then copies 176 to a fixed memory address, then copies 189 to a fixed memory address.
- `update_game_state_28`: Updates game state variables including counters and flags based on input from hardware registers, then performs division operations.
- `update_game_state_25`: Updates game state variables including counters and flags based on input from hardware registers, then performs division operations.
- `frag_cmpi_bne_move_jmp_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 176 to a fixed memory address, then copies 177 to a fixed memory address, then jumps to another point in the code, then copies 176 to a fixed memory address, then copies 189 to a fixed memory address.
- `update_game_state_26`: Reads a global variable, conditionally updates other global variables based on its value, and performs arithmetic operations on counters before jumping to another routine.
- `update_game_state_22`: Updates game state variables based on conditional logic, modifies counters and flags, and handles different execution paths through branching.
- `update_game_counters`: Updates game counters by dividing a value from a global variable by ten, storing the result in another global variable, and decrementing the counter until it reaches zero.
- `update_game_state_2`: Updates internal game state variables including counters and flags based on input from hardware registers, then performs division operations on a global value before storing the result back to another global variable.
- `frag_move_jsr_cmpi_bne_jmp`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 250 to a fixed memory address, then copies 43 to a fixed memory address, then jumps to another point in the code, then copies 108 to a fixed memory address, then copies 106 to a fixed memory address.
- `update_game_state_17`: Updates a global counter and handles joystick input by reading hardware registers, then writes specific values to multiple global variables based on conditional logic.
- `initialize_screen_data`: Writes fixed values to multiple global variables at specific offsets, then conditionally updates a counter based on a comparison result from another global variable.
- `load_screen_data`: Reads screen-related data from a global table, performs arithmetic operations on it, and stores the results into multiple global variables.
- `update_game_state_14`: Updates game state variables including screen coordinates and sprite positions based on input from a global variable table, then calls graphics rendering functions.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `initialize_game_state_3`: Clears several global variables and initializes game state data based on a lookup table.
- `update_game_state_3`: Updates game state variables based on a counter value, writing data to global memory locations.
- `frag_addi_cmp_bne_clr`: Short code fragment that adds 1 to d0, then compares d0 with 3, then branches if the last result was not zero, then clears d0.
- `update_game_state_23`: Updates multiple global variables based on conditional checks and arithmetic operations, then performs a series of calls to another routine with specific parameter sequences.
- `scan_and_update`: Scans a table for a matching value and updates a global variable with data from the table.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_move_jsr_subi_cmpi_bgt_jmp`: Short code fragment that copies 40 to a fixed memory address, then calls another routine (2 times in a row), then subtracts 1 from a fixed memory address, then compares a fixed memory address with 0, then branches if the comparison was greater, then jumps to another point in the code.
- `open_disk_files`: Opens and reads disk files for validator initialization, storing file handles in a global variable and performing multiple read operations with different buffer addresses.
- `load_sprite_files`: Loads sprite image files from disk by opening and reading data into memory locations, using different file paths and handling multiple sprite resources.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_30_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_30_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_30_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_30_5`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_30_6`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `update_sprite_positions`: Updates sprite positioning and rendering parameters in a loop structure, calculating coordinates based on counters and performing graphics operations with varying parameters.
- `render_sprite_graphics`: Performs graphics rendering operations for sprites by calculating positions, calling scroll raster functions, and updating sprite state counters with conditional logic.
- `scroll_screen_area`: Executes screen scrolling operations using graphics library calls, calculating raster coordinates based on input parameters and performing vertical scrolling calculations.
- `update_game_state_8`: Updates game state variables including screen coordinates and sprite positions based on input from a global variable table, then calls graphics library functions to render elements.
- `frag_move_rts`: Short code fragment that copies d0 to an indexed entry from a0, then returns.
- `calculate_random_value`: Calculates a pseudo-random value using division and multiplication operations with CIA timer values and array indexing, updating a counter after each calculation.
- `call_library_vector_30_7`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `process_sprite_data_1`: Processes sprite data by loading coordinates from a table, performing arithmetic operations on position values, and calling a graphics rendering routine with calculated parameters.
- `process_sprite_data_2`: Processes sprite data by loading coordinates from a table, performing subtraction operations on position values, and calling a graphics rendering routine with calculated parameters.
- `setup_mouse_handler`: Initializes mouse input handling by setting up data pointers and installing an interrupt server, then returns.
- `handle_mouse_input`: Processes mouse movement data from hardware registers, updates position values with boundary checks, and stores the results in global variables for later use.
- `calculate_position_delta`: Calculates position deltas and updates values based on comparison results, handling overflow conditions and performing arithmetic operations with signed word values.
- `write_digit_characters`: Writes digit characters to a buffer by loading values from global variables, adding ASCII offset, and calling graphics library functions to display numeric data.
- `update_collision_flag`: Updates a collision flag based on comparisons between multiple values from global memory locations, and returns immediately if any comparison fails.
- `frag_andi_beq_rts`: Short code fragment that masks a fixed memory address with 64, then branches if the last result was zero, then returns.
- `handle_animation_frame`: Processes animation data by reading bytes from a table, calling a library routine with specific parameters, incrementing an index, and resetting it to zero when reaching a threshold value.
- `frag_move_clr_cmpi_bne_jmp`: Short code fragment that copies 1 to a fixed memory address, then clears d0, then clears d1, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 250 to a fixed memory address, then copies 43 to a fixed memory address, then jumps to another point in the code, then copies 108 to a fixed memory address, then copies 106 to a fixed memory address.
- `update_slot_machine`: Updates slot machine game state by checking win conditions, managing counters, and controlling display graphics based on input from hardware registers.
- `update_game_objects`: Updates positions and states of game objects by loading coordinates and counters, then performing conditional checks on object statuses before proceeding with initialization and state transitions.
- `initialize_graphics`: Initializes graphics data by clearing three longword values at fixed offsets, then performs three sequential library calls with specific word parameters.
- `frag_move_jsr_rts`: Short code fragment that copies 255 to d0, then copies 115 to d1, then copies 17 to d4, then copies 4 to d5, then calls another routine, then returns.
- `frag_move_jsr_rts_2`: Short code fragment that copies 72 to d0, then copies 106 to d1, then copies 34 to d4, then copies 19 to d5, then calls another routine, then returns.
- `frag_move_jsr_rts_3`: Short code fragment that copies 108 to d0, then copies 106 to d1, then copies 34 to d4, then copies 19 to d5, then calls another routine, then returns.
- `update_game_state_4`: Updates internal game state based on a global counter, modifies multiple global variables, and handles conditional logic for different game phases.
- `read_joystick_input`: Reads joystick position data from hardware registers and performs bit manipulation to extract and invert button states, returning a combined 2-bit value.
- `frag_move_addi_cmp_bne_rts`: Short code fragment that copies 0 to d0, then copies 0 to d1, then adds 1 to d1, then compares d1 with a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_jmp_subi_jsr_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then jumps to another point in the code, then subtracts 1 from a fixed memory address, then calls another routine, then returns.
- `frag_cmpi_beq_move_subi_jsr_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies 9 to a fixed memory address, then subtracts 1 from a fixed memory address, then calls another routine, then returns.
- `frag_cmpi_beq_move_subi_jmp`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies 1 to a fixed memory address, then subtracts 1 from a fixed memory address, then jumps to another point in the code, then subtracts 1 from a fixed memory address, then copies 10 to a fixed memory address, then jumps to another point in the code.
- `increment_counters`: Increments counter variables and handles overflow conditions by resetting counters and updating related game state values when thresholds are reached.
- `frag_cmpi_bne_addi_move_jsr_rts`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was not zero, then adds 1 to a fixed memory address, then copies 0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_jsr_jmp`: Short code fragment that copies 247 to d0, then copies 132 to d1, then copies 5 to d2, then copies 73 to d3, then copies 33 to d4, then copies 9 to d5, then calls another routine, then copies 500 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `update_card_values_2`: Reads card values from a table using an index, increments the index, and stores the result back into global variables.
- `update_game_state_34`: Updates game state variables based on condition values stored in registers, writes byte values to specific memory locations, and initializes game state variables depending on a condition value.
- `update_game_state_33`: Updates game state variables based on condition values stored in registers, writes byte values to specific memory locations, and initializes global variables through table lookups.
- `validate_and_set_flag`: Compares a register value with fixed constants, updates a global flag based on the comparison results, and jumps to different code locations depending on the outcome.
- `update_card_values`: Updates card values based on a lookup table, increments a counter, and handles overflow by resetting the counter and updating related global variables.
- `update_game_state_35`: Updates game state variables based on card values and increments counters.
- `update_game_state_29`: Updates game state variables based on conditional checks and table lookups, then clears and reinitializes several global variables before returning.
- `check_game_state`: Checks a condition based on a global variable's value and updates another global variable accordingly, then jumps to different locations depending on the result.
- `load_and_store_coordinates`: Loads coordinate values from a table using an index calculation, stores them in global variables, and updates one of the stored values based on a condition check.
- `initialize_game_state_6`: Initializes several global variables with specific values, calculates a combined digit value from two byte inputs, and sets up memory locations for subsequent game data processing.
- `update_game_state_9`: Updates game state variables including scores and counters, performs conditional updates based on comparison results, and manages audio channel setup.
- `update_game_state_15`: Reads a hardware register to detect input events, updates global variables based on comparison results, and configures drawing parameters for sprite rendering.
- `update_game_state_16`: Reads a value from a global variable, updates another global variable with it, and performs conditional operations based on the read value.
- `handle_input_and_update_2`: Reads a hardware register to detect input signals, updates global variables based on comparison results, and manages state transitions through conditional jumps.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `draw_sprite_frame`: Sets up drawing parameters for two sprite frames and calls rendering routines with specific coordinate and size values.
- `update_game_counter_2`: Increments a game counter stored in a global variable and checks if it reaches a threshold value of 100.
- `frag_cmpi_bne_move_jmp_3`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 259 to a fixed memory address, then copies 86 to a fixed memory address, then jumps to another point in the code, then copies 143 to a fixed memory address, then copies 0 to a fixed memory address.
- `update_game_state_27`: Updates global variables based on comparisons and arithmetic operations, including incrementing counters and adjusting digit values.
- `update_sprite_animation`: Updates sprite animation state by reading from a lookup table, incrementing an animation frame counter, and configuring audio settings based on the current frame.
- `update_sprite_positions_2`: Calculates and updates sprite position coordinates based on input values, then configures audio settings and manages game state variables including counters and flags.
- `update_game_state_30`: Updates game state variables including scores and counters, performs conditional updates based on comparison results, and manages audio channels.
- `update_game_state_31`: Updates game state variables including scores and counters, performs conditional updates based on comparison results, and manages audio channels.
- `frag_move_jsr_jmp_2`: Short code fragment that copies 246 to a fixed memory address, then copies 241 to a fixed memory address, then calls another routine, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `update_game_state_10`: Updates a global counter and performs conditional operations based on its value, including handling display updates and state transitions.
- `update_game_state_11`: Updates a global counter and performs conditional rendering operations based on its value, then calls library functions to handle display and input processing.
- `render_sprite_segments`: Configures drawing parameters for multiple sprite segments and calls rendering routines with different coordinate and size values.
- `update_sequence_index`: Reads a byte from a table using an index from a global variable, updates another global variable with the byte value, and performs conditional updates to a sequence counter based on the byte's value.
- `initialize_sequence`: Initializes a sequence of bytes in a memory buffer with incrementing values starting from a base value, then performs a series of swaps and updates on global variables based on random number generation.
- `load_and_display_digits`: Loads two 16-bit values from memory, divides each by ten to extract tens and units digits, stores the tens digit in a global variable, adds ASCII '0' to form a character, and stores that character in another global variable.
- `configure_audio`: Configures audio settings by calling library functions to set up channel parameters, updates global variables with computed values based on game state, and handles conditional logic for different difficulty levels.
- `calculate_score_values`: Reads a word value from a global variable, performs arithmetic operations including multiplication and addition, then stores the result in another global variable.
- `frag_cmpi_blt_bgt_move_jmp`: Short code fragment that compares a fixed memory address with 2, then branches if the comparison was less, then compares a fixed memory address with 9, then branches if the comparison was greater, then copies 3 to d2, then jumps to another point in the code, then copies 2 to d2.
- `update_sprite_position`: Calculates new sprite coordinates based on input values, updates global position variables, and branches to different routines based on input conditions.
- `frag_cmpi_bne_move_jmp_4`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 43 to d1, then jumps to another point in the code, then copies 53 to d1.
- `set_sprite_attributes_2`: Loads sprite parameters from global variables, compares a sequence value against specific thresholds, and sets different sprite attributes based on the comparison results.
- `set_sprite_parameters`: Sets sprite attributes and parameters based on a comparison with a global variable, performing different operations depending on the value of that variable and calling another routine to update sprite settings.
- `set_sprite_attributes`: Loads a constant value into a register, calls another routine, then sets specific values in global variables based on comparisons with predefined constants.
- `update_animation_counter`: Increments a global counter and decrements another global counter, then branches back to the beginning if the second counter is non-zero.
- `handle_input_conditions`: Checks specific input conditions and branches to different code paths based on comparison results, setting up parameters for subsequent rendering operations.
- `frag_move_jsr_rts_4`: Short code fragment that copies 8 to d2, then copies 12 to d3, then copies 26 to d4, then copies 34 to d5, then calls another routine, then returns.
- `generate_random_number`: Calculates a pseudo-random number by calling another routine, performing division and subtraction operations, then returns either the calculated value or a fixed constant of 1.
- `process_game_data`: Initializes data structures, loads values from a table using index calculations, performs comparisons with stored values, and calls a graphics library function to render data.
- `initialize_game_state_8`: Initializes several global variables with specific values, calculates a combined digit value from two byte inputs, and sets up memory locations for game state management.
- `initialize_game_state_9`: Initializes game data structures by loading values from a table, performing calculations on byte values, and setting up score-related variables.
- `update_game_state_18`: Updates a global variable with the value from another global variable, clears a third global variable, initializes a table with zero values, and sets multiple global variables to specific constants before returning.
- `frag_cmpi_bne_move_jmp_5`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 259 to d0, then copies 86 to d1, then jumps to another point in the code, then copies 143 to d0, then copies 0 to d1.
- `frag_move_jsr`: Short code fragment that copies 7 to d2, then copies 165 to d3, then copies 27 to d4, then copies 8 to d5, then calls another routine, then copies 0 to a fixed memory address.
- `handle_input_and_update`: Reads the joystick/mouse fire button status from a hardware register, increments a global counter when the button is pressed, and updates game state variables based on the counter's value.
- `reset_audio_state`: Clears two global variables and checks conditions based on other global variables, then calls another routine.
- `frag_cmpi_bne_move_jmp_6`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 259 to a fixed memory address, then copies 86 to a fixed memory address, then jumps to another point in the code, then copies 143 to a fixed memory address, then copies 0 to a fixed memory address.
- `update_game_state_5`: Updates game state variables based on conditions involving global counters and flags, then writes a value to a global variable at offset 26.
- `update_game_logic`: Updates game state variables based on input conditions and performs conditional calculations, including handling sprite rendering parameters and score display updates.
- `update_game_state_32`: Updates game state variables including counters and flags based on input conditions, then performs conditional calculations and assignments to global variables.
- `update_game_timer`: Updates a global timer variable by adding a fixed value, checks if the timer exceeds a threshold, and resets it when necessary.
- `initialize_audio_playback`: Sets up audio playback by configuring sample address, volume, period, and length values, then enables DMA and interrupt settings.
- `update_game_state_20`: Updates multiple global variables based on arithmetic operations and comparisons, then initializes audio playback settings and triggers interrupt handlers.
- `frag_jsr_move_sub_add_jmp`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then subtracts d0 from a fixed memory address, then copies a fixed memory address to d0, then adds d0 to a fixed memory address, then calls another routine, then copies 1000 to a fixed memory address, then copies 80 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_cmpi_blt_bne`: Short code fragment that copies 2 to a fixed memory address, then compares a fixed memory address with 11, then branches if the comparison was less, then copies 10 to a fixed memory address, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 11 to a fixed memory address.
- `update_game_state_24`: Updates game state variables including counters and flags based on conditional checks, then initializes audio playback settings and triggers interrupts.
- `initialize_game_state`: Initializes game state variables including counters and flags, sets up display parameters, and prepares for gameplay by configuring global variables and calling initialization routines.
- `compare_and_update`: Compares two global variables and updates game state based on their relationship, then initializes audio playback settings and triggers interrupt handlers.
- `initialize_and_draw`: Sets up graphics parameters for two drawing operations and calls a graphics routine twice with different coordinate values.
- `update_game_state_19`: Increments a global counter and updates display values based on game conditions, then calls multiple routines to handle game logic and rendering.
- `handle_game_state`: Checks a global counter and conditionally updates game state variables, then calls display update routines.
- `update_score_display_2`: Converts a numeric value into ASCII digits for display, handling multi-digit numbers by separating individual digits and storing them in a global variable.
- `update_score_display`: Updates a numeric value in a global variable, converts it to ASCII digits for display, and handles digit separation for multi-digit numbers.
- `update_and_display_number_3`: Updates a global variable with arithmetic operations, converts the result to ASCII representation, and displays characters using library calls.
- `update_and_display_number_2`: Updates a global variable with arithmetic operations, converts the result to ASCII representation, and displays characters using library calls.
- `update_and_display_number`: Updates a number in a global variable, performs arithmetic operations on it, converts the result to ASCII, and displays the character using a graphics library function.
- `update_game_counters_2`: Updates several global variables based on comparisons and arithmetic operations, including incrementing counters and adjusting digit values.
- `process_sprite_data`: Initializes several global variables, loops through sprite data, compares values, updates global variables based on comparisons, and calls another routine when conditions are met.
- `frag_move_cmp_bgt_jmp_sub`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater, then copies 0 to a fixed memory address, then jumps to another point in the code, then subtracts a fixed memory address from d0, then copies d0 to a fixed memory address.
- `update_counter_2`: Loads a global variable, compares it with another global variable, branches if the first is greater, resets the first variable to zero, then updates the first variable by subtracting the second one from it.
- `process_sprite_animation`: Loads values from global variables into registers, calls a library routine with sprite data, increments counters, and resets them when reaching a threshold value.
- `load_and_offset_buffers`: Allocates memory blocks of specific sizes and stores pointers to these allocations in global variables.
- `setup_audio_channel`: Initializes audio channel 0 with specific volume, period, and length values while enabling DMA and interrupts, then calls another routine before restoring initial state.
- `configure_audio_output`: Sets up audio output parameters including sample address, volume, period, and length, enables DMA and interrupts, then calls a subroutine and restores audio settings.
- `initialize_sound_dma`: Configures DMA channel 0 for audio playback by setting up the sample address, volume, period, and length, then enables DMA and interrupts.
- `adjust_sample_address`: Modifies a sample address by adding a fixed offset, then configures audio parameters including volume, period, and length before enabling DMA and interrupts.
- `set_audio_parameters`: Configures audio channel 0 with specific parameters including sample address, volume, period, and length, sets a flag, then enables DMA and interrupts.
- `setup_audio_sequence`: Initializes audio playback by setting up sample address, volume, period, and length values, configures interrupt and DMA settings, then calls another routine.
- `configure_audio_settings`: Sets up audio parameters including sample address, volume, period, and length, configures interrupt and DMA control registers, then enables audio output.
- `initialize_audio_output`: Configures audio channel 0 with specific sample address, volume, period, and length settings, enables interrupts and DMA before calling a subroutine and restoring initial state.
- `setup_audio_channel_2`: Initializes audio parameters including sample address, volume, period, and length, configures interrupt and DMA control registers, then enables audio output with specific settings.
- `configure_audio_dma`: Sets up audio channel 0 with sample address, volume, period, and length values, configures interrupt and DMA control registers, then enables audio playback with specific parameters.
- `setup_audio_dma`: Configures audio DMA parameters including volume, period, length, and enables DMA channels while setting up a global variable with a routine address.
- `initialize_game_state_10`: Initializes game data structures by loading values from a table, performing calculations on byte values, and setting up score-related variables.
- `initialize_disk_validator_3`: Sets up audio registers for disk validation sounds, configures DMA channels, and initializes global variables related to audio playback and interrupt handling.

### Las-Vegas (1987)(Anco).adf:wait

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_game_state_7`: Initializes game state variables by reading values from a table using an index, clears specific memory locations, and performs conditional checks on character data.
- `update_character_data`: Reads character data from a table using shifted indices and stores results at specific offsets in a structure.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_timer_values`: Reads a timer value from a structure, divides it by two, stores the result in another field, copies the original value to a third field, performs a time subtraction operation using a constant, and stores the final result in a fourth field.
- `initialize_game_state_4`: Initializes game state variables by reading values from a table using an index, clears specific memory locations, and performs conditional checks on character data from a buffer.
- `validate_digit_range`: Checks if a character from a buffer falls within the decimal digit range 0-9, and performs conditional operations based on the result.
- `update_game_state_12`: Reads byte values from a table using an index, adjusts them by subtracting 48, stores results in structure fields, and performs iterative operations based on counters and conditions.
- `process_game_loop`: Initializes counters and performs iterative operations with nested loops, calling external handlers and updating state variables.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Las-Vegas (1987)(Anco).adf:NoFastMem

- `initialize_game`: Initializes game resources by setting up memory structures and opening necessary files.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `wait_for_alloc_vector_release`: Hooks the memory allocation vectors and repeatedly delays while checking whether they are still in use.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_set_function`: Library stub: loads its arguments and the exec library base, calls SetFunction and returns its result to the caller.
- `frag_bset_movea_jmp`: Short code fragment that sets bit 1 of d1, then copies a fixed memory address to a0, then jumps to the address in a0.
- `frag_bset_movea_jmp_2`: Short code fragment that sets bit 1 of d1, then copies a fixed memory address to a0, then jumps to the address in a0.

### Las-Vegas (1987)(Anco).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
