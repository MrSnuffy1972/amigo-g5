# Game 2770 (AuntArcticAdventure v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02770). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2074133 top-level bytes in 37 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 276 of 276 named (0 author symbols), 276 of 276 described (97 by rule, 165 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2667 of 2667 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 130816 bytes, 54 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12698 of 12698 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 781109 |
| code | 61274 |
| data | 1231721 |
| padding | 29 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 62 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 182 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5818 | 176 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 38 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 44 | 23 |
| aunt_arctic_adventure (raw code file, load address unknown) | 1 | 6537 | 54 |

## Cases handled

- AuntArcticAdventure_v1.0/AuntArcticAdventure_v1.0.hdf: hard-disk image (AmigaDOS OFS, 2208 blocks): its filesystem parses and all 30 files in it are byte-identical to the extracted tree AuntArcticAdventure_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- runtime segment an address: 172 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2415 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 33 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- AuntArcticAdventure_v1.0/AuntArcticAdventure_v1.0_hdf/AuntArcticAdventure/data/aunt_arctic_adventure: raw code file no run loaded verbatim: recovered position-independently (load address unknown)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `save_restore_context` (runtime segment an address): Saves and restores processor registers and hardware state by pushing and popping register values onto/from the stack, configuring interrupt settings, and managing audio hardware registers during execution. Kind: disk hardware check. Pass path: ADKCON register is set correctly and disk hardware responds as expected.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_game_and_jump`: Sets up function pointers in a table, calls another routine with specific parameters, performs a comparison operation, and then sets up multiple jump targets in memory before jumping to a specific address.
- `frag_move_moveq_cmp_beq_dbra_rts`: Short code fragment that copies d0 to the stack, then loads 10 into d0, then copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `handle_keyboard_input`: Reads a byte from the keyboard serial register and stores it in a global variable, then clears the keyboard serial register and sets bit 6 of the CIAA control register before calling another routine.
- `call_indirect_function`: Loads a function pointer from a table, calls that function, and returns zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_bsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a7, then calls another routine (7 times in a row), then jumps to another point in the code.
- `update_mouse_counter`: Reads mouse movement data from a hardware register, compares it to specific thresholds, updates a global counter based on the comparison results, and clears certain hardware registers when the counter reaches specific values.
- `copy_animation_data_2`: Calculates an offset using a table and copies two bytes from that location to specific memory addresses, then increments a frame counter and resets it when it reaches a threshold value.
- `process_joystick_input`: Reads joystick and mouse button states from hardware registers, compares them with stored values, updates global variables based on the comparison results, and calls another routine using an offset calculated from those variables.
- `frag_moveq_bra`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
- `frag_move_cmpi_beq_addq_bra`: Short code fragment that copies a location in the code to d0, then compares d0 with 49, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `decrement_and_divide`: Decrements a global byte variable and performs division on the result, then calls another routine with the computed value.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 32767 to the memory at an offset from a5 (3 times in a row), then copies an address to the memory at an offset from a5, then clears the memory at an offset from a5, then copies 34752 to the memory at an offset from a5, then clears the memory at an offset from a5, then clears a fixed memory address, then returns.
- `initialize_dma_and_interrupts`: Sets up DMA and interrupt registers with specific values, clears certain memory locations, initializes a timer value, and jumps to another routine after setting up the stack pointer.
- `frag_lea_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0, then clears the memory at an offset from a0 (7 times in a row), then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `fill_memory_with_zeros`: Copies data from one memory area to another in a nested loop structure, then fills a 40-byte region starting at a specific address with zeros using a decrementing counter.
- `copy_table_data_2`: Calculates an offset from a global table using an input value, then copies several bytes from that table into a destination structure at specific intervals.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_interrupts_and_stack`: Enables interrupts by setting bit 15 of the interrupt enable register, sets up the stack pointer to a specific memory location, and executes a trap instruction before performing several no-op operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game`: Initializes global game state and hardware registers including DMA control and coprocessor settings, then enters a loop waiting for specific conditions before enabling interrupts and setting up vertical blanking handlers.
- `initialize_game_state`: Initializes global game variables and hardware registers including DMA control and coprocessor settings, then enters a loop waiting for specific input conditions before proceeding with further initialization.
- `frag_bra_move_rts`: Short code fragment that jumps to another point in the code, then copies 0 to a fixed memory address, then returns.
- `frag_lea_move_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1, then compares the memory at a1 (advancing a1) with an address, then branches if the last result was not zero, then returns.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 40 to d0, then copies 29 to d1, then calls another routine, then returns.
- `execute_graphics_operations`: Performs multiple graphics library operations with different memory addresses, copies data between buffers using a loop, and manages a counter that increments through a range.
- `jump_table_handler`: Loads addresses from global variables, sets up parameters, and jumps to a fixed memory location using a jump table entry.
- `configure_blitter_parameters`: Sets up blitter parameters by calculating memory addresses from global variables, stores those addresses in memory locations, and executes blitter operations.
- `write_two_value_pairs`: Writes two fixed value pairs into shared variables and returns.
- `vertical_sync_wait`: Waits for specific vertical blanking intervals by polling a hardware register until certain conditions are met, then sets interrupt enable flags.
- `frag_lea_move_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `memory_copy_loop`: Copies word-sized data from two source tables to corresponding destination locations using loop counters and address arithmetic.
- `frag_lea_move_adda_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 31 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d0, then returns.
- `copy_memory_blocks`: Copies data between memory locations using two separate loops with different counters and source/destination addresses when a global variable is non-zero.
- `conditional_data_transfer`: Processes a global variable through bit manipulation and comparisons, conditionally calling routines and performing memory transfers based on the results.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the last result was not zero, then returns.
- `check_input_conditions`: Tests input flags against specific values and branches based on comparison results, clearing a memory location if certain conditions are met.
- `frag_move_cmpi_bne_bra`: Short code fragment that copies 1 to a fixed memory address, then compares a fixed memory address with 205, then branches if the last result was not zero, then compares a fixed memory address with 6, then branches if the last result was not zero, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `update_input_flags`: Updates multiple global variables based on the value of a character input stored at a fixed memory location, setting flags to either 0 or 1 depending on the input character.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `handle_game_state`: Reads a global variable and calls different routines based on its value, with specific handling for values 0 through 10.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_text_characters`: Iterates through a character string to skip spaces, converts characters using a lookup table, and updates counters while managing a state machine.
- `setup_blitter_dma`: Configures blitter registers for two DMA operations with specific parameters, waits for DMA completion between each, and sets up different blitter configurations for a second sequence of operations.
- `frag_move_rts_2`: Short code fragment that copies the memory at a4 (advancing a4) to the memory at a5, then copies the memory at a4 (advancing a4) to the memory at an offset from a5 (7 times in a row), then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at a5, then clears the memory at an offset from a5 (7 times in a row), then returns.
- `convert_ascii_char`: Converts ASCII characters to numeric values by mapping lowercase letters to 0-25, digits to 26-35, and handling special cases for specific byte values.
- `frag_jsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `update_graphics_position`: Modifies a global value based on input conditions, calculates memory addresses using multiplication and addition, and writes values to memory locations in a loop.
- `check_game_state`: Checks a global variable's value and updates multiple global variables based on conditional checks.
- `update_joystick_input`: Clears several global variables, reads joystick input from hardware registers, and sets flags based on joystick button states and input character comparisons.
- `update_game_state_2`: Updates multiple global variables based on conditional checks and performs arithmetic operations on counters.
- `frag_move_mulu_addi_rts`: Short code fragment that copies a fixed memory address to d0, then multiplies d0 by 18 (unsigned), then adds 94 to d0, then copies d0 to a fixed memory address, then adds 18 to d0, then copies d0 to a fixed memory address, then returns.
- `process_joystick_movement`: Processes joystick input to update movement direction and position values, performs boundary checks, and calculates memory addresses for data operations.
- `execute_render_operations`: Calls a rendering routine multiple times with different parameters, updates memory addresses, and performs a loop that decrements a counter.
- `initialize_memory_block`: Clears a block of memory by setting each word to zero, then calls a rendering routine with specific parameters.
- `check_and_process_value`: Loads a value from a global variable, compares it with another global value, and if the condition is met, calls two routines and returns zero; otherwise, it returns minus one.
- `format_number_to_string`: Initializes character arrays with specific byte values, processes a number through division operations, and converts the results to individual digits stored in memory.
- `frag_tst_bne_move_rts_addi`: Short code fragment that tests d5, then branches if the last result was not zero, then copies 35 to d5, then returns, then adds 25 to d5, then returns.
- `calculate_and_copy_data`: Performs arithmetic calculations on input values, stores results in memory with clamping and masking operations, and copies data between memory locations based on a counter.
- `parse_ascii_string_to_number`: Parses a 5-character ASCII string to convert each character into a numeric value, multiplies by specific factors, and accumulates the results into a final sum.
- `frag_cmpi_bne_move_rts_subi`: Short code fragment that compares d3 with 35, then branches if the last result was not zero, then copies 0 to d3, then returns, then subtracts 25 from d3, then returns.
- `loop_and_call`: Loops 51 times, calling another routine each iteration, then returns.
- `convert_and_render_digits`: Converts a number into individual decimal digits, stores them in a buffer with specific byte values, and performs multiple blitter operations for text rendering.
- `render_text_with_blitter`: Processes a sequence of characters through a lookup table, waits for DMA completion, configures blitter registers for multiple operations, and advances memory pointers for rendering.
- `render_text_with_blitter_v2`: Processes a sequence of characters through a lookup table, waits for DMA completion, configures blitter registers for multiple operations with different parameters, and advances memory pointers for rendering.
- `check_and_render_sprites`: Reads a value from a global variable, compares it with another global variable, and if they are equal, calls a rendering routine using a table address.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `store_pointer_and_set_flag_word`: Stores 2 at offset 1266 of the structure in a6, saves a2 into offset 1142, clears offset 1146, then ORs d0 with bit 15 and writes it to offset 1146 twice.
- `frag_move_addi_rts`: Short code fragment that copies 54067 to d2, then adds 29014 to d2, then returns.
- `frag_moveq_bsr_movea_cmp_bne_adda_bra`: Short code fragment that loads 16 into d0, then calls frag_move_addi_rts, then copies a2 to a0, then calls another routine, then compares d2 with the memory at a0, then branches if the last result was not zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_cmpi_bne`: Short code fragment that compares the memory at a0 (advancing a0) with an address, then branches if the last result was not zero.
- `search_buffer_for_matching_pattern`: Builds a mask from constant a fixed address and searches a buffer pointed to by a0 for two consecutive words matching the masked pattern, combining them via shift-left-1 and OR. If no match is found after scanning 1024 words across 16 blocks from an offset of 11264 past a2, it calls another routine to clear state.
- `frag_bsr_move_clr`: Short code fragment that calls another routine, then copies a2 to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6 (2 times in a row), then copies 65535 to the memory at an offset from a6 (2 times in a row), then clears the memory at an offset from a6, then copies 6640 to the memory at an offset from a6, then copies 6656 to the memory at an offset from a6.
- `frag_btst_bne_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_bclr_bra`: Short code fragment that clears bit 2 of the memory at a5, then jumps to another point in the code.
- `set_bit_and_branch_to_handler`: Sets bit 2 of the byte at a5, then tail-branches to another routine.
- `frag_move_btst_beq_bsr_addi_bra`: Short code fragment that copies the memory at a3 to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls frag_btst_bne_rts_2, then adds 1 to d5, then calls another routine, then jumps to another point in the code.
- `frag_bset_subi_bra`: Short code fragment that sets bit 1 of the memory at a5, then subtracts 1 from d5, then jumps to another point in the code.
- `frag_bclr_nop_bset_bra`: Short code fragment that clears bit 0 of the memory at a5, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a5, then jumps to another point in the code.
- `frag_move_nop_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 3840 to d7, then pauses for one no-operation step, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of the memory at a3, then branches if the last result was not zero, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (moveq, moveq, lsl.w) and then falls through into the code that follows, with no return of its own.
- `initialize_dma_transfer`: Clears a memory region starting at a fixed offset from a6, calculates a difference between two word values, and sets bits in a hardware register based on the magnitude of that difference.
- `frag_move_lea_moveq_dbra_rts`: Short code fragment that copies 32767 to the memory at an offset from a6 (2 times in a row), then loads the address of a fixed memory address into a0, then copies a0 to the stack, then loads the address of a fixed memory address into a1, then loads 18 into d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_clr_subq_bne_movea_adda_j`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to d0, then clears the memory at a0 (advancing a0), then subtracts 1 from d0, then branches if the last result was not zero, then copies an address to a0, then adds an address to a0, then jumps to the address in a0.
- `manage_audio_dma`: Configures audio DMA channels by setting up registers and managing linked list traversal, updates counters for audio playback, and handles audio buffer switching.
- `process_dma_descriptor`: Processes a DMA descriptor structure by checking its state, updating DMA registers, and managing linked list traversal through memory offsets.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `update_dma_control`: Configures DMA control registers based on global variable conditions, manages linked list traversal for graphics operations, and updates counters for audio playback.
- `frag_move_cmp_beq_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `update_frame_buffer`: Updates frame buffer pointers and writes data to memory locations while maintaining synchronization with a global counter.
- `read_and_advance_pointer`: Reads data from a table using an index, updates the index and pointer, and copies values to global variables before returning.
- `update_color_registers`: Updates color register values based on comparison results with global variables and increments counters when thresholds are exceeded.
- `update_global_counters`: Updates several global variables based on conditional checks and increments, then reads a custom hardware register before returning.
- `update_sprite_positions`: Updates sprite position coordinates by adding velocity values to current positions and clears the velocity registers, then configures and executes bitmap blitting operations for sprite rendering based on updated coordinates.
- `configure_blitter_operations`: Configures blitter registers for graphics operations by calculating memory addresses, setting up transfer parameters, and enabling DMA channels.
- `setup_graphics_transfer`: Sets up graphics transfer parameters for the blitter by computing address offsets, configuring register values, and managing DMA operations.
- `manage_dma_control`: Manages DMA control registers by checking conditions on global variables, clearing flags, and setting up DMA transfer parameters.
- `handle_input_processing`: Processes input data from hardware registers, updates state variables based on comparison results, and configures output parameters accordingly.
- `execute_blitter_operations`: Calculates memory addresses based on counter values, validates bounds, executes blitter rendering operations, and manages memory pointer advancement.
- `execute_blitter_render`: Executes blitter rendering operations by calculating memory addresses, validating bounds, and configuring graphics transfer parameters for display.
- `update_counter`: Updates a counter value based on conditions and modifies related values in the structure pointed to by a0.
- `setup_blitter_registers`: Configures blitter control registers with specific values, calculates memory offsets based on global variables, and executes multiple blitter operations with pointer management.
- `setup_blitter`: Calculates memory addresses for blitter operations using coordinates and global variables, then configures blitter registers including source and destination pointers along with size parameters.
- `manage_state`: Manages a state machine that updates counters and modifies byte values in a table based on comparison results and boundary conditions, switching between different states.
- `initialize_game_data`: Initializes multiple global variables with specific values, sets up data structures for game objects, and performs calculations based on object properties before returning.
- `copy_and_compare`: Copies data from one memory location to another while comparing values, updating the destination with specific patterns and terminating when a particular value is encountered.
- `configure_blit_parameters_2`: Sets up bitmap blitting control registers for rendering a sprite using computed coordinates and dimensions, then stores the resulting address.
- `process_entity_collision`: Processes collision detection and response for an entity, updating its position, velocity, and state flags based on environmental data and movement constraints.
- `configure_blit_parameters`: Sets up bitmap blitting control registers for rendering a sprite using computed coordinates and dimensions, then stores the resulting address and parameters back to the input structure.
- `update_sprite_data`: Calculates and stores sprite rendering parameters including position, size, and memory addresses based on object coordinates and global state.
- `update_animation_state`: Updates animation state based on conditions and increments a counter, clearing the state when reaching a limit.
- `update_counter_2`: Increments a counter at offset 32 of a structure and compares it with a value at offset 30.
- `handle_collision_left`: Checks for collision on the left side and adjusts position accordingly, setting a flag to zero if no collision is detected.
- `update_position`: Updates a position value based on a conditional check against a lookup table entry, incrementing the value if the entry is zero, otherwise setting it to zero.
- `execute_dma_blit`: Waits for DMA to complete and then configures and starts a blitting operation using registers.
- `update_sprite_rendering`: Calculates and stores sprite rendering parameters including position, size, and memory addresses based on object coordinates and global state.
- `render_character_sprites`: Configures and executes multiple blitting operations for character rendering, handling different sprite data and updating pointers.
- `frag_lea_move_tst_beq_subi_bne_jsr_adda`: Short code fragment that loads the address of a fixed memory address into a0, then copies 9 to d0, then tests the memory at a0, then branches if the last result was zero, then subtracts 1 from the memory at a0, then branches if the last result was not zero, then calls another routine, then adds 20 to a0, then loops back while counting down d0, then returns.
- `update_sprite_position`: Reads sprite coordinates from a structure and writes them to hardware registers, updating the sprite's position on screen.
- `execute_single_blit`: Waits for DMA to complete and then configures and starts a single blitting operation using registers.
- `execute_multiple_blits`: Executes multiple blitting operations in sequence, updating source and destination pointers each time.
- `update_game_timer`: Updates a game timer value based on comparisons with other values and sets flags accordingly.
- `update_tile_behavior`: Reads tile data from memory, compares it with another value, and updates game variables based on the comparison results.
- `process_tile_collision_reverse`: Processes reverse tile collision detection, updates tile states, and modifies game variables based on collision results.
- `calculate_tile_value`: Computes a tile value based on coordinates and performs boundary checks, returning zero or one depending on conditions.
- `update_game_state`: Processes game state updates based on input conditions and modifies global variables accordingly.
- `update_and_check_value`: Updates a global variable by incrementing it with two, or initializes it to a fixed value and clears another global variable if the condition is not met.
- `setup_alternate_buffer`: Sets up an alternate buffer pointer to a different fixed address and resets an index counter for subsequent operations.
- `set_game_state`: Updates game state based on external conditions, setting specific values in a global variable depending on buffer states.
- `reset_and_update_state`: Clears a global variable, checks a condition from another routine, and updates multiple global variables based on comparison results and input conditions.
- `update_counter_and_value`: Updates a counter and modifies a value in a global variable by subtracting data from a table, then increments the counter.
- `process_tile_characteristics`: Processes tile characteristics using coordinate calculations and returns different values based on character type or validity.
- `initialize_counter`: Initializes a counter variable to zero when a global condition is not met, otherwise increments it by two.
- `decrement_and_update_pointer`: Manages a buffer pointer by decrementing it when necessary and updating game state while incrementing a global counter.
- `reset_buffer_and_decrement`: Resets a buffer pointer to a fixed address, resets an index counter, and decrements a global counter after processing.
- `manage_buffer_with_increment`: Manages a buffer pointer by decrementing it when necessary and updates game state while incrementing a global counter.
- `initialize_counter_2`: Initializes a counter variable to zero and sets up a conditional loop that increments the counter until a condition is met, then decrements it before returning.
- `update_game_state_3`: Updates multiple global variables based on conditional checks against tile data and game states, including handling collision detection and state transitions.
- `frag_move_cmp_bne_jsr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then calls another routine (2 times in a row), then returns.
- `initialize_object_data`: Initializes object data in a table by setting specific fields based on conditional checks against global variables, and performs calls to other routines depending on the values of those variables.
- `setup_object_data`: Sets up object data in a table by initializing several fields with specific values, performing conditional checks based on global variables, and updating memory locations with computed values.
- `setup_another_object`: Initializes another set of object data in a table with different default values, performs similar conditional logic to routine R2, and updates memory locations with modified computed values.
- `update_global_vars`: Updates two global variables based on comparisons of a third global variable with constant thresholds, and performs arithmetic operations on the third variable before calling another routine.
- `validate_coordinates`: Validates coordinate values against multiple thresholds, performs arithmetic operations on input values based on comparison results, and sets flags or values in global variables depending on the validation outcomes.
- `update_tile_pointer`: Calculates a tile pointer value by performing bit manipulation on a global variable, uses the result to index into a table, and stores computed addresses in multiple global variables.
- `update_sprite_frame`: Updates sprite frame data based on a global variable, writing specific values to memory locations and setting bits in attribute bytes.
- `update_sprite_data_2`: Writes sprite position and attribute data to two memory locations based on global variables, then sets specific bits in the attribute bytes and copies the sprite data to another location.
- `write_word_pairs`: Writes word values from a memory address to multiple offsets within a structure, using byte-swapped copies of the same value.
- `handle_state_machine`: Processes a global variable through a series of conditional comparisons and executes different routines based on its value, clearing a memory location when the variable equals zero.
- `frag_btst_seq_lea_jsr_rts`: Short code fragment that tests bit 6 of a fixed memory address, then sets a fixed memory address if the last result was zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_btst_seq_lea_jsr_rts_2`: Short code fragment that tests bit 7 of a fixed memory address, then sets a fixed memory address if the last result was zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_4`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `read_joystick_input_2`: Reads joystick input from hardware registers and sets boolean flags based on button states and movement values, storing results in global variables.
- `read_mouse_input`: Reads mouse input from hardware registers and sets boolean flags based on button states and movement values, storing results in global variables.
- `compare_coordinates`: Compares coordinate values between two memory locations and updates flags based on the comparison results, then stores updated coordinates back to memory.
- `set_sprite_positions`: Sets sprite position values in memory based on a conditional check against a global variable, with different sets of values written depending on whether the condition is met.
- `initialize_graphics_data`: Initializes graphics data by writing multiple 16-bit values to memory locations, including both direct values and swapped versions of those values.
- `set_palette_values`: Writes palette color values to memory locations in a specific pattern, storing both the original values and their swapped byte versions.
- `load_sound_data`: Loads sound effect data by writing multiple 16-bit values to memory locations, including both direct values and their swapped byte versions.
- `update_palette_data`: Updates palette color data by writing multiple 16-bit values to memory locations, including both direct values and their swapped byte versions.
- `update_state_variables`: Updates multiple global variables based on conditional checks of their current values, then performs arithmetic operations including division and addition on a global variable before storing the result as a byte in memory.
- `process_numeric_values`: Processes numeric values through division operations and calls another routine multiple times with different parameters to handle various data segments.
- `frag_lea_lsl_move_adda_rts`: Short code fragment that loads the address of a fixed memory address into a0, then shifts d0 left by 1, then copies an indexed entry from a2 to d0, then adds d0 to a0, then copies the memory at an offset from a0 to the memory at an offset from a1 (5 times in a row), then returns.
- `initialize_dma_and_coprocessor`: Sets up DMA and coprocessor registers with specific values, clears a memory region, and configures audio volume controls.
- `process_tile_data`: Processes tile data by extracting and combining bytes from source tables, then performs multiplication operations to calculate memory offsets.
- `frag_clr_move_dbra_cmp_bge_rts`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then compares d1 with a1, then branches if the comparison was greater or equal, then returns.
- `process_tile_data_v2`: Processes tile data similar to the previous routine but with different multiplication constants and memory addressing patterns.
- `frag_clr_move_dbra_cmp_bge_rts_2`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then compares d1 with a1, then branches if the comparison was greater or equal, then returns.
- `process_tile_data_v3`: Processes tile data with a larger loop counter and different multiplication factors compared to other tile processing routines.
- `frag_clr_move_dbra_cmp_bge_rts_3`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then compares d1 with a1, then branches if the comparison was greater or equal, then returns.
- `initialize_dma_control`: Configures multiple hardware control registers including DMA, coprocessor, and interrupt settings.
- `setup_interrupts_and_dma`: Copies interrupt vector table entries, configures DMA and interrupt registers, and initializes system libraries before returning.
- `open_graphics_library`: Opens a graphics library and performs a delay loop before closing it.
- `setup_graphics_display`: Configures graphics display parameters by calling blitting functions and clearing screen elements before returning.
- `call_blt_bit_map`: Wrapper that calls the graphics library function BltBitMap and returns its result to the caller.
- `frag_move_bra`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.
- `initialize_audio_channels`: Initializes audio channel data structures, clears volume registers, and sets up audio playback parameters for multiple channels.
- `setup_audio_parameters`: Loads predefined audio parameter values into memory locations and initializes audio volume registers to zero.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_tst_bne_addi_cmpi_clr_bra_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 10, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code, then calls another routine, then returns.
- `update_audio_channels`: Increments a global counter and conditionally updates audio channel parameters based on flags, then resets the counter when it reaches six.
- `update_audio_configuration`: Reads a control byte from the stack, selects an operation based on its value, updates audio parameters through a table lookup, modifies a value in memory with bounds checking, and updates the CIAA_PRA register for joystick input handling.
- `handle_dma_update`: Handles DMA update operations by checking specific conditions, updating audio channel parameters, and managing playback states.
- `update_dma_and_render_object`: Loads object data from memory tables, performs arithmetic operations to update rendering parameters, and writes updated values to DMA control registers while managing conditional rendering states through multiple branches.
- `frag_lea_move_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 55 to d0, then copies 7 to d1, then calls another routine, then returns.
- `setup_dma_transfer`: Configures DMA control registers to enable specific channels, copies data between memory locations using a loop, and then disables those channels.
- `frag_move_rts_6`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `frag_ori_move_jsr_rts`: Short code fragment that merges 208 into d7, then copies 1 to d0, then copies 1 to d1, then calls another routine, then copies 33248 to a fixed memory address, then returns.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_restore_context`: Saves and restores processor registers and hardware state by pushing and popping register values onto/from the stack, configuring interrupt settings, and managing audio hardware registers during execution.
- `format_number_string`: Converts a number into a string representation by dividing it by ten and storing individual digits as ASCII characters in a buffer.
- `frag_lea_moveq_jmp`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a0, then loads 0 into d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### aunt_arctic_adventure (raw code file, load address unknown)

