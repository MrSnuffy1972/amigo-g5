# Game 2938 (BobsGarden v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02938). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (239647 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 184 of 184 named (0 author symbols), 184 of 184 described (74 by rule, 109 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5219 of 5219 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 63059 |
| code | 17614 |
| data | 158960 |
| padding | 14 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| BobsGarden | 2 | 216 | 6 |
| game.slave | 1 | 9 | 3 |
| unit:u0#packproof-None#unpacked | 2 | 4994 | 175 |

## Cases handled

- BobsGarden_v1.0/BobsGarden_v1.0.hdf: hard-disk image (AmigaDOS OFS, 192 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree BobsGarden_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- BobsGarden_v1.0/BobsGarden_v1.0_hdf/BobsGarden/BobsGarden: LeCrunch (xfd) stream found by ancient scan (37716 -> 77064 bytes) but only 0 of 32 sampled windows are in reference RAM: not used
- u0#packproof-None: code lead from fmtread (77064 bytes, hunk exe), 0 of 32 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target, 1 immediate
- BobsGarden_v1.0/BobsGarden_v1.0_hdf/BobsGarden/BobsGarden: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### BobsGarden

- `initialize_and_process`: Initializes system resources, allocates memory, processes data through multiple subroutines, and manages a main processing loop with various conditional branches.
- `frag_movea_subq_bcs_adda_bra_addq_rts`: Short code fragment that copies the memory at a5 to a1, then subtracts 4 from a1, then subtracts 1 from d1, then branches if the carry flag is set, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then jumps to another point in the code, then adds 4 to a1, then returns.
- `conditional_copy_loop`: Performs conditional copying operations between memory locations based on comparison results, with nested loops and memory address calculations.
- `frag_add_bne_move_addx_rts`: Short code fragment that adds d3 to d3, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d3, then adds d3 and the extend flag to d3, then returns.
- `loop_with_delay`: Executes a loop that decrements a counter and calls another routine until the counter reaches zero, while performing some graphics register operations.
- `copy_until_match`: Copies bytes from one buffer to another until a matching value is found, then continues copying a specified number of additional bytes.

### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_ori_pea_bra`: Short code fragment that merges 0 into d2, then merges 0 into d0, then pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.

### unit:u0#packproof-None#unpacked

- `process_message_queue`: Checks for messages in the task's message port, processes them if present, and replies to the message before returning.
- `initialize_graphics_memory`: Allocates memory for graphics resources and initializes display registers including DMA control and interrupt settings, then configures bitplane pointers and color registers before enabling interrupts.
- `initialize_garden_dma`: Clears multiple memory blocks using a loop with specific iteration counts and then sets up various game state variables including flags, counters, and register values.
- `setup_blitter_operations`: Configures blitter registers for DMA operations using precalculated addresses and performs multiple blitter operations with specific parameters.
- `copy_color_data`: Copies 8 longwords from a source location to multiple destinations including COLOR00 register and other memory locations.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address (4 times in a row), then copies d1 to a fixed memory address (4 times in a row), then returns.
- `initialize_buffer`: Initializes a buffer with specific byte values and processes character data from a lookup table.
- `increment_and_process`: Increments a counter in a global variable and processes conditional logic based on its value, updating other global variables and calling routines with specific parameters.
- `process_game_input`: Reads joystick input states from hardware registers, processes bit patterns to determine input conditions, and updates game state variables based on those inputs.
- `frag_move_andi_beq_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with 31, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_move_andi_beq_bra_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with 15, then branches if the last result was zero, then copies the memory at an offset from a5 to d0, then jumps to another point in the code, then returns.
- `update_counter_and_add`: Updates a counter value in memory by decrementing it or setting it to 15 when it becomes negative.
- `update_tile_flags`: Updates tile flags based on bitwise operations with a global variable, then calls multiple routines to handle rendering and counter updates before returning.
- `calculate_offset`: Calculates an offset value by combining several register values and performs bit manipulation operations on word-sized data.
- `update_position_and_check_collision`: Updates position coordinates based on input values and checks for collision boundaries, setting a flag in a table entry when conditions are met.
- `frag_moveq_bsr_cmpi_beq_addq`: Short code fragment that loads 0 into d0, then calls another routine, then compares the memory at an offset from a5 with 288, then branches if the last result was zero, then adds 1 to the memory at an offset from a5, then calls another routine.
- `update_tile_flag`: Updates a tile flag byte by clearing bit 2 and setting bit 5, then performs multiple blitter DMA operations using precalculated addresses before returning.
- `frag_cmp_bne_st_addq_moveq_bra`: Short code fragment that compares d2 with 12, then branches if the last result was not zero, then sets the memory at an offset from a5 to all ones, then adds 1 to a0, then adds 1 to d0, then loads 34 into d2, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_position_and_check_collision_2`: Updates position coordinates based on input values and checks collision state, modifying game object properties accordingly.
- `frag_moveq_bsr_tst_beq_subq`: Short code fragment that loads 3 into d0, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a5, then calls another routine.
- `update_tile_flag_2`: Updates tile flags based on bitwise operations with a global variable, then calls multiple routines to handle rendering and counter updates.
- `frag_cmp_bne_st_moveq_bra`: Short code fragment that compares d2 with 4, then branches if the last result was not zero, then sets the memory at an offset from a5 to all ones, then loads 33 into d2, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_moveq_beq_bra`: Short code fragment that calls another routine, then copies 4 to the memory at an offset from a5, then loads 224 into d1, then calls another routine, then branches if the last result was zero, then loads 18 into d0, then jumps to another point in the code.
- `frag_moveq_bsr_tst_beq_subq_2`: Short code fragment that loads 6 into d0, then calls another routine, then tests the memory at an offset from a5, then branches if the last result was zero, then subtracts 2 from the memory at an offset from a5, then calls another routine.
- `update_tile_flags_2`: Processes tile state changes based on bitwise operations with a global variable, then calls multiple routines to handle rendering and counter updates.
- `frag_cmp_bne_st_moveq_bra_2`: Short code fragment that compares d3 with 6, then branches if the last result was not zero, then sets the memory at an offset from a5 to all ones, then loads 40 into d2, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_move_moveq_beq_bra_2`: Short code fragment that calls another routine, then copies 5 to the memory at an offset from a5, then loads 32 into d1, then calls another routine, then branches if the last result was zero, then loads 21 into d0, then jumps to another point in the code.
- `frag_moveq_bsr_cmpi_beq_addq_2`: Short code fragment that loads 9 into d0, then calls another routine, then compares the memory at an offset from a5 with 256, then branches if the last result was zero, then adds 2 to the memory at an offset from a5, then calls another routine.
- `setup_blitter_dma_3`: Configures blitter registers for multiple DMA operations using precalculated memory addresses and waits for each operation to complete before continuing.
- `frag_cmp_bne_st_lea_add_moveq_bra`: Short code fragment that compares d3 with 24, then branches if the last result was not zero, then sets the memory at an offset from a5 to all ones, then loads the address of the memory at an offset from a0 into a0, then adds 16 to d1, then loads 36 into d2, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `check_bounds`: Compares multiple register values against memory locations with various subtractions and comparisons.
- `update_seed_and_position`: Updates internal seed and position data based on conditional checks and counter decrements, then performs arithmetic operations on coordinates before returning.
- `frag_cmpi_bne_rts_move_moveq_bsr_bra`: Short code fragment that compares the memory at an offset from a5 with 1, then branches if the last result was not zero, then returns, then copies 1 to the memory at an offset from a5, then loads 23 into d0, then calls another routine, then loads 24 into d0, then jumps to another point in the code.
- `initialize_buffer_2`: Initializes a buffer with specific byte values and processes character data from a lookup table.
- `frag_lea_move_beq_rts`: Short code fragment that loads the address of a location in the code into a5, then copies a location in the code to d0, then branches if the last result was zero, then loads the address of a location in the code into a5, then returns.
- `frag_movea_bra`: Short code fragment that copies a location in the code to a1, then jumps to another point in the code.
- `update_graphics_dma`: Configures and initiates multiple direct memory access operations for graphics rendering using hardware registers, then performs three sequential DMA transfers with varying parameters before returning.
- `setup_blitter_dma`: Configures blitter registers for multiple DMA operations using precalculated memory addresses and waits for each operation to complete before proceeding.
- `frag_tst_beq_movea_movem_addq_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a location in the code to a0, then copies several registers to or from memory, then adds 6 to a0, then copies a0 to a fixed memory address, then returns.
- `frag_tst_beq_movea_movem_addq_move_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a location in the code to a0, then copies several registers to or from memory, then adds 6 to a0, then copies a0 to a fixed memory address, then returns.
- `configure_dma_rendering`: Sets up direct memory access operations for graphics rendering using hardware registers, configuring source and destination pointers along with block size parameters.
- `setup_dma_rendering`: Configures direct memory access operations for graphics rendering by setting up source and destination pointers, initializing hardware registers, and managing interrupt states.
- `initialize_input_flags`: Sets a global flag to indicate input processing state and updates several memory locations with pointer values and word constants.
- `read_joystick_input`: Reads joystick data from hardware registers, processes bit patterns to determine input states, and returns a numeric code representing the current input condition.
- `handle_keyboard_interrupt`: Processes keyboard interrupt data by reading serial register values, manipulating bits through rotation and negation, storing results in memory, and updating hardware control registers.
- `process_input_handler`: Handles input processing by checking joystick/mouse status, updating counters in a data structure, and managing register state before returning from the interrupt handler.
- `frag_movem_jmp`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_bne_rts`: Short code fragment that copies 1 to a fixed memory address, then copies a location in the code to d0, then branches if the last result was not zero, then returns.
- `frag_move_bne_rts_2`: Short code fragment that copies d0 to a fixed memory address, then copies a location in the code to d0, then branches if the last result was not zero, then returns.
- `frag_bsr_moveq_lea_move_swap_addq_dbra`: Short code fragment that calls another routine, then loads 15 into d1, then loads the address of a fixed memory address into a0, then copies 152 to d0, then swaps the halves of d0, then copies d0 to the memory at a0, then adds 4 to a0, then loops back while counting down d1, then returns.
- `frag_move_lea_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then copies 152 to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then copies 152 to the memory at a0 (advancing a0), then copies an address to the memory at a0 (advancing a0), then copies the top of the stack to a0, then returns.
- `configure_display_registers`: Initializes various display hardware registers including DMA control, bitplane configuration, color registers, and coprocessor pointers with specific values.
- `frag_move_bsr_moveq_bra`: Short code fragment that copies a location in the code to a fixed memory address (2 times in a row), then copies a location in the code to d0, then calls another routine (3 times in a row), then loads 4 into d0, then calls another routine, then jumps to another point in the code.
- `setup_blitter_dma_2`: Configures blitter parameters for multiple DMA transfers using a loop that updates source and destination pointers while maintaining consistent transfer size and control settings.
- `frag_movea_adda_lsl_add_move_rts`: Short code fragment that copies a location in the code to a0, then adds d0 to a0, then shifts d1 left by 3, then adds d1 to a0, then adds d1 to d1 (2 times in a row), then adds d1 to a0, then copies a0 to a fixed memory address, then returns.
- `frag_movem_move_beq_bsr_bra_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `process_input_data`: Processes input data through a lookup table and performs conditional operations based on bit flags, then increments a global counter.
- `frag_move_subq_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (7 times in a row), then subtracts 8 from a1, then returns.
- `clear_memory_blocks`: Clears specific memory locations at fixed offsets from a pointer, setting each byte to zero through sequential addressing.
- `frag_movea_bsr_move_bra`: Short code fragment that copies a location in the code to a0, then calls another routine (3 times in a row), then copies 639 to d0, then jumps to another point in the code.
- `frag_move_clr_dbra_bra`: Short code fragment that copies 2559 to d0, then clears the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d0, then jumps to another point in the code.
- `process_character_data`: Processes character data by reading bit patterns, updating a global variable with calculated values, and writing bytes to memory addresses based on input parameters.
- `configure_blitter_dma`: Sets up multiple blitter DMA transfers by configuring source and destination pointers, setting up transfer parameters, and executing a loop that processes data through the blitter hardware.
- `format_number_string`: Formats numeric data into string representations by performing division operations, converting digits to ASCII characters, and storing results in memory locations.
- `frag_addq_move`: Short code fragment that adds 2 to a7, then adds 8 to the memory just below a0 (moving a0 down), then copies the memory just below a0 (moving a0 down) to d0 (3 times in a row), then copies d0 to d0.
- `execute_render_loop`: Executes a loop that calls another routine multiple times with incrementing parameters, processing data based on a counter value.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (btst.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `update_counters`: Updates multiple counters and handles overflow conditions for numeric values stored in memory locations, with branching logic based on comparison results.
- `update_game_state`: Checks a global word value and updates multiple game state variables based on its current value, setting specific flags and clearing counters when certain conditions are met.
- `frag_move_moveq_beq_bsr_lea_bra`: Short code fragment that copies 1 to a fixed memory address, then loads 1 into d0, then copies a location in the code to d1, then branches if the last result was zero, then loads 31 into d0, then loads 9 into d1, then calls another routine, then loads 8 into d2, then loads the address of the memory at an offset from a5 into a0, then jumps to another point in the code.
- `store_coordinates`: Calculates and stores coordinate pairs in memory locations using fixed offsets, then performs string processing operations on the stored data.
- `calculate_coordinates`: Performs arithmetic operations on input values to compute and store multiple coordinate pairs in memory locations, using fixed offsets and bit manipulation.
- `frag_ror_andi_ori_move_rts`: Short code fragment that rotates d0 right by 4, then masks d0 with 61440, then merges 512 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_movea_move_cmpa_bne_lea_rts`: Short code fragment that copies a location in the code to a6, then copies the memory at a6 (advancing a6) to d0, then compares a6 with 8690, then branches if the last result was not zero, then loads the address of a location in the code into a6, then copies a6 to a fixed memory address, then returns.
- `frag_move_lea_bsr_dbra_rts`: Short code fragment that copies 255 to d7, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then calls another routine, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_move_bsr_addq_lsr_rts`: Short code fragment that copies a location in the code to d2, then copies an address to d1, then calls another routine, then adds 1 to d0, then copies d0 to a fixed memory address, then shifts d0 right by 8, then returns.
- `multiply_signed_words`: Multiplies two signed 16-bit values with proper sign handling and returns a 32-bit result, including negation when needed based on input signs.
- `frag_movem_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 25 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_beq_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then branches if the last result was zero, then returns.
- `process_collision_data`: Processes collision-related data by reading from lookup tables, performing arithmetic operations, and updating game state variables based on calculated values.
- `process_object_collision_2`: Checks for collisions between game objects and updates their properties based on collision flags.
- `update_garden_state`: Updates a global variable counter and performs conditional operations on paired values in a table based on comparison results, with specific bounds checks and arithmetic operations.
- `frag_move_moveq_bsr_lea_clr_dbra_rts`: Short code fragment that copies 2 to the memory at an offset from a5, then loads 34 into d0, then calls another routine, then loads the address of a location in the code into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `process_object_collision`: Checks for collisions between game objects and updates their properties based on collision flags.
- `validate_position_match`: Compares input coordinates against stored position data in a table to determine if they match, returning a boolean result after iterating through multiple entries.
- `adjust_collision_bounds`: Validates collision boundaries and adjusts values in a table based on comparison results, incrementing or decrementing specific memory locations when conditions are met.
- `frag_subq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then loads 1 into d0, then returns.
- `frag_lea_dbra_moveq_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then loads 0 into d0, then returns.
- `set_collision_flag`: Checks collision boundaries against input coordinates and sets a flag value in a table entry when the conditions are satisfied, returning a boolean result.
- `update_collision_state`: Validates coordinate ranges against stored data and updates a flag value in a table entry when input coordinates fall within specified boundaries, returning a boolean result.
- `verify_collision_parameters`: Compares input values against stored collision parameters to determine if they meet specific criteria, returning a boolean result after checking multiple conditions.
- `process_movement_data`: Processes movement-related data stored in a structured table, updating counters and coordinates based on comparison results, then clears a flag and advances to the next record.
- `synchronize_collision_data`: Synchronizes two collision data entries by comparing their coordinates and updating both entries with specific flag values when matching conditions are found.
- `update_object_state`: Updates the state and position of objects based on tile collision checks and counter conditions, modifying object attributes and transitioning between different object states.
- `process_collision_data_3`: Processes collision-related data by iterating through a structure, checking a specific bit flag, and calling another routine when the flag is set.
- `update_sprite_data`: Updates sprite position and attributes based on input values, then clears a specific attribute field before returning.
- `frag_lea_moveq_clr_dbra`: Short code fragment that loads the address of a location in the code into a0, then loads 15 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0.
- `copy_and_shift_data`: Copies data from a source location to a destination address while decrementing both pointers, performing a loop of 16 iterations.
- `shift_and_process`: Processes data by shifting values right by four bits and storing results, then updates a table with values from a structure.
- `calculate_midpoint_values`: Processes two input byte values through bitwise operations to compute multiple intermediate results and stores them at specific offsets in memory.
- `frag_move_moveq_beq_bsr_bra_rts`: Short code fragment that copies d0 to a fixed memory address, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then copies d0 to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `copy_pattern_data`: Copies structured data from a source location to multiple destination locations while applying bit manipulation and incrementing an index counter.
- `frag_btst_bne_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_color_registers_16`: Initializes color register data for a 16-bit color system by copying values from input memory to three different memory regions.
- `initialize_color_registers_24`: Initializes color register data for a 24-bit color system by copying values from input memory to three different memory regions.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a location in the code into a2, then loads 3 into d0, then copies the memory at a0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `copy_color_data_24`: Copies color data from input memory to both a global variable and hardware color registers using a loop with fixed iterations.
- `clear_memory_blocks_2`: Clears multiple blocks of memory by writing zero values to specific addresses, with different block sizes and iteration counts.
- `copy_and_process_data`: Copies data between memory locations using a loop that processes 8 words, then clears a specific word location and performs several arithmetic operations on coordinate values before returning.
- `frag_bsr_lea_moveq_move_clr_dbra`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then loads 7 into d0, then copies the memory at an offset from a0 to the memory at an offset from a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then calls another routine (2 times in a row).
- `reset_memory_regions`: Resets several memory regions by clearing specific offsets in four different memory areas using a loop with fixed iterations.
- `update_garden_state_2`: Updates a global variable counter and performs conditional operations on paired values in a table based on comparison results, with specific modifications to memory locations referenced through a5.
- `update_graphics_dma_2`: Configures and initiates multiple direct memory access operations for graphics rendering using hardware registers, then performs three sequential DMA transfers with specific bit block transfer settings.
- `format_numeric_data`: Formats numeric values into character representations for display, including division operations and byte manipulation to create text output.
- `update_game_state_3`: Updates game state variables by shifting data between memory locations, setting specific memory values to zero, and performing arithmetic operations on counter values based on conditional checks.
- `initialize_game_state`: Initializes multiple global variables with specific values, configures graphics DMA settings, and sets up a loop for updating game state variables including position and timing data.
- `update_game_state_2`: Updates game state variables based on input conditions and performs character rendering operations, including handling cursor movement and text display logic.
- `xor_pattern_data`: Applies XOR operations with fixed values to bytes in memory at multiple locations, using loops to process sequential memory regions.
- `manage_game_counters`: Manages multiple game state counters through conditional increments and decrements based on input values, while performing XOR operations on bit flags and updating array indices.
- `initialize_pattern_data`: Clears a global word variable, calls another routine, stores a word value in a global location, clears another global word variable, calls the same routine with different parameters, sets a third global word variable to one, then returns.
- `frag_bsr_move_clr_moveq_bra`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then clears a fixed memory address, then loads 64 into d0, then calls another routine, then copies 38 to a fixed memory address, then loads 64 into d0, then jumps to another point in the code.
- `frag_move_mulu_add_rts`: Short code fragment that copies a location in the code to d0, then multiplies d0 by 30 (unsigned), then adds 88 to d0, then returns.
- `select_string_pointer`: Selects and returns a pointer to different string locations based on conditional checks of input values, returning early when conditions are met.
- `clear_color_registers`: Initializes color register data by clearing 16 longword locations starting at a fixed hardware address, then performs several color-related operations with loop iterations.
- `handle_joystick_input`: Reads joystick input from hardware registers, processes bit patterns to determine input states, and returns different values based on conditional checks while managing system interrupts and memory operations.
- `frag_moveq_bsr`: Short code fragment that loads 0 into d0, then calls another routine (2 times in a row), then loads 1 into d0.
- `clear_memory_blocks_3`: Clears memory blocks in two arrays by writing zero values to specific offsets and advances pointers by 40 bytes each iteration.
- `apply_bitmask_pattern`: Applies a bitwise AND operation with the value 21845 to memory locations in two arrays, advancing pointers by 20 bytes each iteration.
- `setup_garden_rendering`: Configures memory blocks with specific patterns and copies data between memory locations using loop structures, then processes text data through a series of conditional operations and register manipulations.
- `update_string_coordinates`: Processes string data by modifying character values, performs coordinate calculations, handles conditional logic for string comparisons, and manages memory operations for updating display data.
- `frag_move_bne_moveq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the last result was not zero, then loads 1 into d0, then returns, then loads 0 into d0, then returns.
- `update_global_variables`: Updates global variables based on input values and writes computed results to memory addresses derived from a lookup table.
- `initialize_dma_controller`: Initializes the DMA controller by setting specific hardware registers, waits for a status bit to become zero, then sets another register value.
- `configure_audio_dma`: Saves all registers on the stack, clears a global word variable, sets up multiple hardware register addresses and data pointers, calls another routine four times with different parameters, checks a condition based on a global variable, and if the condition is met, writes various audio and DMA register values from global data locations.
- `decrement_and_execute`: Decrements a counter in a global variable and executes a function based on the value of a byte from a buffer, updating the buffer pointer and clearing a flag bit.
- `setup_dma_transfer_parameters`: Sets up DMA transfer parameters by reading from a table, copying values to a structure, and configuring hardware registers for DMA channel control.
- `frag_move_or`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a4, then copies 2 to the memory at an offset from a4, then copies the memory at an offset from a4 to d0, then merges d0 into a fixed memory address.
- `frag_move_rts_2`: Short code fragment that copies the memory at a3 (advancing a3) to the memory at an offset from a4, then returns.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies the memory at a3 (advancing a3) to d0, then copies d0 to the memory at an offset from a4, then copies d0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at a3 (advancing a3) to d0, then copies d0 to the memory at an offset from a4, then copies a3 to the memory at an offset from a4, then returns.
- `frag_subq_beq_movea_rts`: Short code fragment that subtracts 1 from the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to a3, then returns.
- `frag_movea_rts`: Short code fragment that copies the memory at an offset from a4 to a3, then returns.
- `frag_clr_move_andi_rts`: Short code fragment that clears the memory at an offset from a5, then copies the memory at an offset from a4 to d0, then masks d0 with 15, then copies d0 to a fixed memory address, then copies 32768 to the memory at an offset from a4, then returns.
- `frag_moveq_move_bsr_movea_rts`: Short code fragment that loads 0 into d0, then copies the memory at a3 (advancing a3) to d0, then calls another routine, then copies the memory at an offset from a4 to a3, then returns.
- `frag_moveq_move_rts_3`: Short code fragment that loads 0 into d0, then copies the memory at a3 (advancing a3) to d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_subq_bgt_clr_rts`: Short code fragment that subtracts 1 from the memory at an offset from a4, then branches if the comparison was greater, then clears the memory at an offset from a4, then returns.
- `update_collision_state_2`: Loads a word from memory, performs arithmetic operations on it, loads another word, performs additional arithmetic, calls a bounds checking routine, and if the check passes and a condition is met, clears a global variable and sets another global variable to two.
- `initialize_grid`: Initializes a grid structure by clearing its contents and setting up initial state values, then processes neighboring cells based on bit flags from a lookup table.
- `frag_move_addq_andi_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 1 to d0, then copies d0 to the memory at an offset from a0, then masks d0 with 15, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then returns.
- `frag_move_subq_andi_cmp_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a0, then masks d0 with 15, then compares d0 with 15, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `frag_move_subq_andi_cmp_bne_subi_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 2 from d0, then copies d0 to the memory at an offset from a0, then masks d0 with 31, then compares d0 with 30, then branches if the last result was not zero, then subtracts 32 from the memory at an offset from a0, then returns.
- `frag_move_addq_andi_bne_addi_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 2 to d0, then copies d0 to the memory at an offset from a0, then masks d0 with 31, then branches if the last result was not zero, then adds 32 to the memory at an offset from a0, then returns.
- `decrement_timer`: Decrements a 16-bit timer value stored at offset 20 of the structure in a0, and clears a 16-bit value at offset 4 if the timer reaches zero.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then copies 182 to the memory at an offset from a0, then copies 65478 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a5, then returns.
- `update_movement_state_2`: Checks if a global variable equals 4, and if so, calculates a value from two words in a structure, masks it with 31, and if the result is non-zero, sets the global variable to 2.
- `update_movement_state`: Updates a movement state value based on comparisons with data from two tables, and calls another routine when certain conditions are met.
- `frag_move_subq_bpl_moveq_lsr_andi_rts`: Short code fragment that copies a location in the code to d1, then subtracts 1 from d1, then branches if the last result was not negative, then loads 15 into d1, then copies d1 to a fixed memory address, then shifts d1 right by 1, then masks d1 with 65534, then copies a location in the code to a fixed memory address, then returns.
- `check_collision_and_set_flags`: Checks for collisions between objects using boundary comparisons and sets flags in memory when collisions occur.
- `check_target_position`: Compares object coordinates with target coordinates and updates movement direction based on comparison results.
- `update_movement_direction`: Updates the movement direction of an object based on data from a table, modifying a value at offset 12 of the structure in a0.
- `process_object_states`: Iterates through object states starting at offset 628 of a global structure, updating counters and handling state transitions based on conditional checks.
- `process_collision_data_2`: Processes collision-related data by iterating through a structure, checking a specific bit flag, and calling another routine when the flag is set.
- `copy_and_process_position`: Copies position data from a source structure to a target structure, applies bit masking to the Y coordinate, calculates a memory address based on the coordinates, and clears a flag in the source structure.
- `validate_collision_response`: Validates collision responses by comparing boundary values and updates movement state based on validation results.
- `process_movement_state`: Reads a movement state value from memory, performs conditional jumps based on that value, and updates the state after validating position and collision data.
- `update_position_coordinates`: Updates position coordinates by performing arithmetic operations on input values, storing computed results in memory locations, and checking for specific conditions before returning a status value.
- `update_animation_state`: Updates animation state based on movement validation and collision responses, then returns the result.
- `validate_movement_state`: Validates movement state by reading data from tables, performing bitwise operations, comparing values, and updating state flags based on the comparison results.
- `extract_and_shift_low_bits`: Extracts a word value from memory, shifts it right by four bits, and returns the result.
- `evaluate_collision_response`: Evaluates collision responses by reading boundary values from tables, performing comparisons, updating movement state based on validation results, and calling other routines when certain conditions are met.
- `process_garden_data`: Processes garden-related data by iterating through memory blocks, updating counters and flags based on conditions, and configuring graphics rendering parameters before returning.