- `frag_lea_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a7, then calls another routine (7 times in a row), then jumps to another point in the code.
- `read_joystick_input`: Reads the joystick input from a hardware register, compares it against specific values, and updates a global variable based on the comparison results.
- `copy_animation_data`: Copies animation data from a table into specific memory locations using an index calculated from another global variable.
- `handle_input_events`: Reads input from hardware registers, compares the values against stored inputs, and calls another routine based on the comparison results.
- `initialize_coprocessor`: Initializes several hardware registers including coprocessor and DMA control registers with specific values to configure system interrupts and DMA channels.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0, then clears the memory at an offset from a0 (7 times in a row), then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `clear_memory_block`: Clears a block of memory by setting each byte to zero, iterating through a specific number of bytes and locations.
- `copy_table_data`: Calculates an offset from a global table and copies several bytes from that table into a destination structure at specific intervals.
- `validate_and_copy_compressed_table`: First checks for a magic constant at a0 and if absent calls another routine in a loop 64 times.
- `set_state_with_delay_loop`: Stores 2 into a global word at offset 1266 of the structure in a6, saves the pointer from a2 into offset 1142, clears offset 1146, then ORs bit 15 into d0 and writes it to offset 1146 twice.
- `validate_header_and_extract_value`: Builds a 16-bit mask by adding 29014 to 54067 in d2.
- `search_buffer_for_matching_pattern_2`: Builds a mask from constant a fixed address and searches a buffer pointed to by a0 for two consecutive words matching the masked pattern, combining them via shift-left-1 and OR. If no match is found after scanning 1024 words across 16 blocks from an offset of 11264 past a2, it calls another routine to initialize state structure fields.
- `initialize_state_structure_fields`: Calls another routine via bsr, then stores a2 into two longword fields at offsets 1190 and 1194 from a6, clears words at offsets 1210 and 1212, sets words at offsets 1178 and 1180 to -1, clears the word at offset 1176, and stores constants 6640 and 6656 at offsets 1174 and 1198 from a6.
- `check_flag_bits_and_return`: Tests bit 14 of a byte at offset 1096 from a6 and branches back to itself if set, otherwise returns.
- `frag_bclr_bra_2`: Short code fragment that clears bit 2 of the memory at a5, then jumps to another point in the code.
- `set_bit_and_branch_to_handler_2`: Sets bit 2 of the byte at a5, then branches to another routine.
- `frag_move_btst_beq_bsr_addi_bra_2`: Short code fragment that copies the memory at a3 to d0, then tests bit 4 of d0, then branches if the last result was zero, then calls another routine, then adds 1 to d5, then calls another routine, then jumps to another point in the code.
- `frag_bset_subi_bra_2`: Short code fragment that sets bit 1 of the memory at a5, then subtracts 1 from d5, then jumps to another point in the code.
- `frag_bclr_nop_bset_bra_2`: Short code fragment that clears bit 0 of the memory at a5, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a5, then jumps to another point in the code.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies d7 to the stack, then copies 3840 to d7, then pauses for one no-operation step, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_btst_bne_rts_moveq_lsl`: Short code fragment that tests bit 5 of the memory at a3, then branches if the last result was not zero, then returns, then loads 3 into d0, then loads 14 into d1, then shifts d0 left by d1.
- `open_libraries_and_set_up_main_loop`: Stores an initial value at offset 1264 from a6, clears a large block of memory starting near address a fixed address down to zero in word-sized steps, then reads joystick or mouse data from JOY0DAT and JOY1DAT registers.
- `load_music_module_and_initialize`: Calls graphics.library BltBitMap via a library function pointer, then stores one of several module addresses into a global pointer depending on which path is taken.
- `update_audio_channels_and_dispatch`: Increments a global frame counter and when it reaches 6, resets DMA control, clears audio channel length registers for all four channels if their flags are set, advances a pattern offset by 16 wrapping at 1024 to advance a song position, and checks whether the pattern index matches a target to signal completion.
- `dispatch_command_from_structure`: Reads the low nibble of byte at offset 2 from a6 as a command code and branches to handle commands 0 through 15.
- `update_audio_channel_parameters`: Checks a6 against several known addresses and returns early with a pointer in a4 if matched, otherwise computes an audio sample offset from a global index and byte at a table offset, then calls another routine four times to configure each of the four audio channels at hardware addresses starting at a fixed address.
- `process_audio_channel_state`: Copies data from a source pointed to by a0 plus d1 into a structure, checks a nibble field shifted right by 4, and if nonzero indexes into tables using that value multiplied by 30 to load parameters.
- `frag_move_nop_dbra_rts_3`: Short code fragment that copies 2500 to d7, then pauses for one no-operation step, then loops back while counting down d7, then returns.
- `delay_using_countdown_loop`: Calls a fragment that loads 2500 into d7 and loops with DBRA as a delay, then calls another unnamed routine.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `encode_audio_samples_for_dma_transfer`: Begins with three NOPs followed by an RTS. The main path stores a value at a global address, writes two long constants to a buffer via a1, then splits each 32-bit word into even and odd bit fields using masks a fixed address and a fixed address, storing them separately.
- `write_audio_data_via_dma`: Calls a routine to count table entries and convert them, then tail-branches to that same routine.
- `count_table_entries_and_convert`: Scans a table pointed to by a1 counting entries until a negative byte is found; if a match with d0 is found first, it converts the count to decimal digits and stores them as ASCII characters in a buffer.
- `frag_lea_moveq_movem_bsr_rts`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a0, then loads 0 into d0, then copies several registers to or from memory, then calls another routine (5 times in a row), then returns.
- `count_and_hash_string`: Counts characters in a null-terminated string, calculates a hash value using multiplication, addition, and bit masking operations with a fixed divisor, then stores the result.
- `load_sprite_data_from_source`: Tests a flag byte at offset 94 from a6 and returns if negative, otherwise calls another routine with d0 set to 880.
- `validate_and_copy_track_data`: Looks up a track entry via a table indexed by a word at offset 92 of the structure in a6, retrieves a data block with a helper routine, and compares its header bytes against expected values from the structure.
- `frag_cmpi_bcs_bhi_subi_rts`: Short code fragment that compares d2 with 97, then branches if the carry flag is set, then compares d2 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d2, then returns.
- `initialize_cia_ports_and_poll_disk_ready`: Sets DMACON to enable DMA channels, configures CIA-B data direction register B to output mode (value 3), sets CIA-B port B to all-ones, clears bit 7 of CIA-A port A, then reads CIA-B port B and clears a variable number of bits in it based on the word at offset 2 from a6 plus 3.
- `frag_move_st_addq_bclr_ror_bset_rts`: Short code fragment that copies d0 to the stack, then sets the memory at a5 to all ones, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of the memory at a5, then rotates d7 right by 8, then sets bit d0 of the memory at a5, then copies the top of the stack to d0, then returns.
- `validate_and_load_track_data`: Validates that d0 is non-negative and does not exceed a boundary word at offset 90 from a6, divides d0 by 11, and compares the quotient with a word at offset 16; if they differ it stores the new value and calls several subroutines to search for valid data blocks.
- `frag_move_st_bsr_rts`: Short code fragment that copies d0 to the stack, then sets the memory at an offset from a6 to all ones, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `frag_tst_bpl_bset_btst_beq_bsr_bra_clr`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then sets bit 1 of the memory at a5, then tests bit 4 of the memory at an offset from a5, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears the memory at an offset from a6, then returns.
- `update_direction_flags_from_position`: Reads a word at offset 16 from a6, shifts it right by 1, and sets or clears bit 2 of the byte at a5 based on whether the original value was odd.
- `frag_move_bclr_ror_bset_dbra_st_rts`: Short code fragment that copies d7 to the stack, then clears bit 0 of the memory at a5, then rotates d7 right by 8, then sets bit 0 of the memory at a5, then copies the memory at an offset from a6 to d7, then loops back while counting down d7, then sets the memory at an offset from a6 to all ones, then copies the top of the stack to d7, then returns.
- `frag_tst_beq_move_dbra_sf_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies d7 to the stack, then copies the memory at an offset from a6 to d7, then loops back while counting down d7, then clears the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `search_and_load_track_data`: Loops up to 12 times calling two subroutines to configure and search for valid data; on success it stores a byte at offset 25 from a6, computes values by subtracting d1 from 12 and multiplying by 1088, storing results at offsets 34, 38, 32, and 36 from a6.
- `configure_display_control_registers`: If d0 is nonzero, writes several word constants to offsets 36, 158, and 126 from a4, copies a0 into offset 32 from a4, then computes half of d0 plus 32769 and stores the result at offset 36 from a4 twice before returning.
- `frag_move_btst_bne_subq_moveq_rts`: Short code fragment that copies 2 to the memory at an offset from a4, then copies an address to d0, then tests bit 1 of the memory at an offset from a4, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then loads 253 into d0, then returns, then loads 0 into d0, then returns.
- `frag_movea_moveq_clr_lea_dbra_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then loads 10 into d0, then clears the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `process_multiple_data_blocks_with_xor`: Loops d7 times, each iteration calling a checksum routine, incrementing a counter at offset 25 from a6 (wrapping at 10), and comparing the result.
- `verify_data_block_checksum`: XORs ten longwords read sequentially from a buffer pointed to by a1, masks the result with d5, calls another routine to compute an expected value, and compares them.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then masks d0 with d5, then copies the memory at a1 (advancing a1) to d2, then masks d2 with d5, then adds d0 to d0, then merges d2 into d0, then returns.
