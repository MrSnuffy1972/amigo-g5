# Game 4544 (nostalgium (19xx)(triad)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04544). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913696 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 400 of 400 named (0 author symbols), 400 of 400 described (128 by rule, 252 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 246 of 246 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7587 of 7587 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 232 |
| code | 13194 |
| data | 301199 |
| padding | 1055 |
| unused | 598016 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Nostalgium (19xx)(Triad).adf:nostalgium.exe | 1 | 216 | 5 |
| Nostalgium (19xx)(Triad).adf:bootblock | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3059 | 153 |
| Nostalgium (19xx)(Triad).adf:nostalgium.exe#unpacked | 3 | 4288 | 241 |

## Cases handled

- runtime segment an address (play-rs-m1500-unpk00): 59 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- nostalgium (19xx)(triad)/Nostalgium (19xx)(Triad).adf:nostalgium.exe: crunched executable decrunched by XFDMaster (Titanics Cruncher 1.1 (xfd), 280276 -> 476640 bytes), 164 of 172 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Nostalgium (19xx)(Triad).adf:nostalgium.exe

- `initialize_game_memory`: Allocates memory for game structures, initializes system resources including library handles, and sets up data processing operations on allocated memory regions before returning control to the caller.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `process_data_loop`: Processes data in a loop using shift operations and conditional branches, writing bytes to memory locations based on calculated offsets.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Nostalgium (19xx)(Triad).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_copper_lists`: Sets up multiple copper list structures by storing word values at specific offsets within memory blocks, initializes various global variables with hardcoded constants, and configures DMA control registers to enable specific channels.
- `frag_jsr_rts`: Short code fragment that calls another routine, then returns.
- `initialize_dma_channels`: Sets up multiple DMA channel registers with specific word values and performs a loop to write data to four different memory locations through pointer arithmetic.
- `setup_interrupts_and_dma`: Configures interrupt and DMA control registers by reading from hardware addresses, setting specific bits, and copying data between memory locations using loop operations.
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `configure_dma_and_interrupts`: Writes specific values to DMA and interrupt control registers, copies data from global memory locations to hardware registers, and sets up copper list pointers.
- `calculate_and_store_values`: Performs arithmetic operations on a word value from memory, calculates an address, stores two long values at that address, updates a global variable, and modifies another global variable.
- `initialize_graphics_and_audio`: Clears multiple memory locations, sets up hardware registers with specific values, and waits for a vertical blank interrupt before proceeding.
- `initialize_and_wait_for_interrupts`: Waits for a specific condition by polling a hardware register, then enables interrupts and copies data from global memory locations to custom hardware registers.
- `clear_memory_blocks`: Initializes a block of memory by writing zero values to multiple locations in a loop until reaching a specified end address.
- `process_and_modify_words`: Processes a series of words from memory, applies bitwise operations and conditional logic to modify each word, then stores the results back to memory.
- `frag_clr_bsr_tst_bne_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `validate_and_copy_data`: Validates several data structures by checking for zero values, and if conditions are met, copies data between memory locations using a loop with specific offsets.
- `initialize_and_copy_data`: Checks for zero values in a data structure, writes specific constants to memory if conditions are met, copies data between memory locations using a loop, and updates global variables.
- `frag_lea_move_add_movea_jsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a1 to a1, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `configure_and_execute_blitter`: Sets up blitter parameters based on calculated values, writes configuration data to hardware registers, and executes multiple blitter operations in a loop while waiting for completion.
- `setup_blitter_parameters`: Configures blitter control registers with calculated values and writes specific long and word values to custom hardware registers for graphics operations.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `conditional_execution`: Tests a global word variable for zero and negative values, then calls different routines based on these conditions, updating variables and performing arithmetic operations.
- `calculate_and_store_coordinates`: Computes coordinate values based on input data, performs bit shifts and additions, and stores the results in a structure at memory location.
- `clamp_and_update_values`: Updates a global variable by adding another global variable to it, clamps the result to minimum and maximum thresholds, and sets additional global variables based on comparison results.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `clear_and_set_flags`: Clears multiple global byte variables and sets flags based on bits in a register, then performs arithmetic operations on word variables before returning.
- `clamp_and_read_word`: Clamps a word variable to a range and reads a 16-bit value from an address calculated using the clamped value as an offset.
- `frag_tst_beq_movem_lea_moveq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 7 into d2, then calls another routine, then restores saved registers from the stack, then returns, then calls another routine, then returns.
- `read_joystick_bits`: Reads CIAA_PRA port, tests a bit selected by another register, sets a flag if that bit is clear, then processes a 16-bit word from memory using bit manipulation and XOR operations.
- `clear_and_setup_memory`: Clears memory locations in a range by setting words to zero, then sets up parameters for multiple blitter operations by calculating dimensions and calling a configuration routine.
- `configure_blitter_operations`: Sets up blitter parameters for multiple operations by calculating dimensions, calling a wait routine, and writing configuration values to custom hardware registers.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `adjust_and_compare`: Tests a global variable for zero, compares it with 106, subtracts three if greater than 106, tests another global variable for zero, compares it with 214, adds three if less than 214, and then calls another routine.
- `update_counter_and_calculate_offset_2`: Decrements a counter variable, updates other counters based on conditions, multiplies a value by 72, calculates an address offset, and stores the results.
- `update_counter_and_calculate_offset`: Decrements a counter variable, updates other counters based on conditions, multiplies a value by 72, calculates an address offset, and stores the result in memory locations.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_moveq_move_addi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 192 to d0, then loops back while counting down d7, then returns.
- `setup_blitter_for_pattern_fill`: Configures blitter registers for pattern fill operations by setting up dimensions, calling a wait routine, and writing fixed values to multiple hardware registers.
- `execute_blitter_copy_loop`: Processes a loop of memory addresses using the blitter by waiting for previous operations to complete, calculating source and destination addresses, and configuring blitter parameters.
- `process_blitter_parameters_loop`: Processes a series of blitter parameter entries in a loop, skipping null entries, and calls another routine for each valid entry.
- `configure_blitter_parameters_single`: Configures blitter parameters for a single entry by checking if an address is non-zero, then calling another routine with calculated values.
- `configure_blitter_parameters`: Calculates blitter dimensions from input values, waits for previous operations to complete, and writes calculated parameters to custom hardware registers for blitter configuration.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d5 to the memory at an offset from a6, then copies d6 to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then copies a2 to the memory at an offset from a6, then copies a1 to the memory at an offset from a6 (2 times in a row), then copies d1 to the memory at an offset from a6, then returns.
- `initialize_memory_pointers`: Negates a word variable, tests its sign, and loads different sets of memory addresses into global variables depending on whether the negated value is negative.
- `setup_blitter_coords`: Loads coordinate values from a global variable into registers, calculates blitter parameters, and invokes a routine to configure blitter settings with those coordinates.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `calculate_blitter_coordinates`: Calculates blitter coordinate values based on input parameters and calls a routine to set up blitter parameters with those coordinates.
- `setup_blitter_with_registers_2`: Sets up blitter registers by processing a value, performing bit operations, and calling another routine with calculated parameters.
- `setup_blitter_with_registers`: Calculates blitter dimensions from input values, waits for previous operations to complete, and writes register values including blitter control registers and calculated parameters.
- `configure_blitter_params`: Sets up blitter parameters for a graphics operation by calculating modified coordinates and storing them in custom register offsets, then calls another routine to wait for the blitter to finish.
- `frag_move_bsr_rts`: Short code fragment that copies 32 to d0, then copies 16 to d1, then copies 6 to d3, then calls another routine, then returns.
- `initialize_blitter_operation`: Prepares blitter registers with specific values for a graphics operation, including setting up source and destination pointers and calling a routine to wait for the blitter.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine (2 times in a row), then returns.
- `process_graphics_data_loop`: Processes graphics data in a loop, calculating coordinates and values, storing results, and calling other routines to handle blitter operations.
- `process_graphics_data`: Processes a sequence of graphics data entries by loading addresses from a table, calculating offsets, and configuring blitter registers for each entry before looping back to process the next.
- `setup_blitter_coordinates`: Calculates and stores coordinate values for blitter operations using predefined constants, then calls a routine to wait for the blitter to complete its current task.
- `frag_lea_clr_move_bsr_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then copies a fixed memory address to d7, then calls another routine (2 times in a row), then adds 4 to a0, then loops back while counting down d7, then returns.
- `update_object_properties`: Updates object state variables by reading from global memory locations, performing arithmetic operations on values, and storing modified results back to the object structure.
- `modify_object_value`: Adjusts a value in an object structure based on comparison tests with predefined thresholds, either incrementing or decrementing the value or clearing it entirely.
- `frag_clr_lea_move_beq_bsr_addq_dbra_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a3, then copies a fixed memory address to d7, then copies the memory at a3 to d0, then branches if the last result was zero, then calls another routine, then adds 4 to a3, then loops back while counting down d7, then loads the address of a fixed memory address into a6, then returns.
- `update_tile_coordinates`: Copies a word value to a global memory location, adds another value from global memory to the input, then calls another routine and performs conditional updates based on the result.
- `update_tile_character`: Updates a tile character at a calculated screen position based on input coordinates and performs conditional character replacements.
- `calculate_blitter_pattern_coordinates`: Calculates blitter pattern coordinates by processing input values, performing arithmetic operations, and calling routines to set up blitter parameters.
- `wait_for_dma_completion`: Waits for DMA operations to complete by polling the blitter busy bit in the DMA control register, then stores updated pointer values and continues waiting for subsequent operations.
- `decrement_audio_timers`: Decrements audio channel timers and calls audio configuration routines when timers reach zero, also clearing certain audio flags.
- `configure_audio_channel_0`: Sets up audio channel 0 with specific frequency, volume, and length parameters, enables the audio DMA channel, and configures a global variable to track the channel state.
- `configure_audio_channel_1`: Configures audio channel 1 with predefined sound parameters including pitch, volume, and length, enables the audio DMA channel, and updates a global variable for channel tracking.
- `configure_audio_channel_2`: Initializes audio channel 2 with specific waveform settings, sets up volume and duration parameters, enables the audio DMA channel, and updates a global variable to indicate channel activity.
- `setup_audio_channels`: Configures audio channel 3 registers with specific values for sound playback, enables DMA for the audio channel, and sets a global variable to a fixed value.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 15 to a fixed memory address, then returns.
- `buffer_index_advance`: Updates an index into a data buffer, handles boundary conditions by resetting the index when it exceeds a limit, and returns bytes from the buffer based on current index position.
- `initialize_sound_and_graphics`: Initializes sound parameters by clearing various audio flags and counters, setting up frequency and volume values, and calling initialization routines.
- `frag_bsr_rts_3`: Short code fragment that calls another routine (2 times in a row), then returns.
- `setup_blitter_for_pattern_fill_2`: Sets up blitter registers for pattern fill operations by calculating dimensions, calling a wait routine, and writing fixed values to multiple register locations.
- `initialize_sound_parameters`: Sets up multiple sound parameter structures with predefined values, iterates through them to configure audio registers, and updates parameters in a loop with incrementing values.
- `process_collision_detection`: Processes collision detection logic for game objects by comparing coordinates, updating object states when collisions occur, and modifying score and game state variables.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `update_joystick_input`: Reads current joystick movement values from hardware registers, compares them with previous values to calculate deltas, and accumulates these deltas into global position variables.
- `configure_blitter_operations_2`: Sets up blitter registers for graphics operations by calculating dimensions, waiting for the blitter to become available, and configuring specific register values.
- `configure_blitter_operation`: Sets up blitter registers for a graphics operation by calculating dimensions, waiting for the blitter to become available, and configuring source and destination addresses with specific control values.
- `perform_bitwise_or_operations`: Performs bitwise OR operations on data from two memory locations, copies results to corresponding positions in a second memory block, and iterates through multiple rows of data.
- `initialize_audio_registers`: Clears specific memory regions and sets up audio channel configuration values including frequency, volume, and waveform parameters.
- `manage_game_counters`: Tests multiple global variables for zero and negative values, decrements counters, performs conditional branches, and updates audio system registers when specific conditions are met.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a3, then calls another routine, then copies 99 to d7, then calls another routine, then returns.
- `format_and_display_time`: Processes time-related data by performing bit manipulation on a global variable, converting the result into ASCII characters for display.
- `format_time_display`: Processes time-related data by extracting high and low nibbles from a global variable, converting them to ASCII characters, clears a memory location, and initializes multiple bytes with zero values.
- `decrement_and_update_score`: Decrements a byte value at a fixed memory address using BCD arithmetic when the value is non-zero.
- `format_and_store_score_data`: Updates score variables using BCD arithmetic, performs digit extraction and conversion on various data values, and stores formatted character representations into memory locations.
- `frag_bsr_lea_move_rts_2`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a3, then calls another routine, then copies 79 to d7, then calls another routine, then returns.
- `frag_bsr_move_dbra_lea_rts`: Short code fragment that calls another routine, then copies 2000 to d0, then loops back while counting down d0, then loops back while counting down d7, then calls another routine, then loads the address of a fixed memory address into a1, then copies 3276 to the memory at a1, then copies 2184 to the memory at an offset from a1, then copies 1638 to the memory at an offset from a1, then returns.
- `frag_bsr_move_dbra_rts`: Short code fragment that calls another routine, then copies 2000 to d0, then loops back while counting down d0, then loops back while counting down d7, then returns.
- `frag_lea_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 15 to d7, then copies 0 to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `initialize_memory_blocks`: Initializes memory blocks by writing zero values to multiple locations in a loop until reaching a specified end address, then configures various hardware registers with fixed values.
- `copy_character_data`: Copies character data from a source table to destination locations, processes multiple rows of character information, and updates pointers based on input character values.
- `frag_tst_beq_bsr_addi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then adds 1 to a fixed memory address, then calls another routine, then returns.
- `frag_tst_bge_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the comparison was greater or equal, then calls another routine, then returns.
- `update_counter_values`: Updates counter values based on conditional checks and arithmetic operations, modifying global variables and performing branch operations depending on comparison results.
- `calculate_pointer_offsets`: Calculates memory offsets based on index values, loads pointer addresses from tables, performs arithmetic operations to compute additional offsets, and stores resulting values into a destination array.
- `frag_lea_move_swap_adda_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 7 to d7, then copies the memory at a0 (advancing a0) to d0, then copies d0 to the memory at an offset from a1, then swaps the halves of d0, then copies d0 to the memory at an offset from a1, then adds 8 to a1, then loops back while counting down d7, then returns.
- `fill_pattern_data`: Writes 16-bit values to memory locations in a loop, performing bit manipulation and arithmetic operations on data from two tables before storing the results.
- `update_velocity_components`: Adjusts velocity values based on comparison with threshold constants, updating components of a structure through multiplication and addition operations.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 179 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_and_accumulate_vectors`: Copies 16-bit values from one memory location to another while accumulating adjacent values in a loop, then calls another routine before repeating the process.
- `frag_bsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `compare_coordinate_distances`: Compares coordinate values from memory locations, performs subtraction and bit manipulation operations, then calls other routines based on comparison outcomes.
- `transform_vertex_data`: Transforms vertex data by copying and modifying coordinate values, applying conditional negation and offset adjustments based on a global flag before storing results.
- `validate_coordinate_ranges`: Validates coordinate ranges by comparing values against thresholds, performs subtraction and bit manipulation operations, then calls other routines based on comparison outcomes.
- `process_vertex_attributes`: Processes vertex attributes by copying coordinate values and applying conditional modifications to velocity components and offset values based on a global flag.
- `frag_addi_cmpi_blt_clr_rts`: Short code fragment that adds 22 to a fixed memory address, then compares a fixed memory address with 242, then branches if the comparison was less, then clears a fixed memory address, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_clr_rts`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_bsr_clr_rts`: Short code fragment that copies an address to a fixed memory address, then calls another routine (3 times in a row), then copies an address to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `check_input_and_sync_display`: Checks if a global variable exceeds a threshold value and branches accordingly.
- `process_data_indices`: Processes data indices by comparing global variable values against multiple thresholds, branches to different code paths based on comparison results, and calls other routines for specific conditions.
- `copy_table_entries`: Copies data from one table to another based on an index calculated from a global variable and a register value, with each entry being 24 bytes in size.
- `process_char_data`: Reads character data from a global buffer, processes it based on specific conditions, and writes modified byte values to memory locations pointed by a1 and a4.
- `copy_memory_block`: Copies 16-byte chunks of data from one memory location to another in a loop until reaching a specified end address.
- `frag_movem_jsr_addi_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then restores saved registers from the stack, then copies 16 to a fixed memory address, then copies 33792 to a fixed memory address, then returns from the exception.
- `render_char_pattern`: Processes character patterns from a global buffer, calculates offsets, and performs bit operations on memory locations pointed by a1 and a4.
- `update_and_copy_data`: Updates a memory location with a value from another location if it's greater than or equal, then copies 39 bytes from one buffer to another using a loop.
- `format_hex_digits`: Converts byte values from global variables into ASCII hexadecimal digits and stores them in a memory buffer.
- `swap_and_sort_data`: Compares and swaps integer values between two memory locations, then performs a series of byte swaps and moves on related data structures.
- `sync_display_registers`: Synchronizes display register values with hardware registers by reading from one location and writing to another based on vertical blanking conditions.
- `render_string_pattern`: Processes character string data, calculates memory offsets, and performs bitwise OR operations on memory locations pointed by a1 and a4.
- `frag_lea_moveq_move_bpl_andi_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies a fixed memory address to d0, then branches if the last result was not negative, then copies 0 to d0, then masks d0 with 15, then calls another routine, then returns.
- `process_pixel_data`: Processes pixel data by extracting nibbles from byte values, performing bit manipulation operations, and calling another routine for each extracted value.
- `load_and_store_pixel_data`: Calculates an offset based on input value, loads pixel data from a table, and stores it to multiple memory locations with specific offsets.
- `frag_lea_movea_adda_clr_cmpa_blt_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a2, then adds 1560 to a2, then clears the memory at a1 (advancing a1) (2 times in a row), then compares a1 with a2, then branches if the comparison was less, then returns.
- `frag_movea_suba_adda_move_rts`: Short code fragment that copies a fixed memory address to a1, then subtracts 80 from a1, then adds 4 to a1, then copies an address to the memory at a1, then adds 26 to a1, then copies an address to the memory at a1, then returns.
- `adjust_and_copy_data`: Adjusts a counter value if it exceeds a threshold, calculates an offset into a data table, and copies a 32-bit value to a memory location.
- `initialize_raster_operations`: Calls several routines to set up raster operations, updates global variables, writes specific values to copper list address registers, and configures interrupt enable registers with bit 15 set.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies 49152 to a fixed memory address, then copies 16383 to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then copies 32784 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `update_display_counter`: Maintains a counter that increments through a loop of 170 iterations, updating memory values at fixed addresses.
- `load_and_store_coordinates`: Loads a 32-bit value from a table, extracts and stores its low and high words at specific memory locations, and performs arithmetic operations on the value.
- `update_position_data`: Updates position-related values in a data structure by calculating differences and applying offsets, then sets specific word values at fixed offsets before calling a function through a pointer.
- `interpolate_coordinate_values`: Performs interpolation calculations on word-sized values from memory locations, comparing and adjusting them based on bit comparisons, then calls another routine in a loop.
- `interpolate_values`: Performs interpolation calculations on word-sized values from two memory locations, comparing and adjusting them based on bit comparisons, storing the results back to the first location while updating a counter.
- `clear_memory_block`: Initializes a memory block by writing zero values to sequential 32-bit locations until reaching a specified end address, effectively clearing a range of memory.
- `manage_raster_operations`: Manages raster operations by setting up coprocessor registers, clearing memory blocks, waiting for specific raster lines, and performing conditional loops with counter updates.
- `frag_bsr_addi_cmpi_blt_rts`: Short code fragment that calls another routine, then adds 24 to a fixed memory address, then compares a fixed memory address with 304, then branches if the comparison was less, then returns.
- `frag_bsr_subi_rts`: Short code fragment that calls another routine, then subtracts 24 from a fixed memory address, then returns.
- `decrypt_and_process_data`: Clears a global word variable, copies sequential word values from one memory location to another, negates a value, and performs conditional processing based on negative comparisons with specific addresses.
- `decrypt_data_loop`: Processes sequential word values from one memory location with corresponding values at another location, advancing both pointers by a fixed increment.
- `xor_encrypt_data`: XORs sequential word values from one memory location with corresponding values at another location, advancing both pointers by a fixed offset after each operation, repeating for a set number of iterations.
- `xor_encrypt_data_3`: Processes sequential word values from one memory location with corresponding values at another location, advancing both pointers by a fixed offset.
- `xor_and_advance`: Performs bitwise XOR operation between a global word value and data at memory addresses, then advances the address pointer by a fixed offset for a specific number of iterations.
- `frag_dbra_bra_addq_movem_rts`: Short code fragment that loops back while counting down d5, then jumps to another point in the code, then adds 2 to a2, then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_movea_move_eor_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d1, then exclusive-ors d0 into d0, then jumps to another point in the code.
- `frag_move_addq_adda_dbra_rts`: Short code fragment that copies the memory at a0 to d0, then adds 2 to d0, then adds d0 to a0, then loops back while counting down d1, then copies a0 to d0, then returns.
- `frag_lea_moveq_move_addi_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 160 to d0, then loops back while counting down d7, then returns.
- `decrement_and_branch`: Decrements a word value at a fixed memory address and branches if the result is greater than zero, otherwise sets the value to 50 and continues.

### Nostalgium (19xx)(Triad).adf:nostalgium.exe#unpacked

- `initialize_display_and_dma`: Sets up display and DMA configuration by writing specific values to custom hardware registers, configures multiple data structures with memory addresses through loops, and enables DMA channels.
- `frag_jsr_rts_2`: Short code fragment that calls another routine, then returns.
- `fill_multiple_arrays`: Fills four arrays with sequential word values using a loop that processes 8 iterations, writing specific patterns to each array element.
- `setup_dma_and_interrupts`: Configures DMA and interrupt registers by setting specific bits, copies data from memory locations to global variables, and sets up interrupt vectors with function pointers.
- `frag_move_rte_4`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_5`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_rte_6`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `restore_dma_and_interrupts`: Restores DMA and interrupt register values from saved global variables, copies data between arrays, and sets up copper list addresses for hardware registers.
- `calculate_and_store_value`: Calculates a value using multiplication and addition, stores it in memory, updates a global variable, and modifies another global variable with an incremented value.
- `configure_display_and_dma`: Initializes display parameters, configures DMA settings based on raster position, and manages conditional execution paths based on global variable states.
- `restore_dma_and_interrupts_2`: Restores DMA and interrupt register values from saved global variables, copies data between arrays, and sets up copper list addresses for hardware.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `clear_memory_blocks_2`: Clears memory blocks by writing zero values to sequential memory locations until reaching a specified end address, using a loop that processes 16 iterations.
- `process_and_combine_bits`: Processes word values from an array by masking and comparing bits, adjusts values based on comparison results, and combines the adjusted bits into a single word value.
- `frag_clr_bsr_tst_bne_rts_2`: Short code fragment that clears a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `initialize_and_copy_data_2_2`: Initializes memory locations with specific values, copies data between arrays using a loop that processes 6 iterations, and updates global variables.
- `initialize_and_copy_data_2`: Initializes memory locations with specific values, copies data between arrays using a loop that processes 6 iterations, and updates global variables with incrementing values.
- `frag_lea_move_add_movea_jsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then copies an indexed entry from a1 to a1, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `setup_blitter_parameters_2_2`: Sets up blitter parameters by calculating values based on input registers, writes calculated values to custom hardware registers, and waits for blitter operations.
- `setup_blitter_parameters_2`: Sets up blitter parameters by calculating values based on input registers, writes calculated values to custom hardware registers, and waits for the blitter to complete its operation.
- `wait_for_blitter_3`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `process_input_conditions`: Tests a global word variable for zero and negative values, then calls different routines based on these conditions, updating variables and performing arithmetic operations.
- `calculate_and_store_coordinates_2`: Calculates coordinate values using bit shifting and addition, stores results in memory locations, and updates multiple global variables with calculated word values.
- `update_speed_limit`: Updates a speed value by adding another value, clamps it to a minimum of 400, and sets a flag when it exceeds 6681.
- `frag_bsr_rts_5`: Short code fragment that calls another routine, then returns.
- `process_input_bits`: Clears several byte values in global memory, then conditionally sets bits based on input flags and modifies word values accordingly.
- `load_table_value`: Clamps a word value between 0 and 166, then uses it as an offset to read a word from a table in memory.
- `read_joystick_bits_2_2`: Reads a hardware register, tests a bit selected by input, sets bit 4 of the result if that bit is clear, then reads a word and extracts specific bits.
- `read_joystick_bits_2`: Reads a hardware register, tests a bit selected by input, sets bit 4 of the result if that bit is clear, then reads a word and extracts and XOR-swaps bits from its bytes.
- `clear_memory_and_loop`: Clears memory starting at a global address through a pointer, then performs a nested loop of iterations to call another routine with preloaded addresses.
- `setup_blitter_operations`: Configures multiple blitter registers with specific values, performs three blitter operations using the same setup, and waits for each operation to complete.
- `wait_for_blitter_4`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `update_counter_and_offset_2_2`: Tests a global variable and compares a word value to 106, then decrements the word value if both conditions are met.
- `update_counter_and_offset_2`: Decrements a counter, updates another value based on its sign, multiplies the updated value by 72, and calculates an address offset using the result.
- `update_counter_and_offset`: Decrements a counter, updates another value based on its sign, multiplies the updated value by 72, and calculates an address offset using that result.
- `frag_bsr_rts_6`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_moveq_move_addi_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 192 to d0, then loops back while counting down d7, then returns.
- `configure_blitter_modifiers`: Sets up blitter modifier values for multiple channels with specific calculations based on input parameters and waits for the blitter to finish.
- `execute_blitter_loop`: Processes a list of addresses through a loop, performs blitter operations for each address, and waits for each operation to complete before continuing.
- `process_table_entries`: Iterates through a table of pointers, processes non-null entries by calling another routine, and repeats this process nine times.
- `check_and_call`: Loads a pointer from a global table, checks if it's not zero, and calls another routine with predefined parameters if the pointer is valid.
- `setup_blitter_parameters_3`: Configures blitter parameters including memory offsets and sizes based on input values, then sets up multiple blitter registers with calculated values.
- `write_blitter_registers`: Writes several register values to specific memory locations in the custom hardware area, performing a blitter wait operation before writing.
- `negate_and_store`: Negates a signed word value and stores different constant values to multiple memory locations based on whether the negated value is non-negative.
- `setup_blitter_parameters_4_2`: Loads addresses from global variables into address registers, reads a word value from memory, doubles it, adds it to an address register, and calls routines that configure blitter parameters for graphics operations.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `compute_blitter_address`: Calculates a memory address used for blitter operations by fetching values from global variables, performing arithmetic shifts and multiplications, and adding offsets.
- `setup_blitter_parameters_4`: Calculates and configures blitter parameters from input coordinates, sets up various blitter control registers including source and destination pointers, and waits for blitter completion.
- `setup_blitter_params`: Calculates blitter parameters from input coordinates and sets up various blitter control registers including source and destination pointers, modulo values, and size specifications.
- `configure_blitter_with_pointers`: Configures blitter registers with specific memory addresses for source and destination pointers, sets modulo values, and specifies blitter operation parameters.
- `frag_move_bsr_rts_2`: Short code fragment that copies 32 to d0, then copies 16 to d1, then copies 6 to d3, then calls another routine, then returns.
- `initialize_blitter_operation_2`: Sets up initial blitter configuration values including control register settings and pointer addresses before initiating a blitter operation.
- `frag_clr_bsr_rts_2`: Short code fragment that clears a fixed memory address, then calls another routine (2 times in a row), then returns.
- `process_vertex_data`: Processes vertex data by calculating memory addresses based on input coordinates, copying data to a global structure, and calling another routine to handle the processed data.
- `process_blitter_data_loop`: Processes data through a loop using blitter operations, updating memory pointers and performing blitter setup for each iteration until a counter reaches zero.
- `configure_blitter_modulo_values`: Sets up modulo values for blitter operations based on pre-calculated coordinates and configures control registers for specific blitter patterns.
- `frag_lea_clr_move_bsr_addq_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears a fixed memory address, then copies a fixed memory address to d7, then calls another routine (2 times in a row), then adds 4 to a0, then loops back while counting down d7, then returns.
- `update_collision_data`: Updates collision-related data structures by modifying values in a table, incrementing counters, and applying arithmetic operations to modify object properties.
- `adjust_object_values`: Adjusts the value at a memory location based on comparison results with fixed thresholds, either incrementing or decrementing the value or clearing it entirely.
- `update_tile_data_loop`: Clears a byte at a fixed memory location, loads data from a table into registers, processes entries in a loop while updating memory locations.
- `update_tile_value`: Reads a value from a global table, adds it to a register value, stores the result in another global variable, then conditionally updates the same global variable with an incremented value and calls another routine twice.
- `update_tile_character_2`: Updates a character in a tile map based on comparison with specific values, then calls another routine and modifies global variables.
- `calculate_blitter_address`: Calculates a blitter destination address by performing arithmetic operations on memory pointers, then calls two routines to set up blitter parameters and wait for DMA completion.
- `wait_for_dma_completion_2`: Waits for DMA operations to complete by polling the blitter busy bit in the DMA control register and updates memory pointers with offset values before returning.
- `decrement_audio_timers_2`: Decrements audio channel timers and calls routines to configure audio parameters when timers reach zero, also clears a global variable when the last timer expires.
- `setup_audio_parameters`: Configures audio registers with specific frequency, volume, and length values, enables DMA for audio channels, and sets a global variable to a fixed value.
- `setup_audio_channel_1`: Configures the first audio channel's registers with specific values and enables DMA for that channel.
- `setup_audio_channel_2`: Configures the second audio channel's registers with specific values and enables DMA for that channel.
- `setup_audio_channel_3`: Configures the third audio channel's registers with specific values and enables DMA for that channel.
- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 15 to a fixed memory address, then returns.
- `fetch_and_update_data`: Fetches data from a table using an index, updates the index and another counter, and returns the fetched byte value.
- `initialize_audio_system`: Clears audio-related memory locations, sets up various audio system registers with specific values, and initializes structure data for audio processing.
- `frag_bsr_rts_7`: Short code fragment that calls another routine (2 times in a row), then returns.
- `configure_blitter_channels`: Configures blitter modifier values for multiple channels by performing calculations based on input parameters, waits for the blitter to finish, and stores calculated results in a global structure.
- `initialize_structure_data`: Initializes a structure with predefined values in multiple fields, then increments a counter and repeats this process for a fixed number of times.
- `process_collision_detection_2`: Processes collision detection between objects by comparing coordinates, updating state variables when collisions occur, and modifying score and timer values.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `update_joystick_input_2`: Reads current joystick input values, calculates the difference from previous values, and accumulates these differences into movement counters.
- `setup_blitter_operations_2`: Sets up multiple blitter operations by configuring source and destination pointers, calling a routine to perform each operation, and then writing specific values to memory locations.
- `configure_blitter_operation_2`: Configures blitter registers with specific parameters including dimensions, memory addresses, and control settings before initiating a blitter operation.
- `perform_bitwise_or_operations_2`: Performs bitwise OR operations on data from multiple memory locations and stores the results in corresponding output locations across multiple iterations.
- `initialize_audio_registers_2`: Sets up audio channel registers with specific word values and configures DMA for the third audio channel.
- `decrement_and_check_counter`: Decrements a global variable and performs conditional operations based on its value, including setting flags and updating other global variables when the counter reaches specific thresholds.
- `frag_bsr_lea_move_rts_3`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a3, then calls another routine, then copies 99 to d7, then calls another routine, then returns.
- `format_level_number`: Converts a level number into ASCII digits and stores them in a buffer, using bit manipulation and character conversion.
- `format_level_number_2`: Converts a level number into ASCII digits and stores them in a buffer, using bit manipulation and character conversion.
- `decrement_bcd_counter`: Decrements a BCD value stored at a memory location and updates it with the adjusted result, looping until the value reaches zero.
- `format_and_store_score_data_2`: Increments a score value, performs BCD adjustments, formats numerical values into ASCII characters for display, and stores these characters in memory locations.
- `frag_bsr_lea_move_rts_4`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a3, then calls another routine, then copies 79 to d7, then calls another routine, then returns.
- `clear_and_wait`: Clears memory blocks, waits for a raster line, and sets up color values in multiple memory locations using a loop that iterates 2000 times.
- `frag_bsr_move_dbra_rts_2`: Short code fragment that calls another routine, then copies 2000 to d0, then loops back while counting down d0, then loops back while counting down d7, then returns.
- `frag_lea_move_addq_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 15 to d7, then copies 0 to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `initialize_display_registers`: Initializes display register values by copying data from memory locations, setting up color values, and performing character rendering operations with multiple memory address calculations.
- `process_character_data`: Reads characters from a buffer and processes them through a lookup table, storing results in multiple locations with bit shifts and offset calculations.
- `frag_tst_beq_bsr_addi_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then adds 1 to a fixed memory address, then calls another routine, then returns.
- `frag_tst_bge_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the comparison was greater or equal, then calls another routine, then returns.
- `update_vertex_counters`: Updates vertex counters based on conditional checks, calls routines to generate pattern values when certain conditions are met, and adjusts a global variable value based on comparison results.
- `initialize_vertex_pointers`: Calculates and sets up vertex pointers for geometric data based on index values and multipliers, storing intermediate results in a global array.
- `copy_word_pairs`: Copies word pairs from one memory location to another, performing swap operations and storing results with specific offsets in a destination buffer.
- `generate_pattern_values`: Generates a series of pattern values by combining and manipulating data from multiple sources using arithmetic operations and bit manipulation.
- `update_position_parameters`: Updates position-related parameters in a structure, performing arithmetic operations and conditional adjustments based on comparison results.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 179 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `copy_and_accumulate_data`: Copies data from one location to another while accumulating values, then performs additional calculations and stores the results with specific offsets.
- `frag_bsr_rts_8`: Short code fragment that calls another routine (2 times in a row), then returns.
- `calculate_difference`: Reads two 16-bit values from memory locations, clears a third location, tests a fourth value for positivity, and performs conditional operations based on comparisons between the first two values.
- `setup_transform_parameters`: Sets up transform parameters for geometric operations, applying conditional negation and offset adjustments based on a global flag before storing results.
- `compare_and_process`: Loads two 16-bit values from memory, compares them, exchanges and subtracts them when necessary, then branches based on the difference compared to a constant value.
- `configure_vertex_data`: Configures vertex data with specific parameter values, applying conditional adjustments and storing results in memory locations with calculated offsets.
- `frag_addi_cmpi_blt_clr_rts_2`: Short code fragment that adds 22 to a fixed memory address, then compares a fixed memory address with 242, then branches if the comparison was less, then clears a fixed memory address, then returns.
- `wait_for_raster_line_3`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `wait_for_raster_line_4`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `start_copper_list_2`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_bsr_clr_rts_2`: Short code fragment that copies 22832 to a fixed memory address, then calls another routine (3 times in a row), then copies 22888 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `check_input_and_sync`: Checks if a specific input condition is met by examining hardware registers, and synchronizes video operations based on that condition.
- `process_value_ranges`: Compares a value against multiple thresholds using conditional jumps, performs different operations based on which range it falls into, and clears two memory locations when the value matches specific conditions.
- `copy_sprite_data`: Copies sprite data from one memory location to multiple destinations, using a calculated offset based on input values.
- `update_text_rendering`: Processes character data from a buffer and updates rendering structures, handling special control codes and character positioning while writing pixel data to display buffers.
- `copy_display_data`: Copies large blocks of memory from one location to another in chunks of four 32-bit words, continuing until reaching a specified end address.
- `frag_movem_jsr_addi_move_rte_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then restores saved registers from the stack, then copies 16 to a fixed memory address, then copies 33792 to a fixed memory address, then returns from the exception.
- `render_character_glyphs`: Iterates through character data and renders glyph patterns by combining bit operations with memory addresses, updating display buffers in a grid pattern.
- `update_and_copy_data_2`: Compares a long value with another location's content, updates the target location if the comparison fails, then copies 39 bytes from one address to another using a loop.
- `format_hex_digits_2`: Converts numeric values from memory into ASCII hexadecimal digit representations and stores them in a buffer, processing multiple bytes sequentially.
- `sort_data_blocks`: Compares and swaps data blocks between two memory regions, performing multiple iterations to sort values while also copying byte data between corresponding locations.
- `sync_video_registers`: Synchronizes video register states by reading from a source location, waiting for vertical blanking periods, and writing to hardware registers at specific addresses.
- `render_string_glyphs`: Processes character strings and renders their corresponding glyph patterns into display buffers using bit manipulation operations and memory addressing.
- `frag_lea_moveq_move_bpl_andi_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies a fixed memory address to d0, then branches if the last result was not negative, then copies 0 to d0, then masks d0 with 15, then calls another routine, then returns.
- `process_byte_nibbles`: Reads byte values from memory, extracts low and high nibbles, performs bitwise operations on them, and calls another routine with the processed values in sequence.
- `update_character_display`: Updates character rendering by calculating memory offsets, reading pixel data from a lookup table, and writing it to display buffer locations with specific stride values.
- `frag_lea_movea_adda_clr_cmpa_blt_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a2, then adds 1560 to a2, then clears the memory at a1 (advancing a1) (2 times in a row), then compares a1 with a2, then branches if the comparison was less, then returns.
- `frag_movea_suba_adda_move_rts_2`: Short code fragment that copies a fixed memory address to a1, then subtracts 80 from a1, then adds 4 to a1, then copies an address to the memory at a1, then adds 26 to a1, then copies an address to the memory at a1, then returns.
- `write_pixel_data`: Writes pixel data to a display buffer at calculated offsets, clamping input values to a maximum limit before performing the memory write operation.
- `initialize_display_registers_2`: Initializes display register values by copying data from memory locations, setting up color values, and performing character rendering operations.
- `frag_bsr_move_clr_rts_2`: Short code fragment that calls another routine, then copies 49152 to a fixed memory address, then copies 16383 to a fixed memory address, then copies 10188 to a fixed memory address, then calls another routine, then copies 32784 to a fixed memory address, then clears a fixed memory address (2 times in a row), then calls another routine, then returns.
- `update_display_parameters`: Updates display-related parameters including counter values and memory addresses, with loops that increment counters and check conditions.
- `calculate_display_offsets`: Calculates and stores multiple offset values from a memory location, performing arithmetic operations on a base value and storing results in sequential memory locations.
- `update_position_data_2`: Updates position-related data in a structure by calculating differences and storing results at specific offsets, then sets several word values to predefined constants before calling another routine.
- `select_coordinate_pointer`: Compares a value against constants to select different memory addresses for pointer loading, then performs coordinate interpolation calculations using a loop.
- `interpolate_coordinates`: Decrements a counter and when it reaches zero or below, performs coordinate interpolation calculations on multiple data pairs by comparing and adjusting values based on bit masks, then stores the results back to memory.
- `initialize_memory_block`: Initializes a memory block by writing zero values to a series of memory locations in chunks, continuing until reaching a specific address boundary.
- `initialize_and_loop`: Sets up hardware registers with specific values, clears two memory locations, and executes nested loops that call other routines while incrementing counters until reaching threshold values.
- `frag_bsr_addi_cmpi_blt_rts_2`: Short code fragment that calls another routine, then adds 24 to a fixed memory address, then compares a fixed memory address with 304, then branches if the comparison was less, then returns.
- `frag_bsr_subi_rts_2`: Short code fragment that calls another routine, then subtracts 24 from a fixed memory address, then returns.
- `process_encrypted_data`: Processes encrypted data by performing bitwise XOR operations on values from two tables, using a counter and offset calculations to determine the operation sequence.
- `xor_decrypt_data`: Processes encrypted data by performing bitwise XOR operations on values from two tables, using a counter and offset calculations to determine which operations to execute.
- `xor_encrypt_data_2`: Performs XOR encryption operations on data from two sources, applying the operation repeatedly while incrementing pointers and decrementing a counter, with potential indirect jumps based on processed values.
- `perform_xor_operations`: Contains a loop that decrements a counter, performs bitwise operations on data, and jumps to different addresses based on the calculated offset from a lookup table.
- `xor_and_advance_2`: Performs bitwise XOR operation between a global word value and data at memory addresses, then advances the address pointer by a fixed offset for a specific number of iterations.
- `frag_dbra_bra_addq_movem_rts_2`: Short code fragment that loops back while counting down d5, then jumps to another point in the code, then adds 2 to a2, then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `frag_movea_move_eor_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d1, then exclusive-ors d0 into d0, then jumps to another point in the code.
- `frag_move_addq_adda_dbra_rts_2`: Short code fragment that copies the memory at a0 to d0, then adds 2 to d0, then adds d0 to a0, then loops back while counting down d1, then copies a0 to d0, then returns.
- `frag_lea_moveq_move_addi_dbra_rts_4`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then copies 255 to d7, then copies d0 to the memory at a1 (advancing a1), then adds 160 to d0, then loops back while counting down d7, then returns.
- `update_counter_and_bcd`: Decrements a global counter and resets it to 50 when it reaches zero.
- `initialize_and_process_data`: Initializes memory locations with specific values, calls other routines to process data, and uses a loop to repeat operations while incrementing pointers through multiple memory regions.
- `frag_movea_move_addq_adda_dbra_rts`: Short code fragment that copies a4 to a0, then copies a1 to a2, then copies 15 to d7, then copies the memory at a0 to d0, then copies d0 to the memory at a1, then adds 4 to a1, then adds 118 to a0, then loops back while counting down d7, then copies a2 to a1, then returns.
- `shift_and_copy_data`: Copies and shifts data from one memory location to another, processing 16 elements with right arithmetic shift operations.
- `initialize_and_loop_2`: Initializes multiple global variables to zero, waits for raster line synchronization, then enters a loop that modifies memory locations in a structured pattern while counting raster lines.
- `validate_and_copy_string`: Validates a string by checking for a specific character, then copies the entire string to another location if validation passes.
- `frag_lea_clr_cmpa_ble_rts`: Short code fragment that loads the address of a fixed memory address into a1, then clears the memory at a1 (advancing a1), then compares a1 with an address, then branches if the comparison was less or equal, then returns.
- `copy_and_process_data_blocks`: Copies data blocks in a nested loop structure, processes character data through lookup tables, and updates multiple memory locations with shifted values.
- `frag_lea_move_dbra_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies 23 to d7, then copies 46 to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `handle_keyboard_input`: Clears keyboard input tracking variables, reads from hardware registers to detect key presses, processes the input through conditional checks, and updates memory locations based on the input values.
- `process_character_data_2`: Processes character data by looking up values in tables, applies bit shifts to results, and stores processed values in two separate memory locations.
- `increment_and_store_character`: Increments a counter and stores a character from one memory location to another when the counter is below a threshold value.
- `initialize_and_setup_objects`: Initializes object data structures, sets up memory pointers, configures hardware registers, and prepares system state for operation.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_audio_channels`: Updates audio channel registers based on state machine processing and handles periodic audio parameter adjustments for multiple channels.
- `update_audio_channels_2`: Loads audio channel data from tables and writes it to hardware registers, updates counters and state variables based on global conditions.
- `update_sprite_data_2`: Loads sprite animation frame data based on a state index, updates position coordinates, and writes the data to DMA and structure fields.
- `update_position_and_state`: Updates position coordinates and processes state transitions based on input values, then writes updated data to DMA and structure fields.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_sprite_data`: Reads a value from a table using a counter and stores it in the structure, then updates DMA and other structure fields based on conditions.
- `wait_for_raster_line_5`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_audio_and_counters`: Calls another routine, sets a bit in a global word, and updates several structure offsets by copying values from tables.
- `process_state_machine_2`: Reads a byte from offset 2 of a structure, masks its upper nibble, and uses the result as an index to jump to different handling routines.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `load_and_divide`: Loads a byte from a fixed memory location into the data register, divides it by three using signed division, swaps the word result, and then compares the quotient with zero or two before branching to different locations.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `compare_and_store_value`: Compares values in a data structure with a reference value, stores the first matching value when comparison fails, and returns immediately.
- `frag_move_rts_6`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `update_and_limit`: Checks a global variable for zero, sets it to 255 if not zero, subtracts a masked value from a word at offset 16 of the structure in a6, limits the result to a range using bit operations and conditional jumps, then stores the final value.
- `add_and_limit`: Checks a global variable for zero, sets it to 255 if not zero, adds a masked value to a word at offset 16 of the structure in a6, limits the result to a range using bit operations and conditional jumps, then stores the final value.
- `update_animation_state`: Reads a byte from a structure at offset 18, multiplies it by 74, adds that to a table address, and iterates through word pairs in the table until finding a match with a value from the structure.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `adjust_position_and_update`: Loads a word from a structure at offset 24, checks if it's zero, and returns immediately if so.
- `calculate_index_and_store`: Subtracts a value from a word, performs a loop to find a value in a table based on a calculated index, and stores the result into a structure.
- `merge_and_calculate`: Merges nibbles from two bytes into a single byte by masking and ORing them, performs bit shifting and multiplication operations on the result, and updates position values based on the calculations.
- `calculate_and_update_position`: Calculates position values based on input parameters, applies bit operations and multiplication, then updates a structure with calculated results.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_and_bound`: Merges nibbles from two bytes into a single byte by masking and ORing them, performs bit shifting and multiplication operations on the result, calculates a bounded difference value, and updates position values based on the calculations.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `calculate_and_update_difference`: Calculates a difference value from memory locations, performs bit shifts and multiplication, then adds the result to another value before returning.
- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `update_velocity_and_position`: Reads a byte from a structure, shifts it right by 3 bits, and stores the result in another location.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `accumulate_and_clamp`: Reads a byte from a structure, shifts it right by 4 bits, and adds that result to a value at another offset.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `clamp_and_store_byte`: Reads a byte from offset 3 of a structure in a6, clamps its value to a maximum of sixty-four, and stores the result in both a byte at offset 19 and a word at offset 8 of a structure in a5.
- `compute_and_store_byte`: Reads a byte from a structure, shifts it right by 4 bits, multiplies the result by 10, and adds the remainder of the original byte divided by 16 to that product.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `process_state_entry`: Reads a byte from offset 2 of a structure, masks its lower nibble, compares it against several constants, and branches to different handling routines based on the result.
- `process_state_machine`: Reads a byte from offset 3 of a structure, extracts its upper nibble, and uses it as an index to jump to different handling routines.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `decrement_and_store`: Tests a global variable for zero, branches if not zero, loads a byte from offset 3 of structure in a6, masks it with 15, and decrements a counter at offset 34 of the structure in a6.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `update_dma_parameters`: It checks if a value in a structure is divisible by a byte from the same structure, then updates a destination pointer and two word values from the structure, calls another routine twice with different bit settings in a global variable, and finally updates the destination pointer again.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `setup_copper_list`: Configures the copper list address and performs several subroutine calls while updating a global word variable with specific values, then decrements a counter and loops back while the value remains positive.
- `start_copper_list_3`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `copy_and_transform_data`: Copies data from two source locations to two destination locations, transforming the data through a series of shifts and additions before storing it.
- `start_copper_list_4`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 4000 to d0, then loops back while counting down d0, then returns.
- `loop_and_decrement`: Calls several routines in sequence, loads addresses into registers, performs word operations, calls more routines, decrements a counter, and loops back to itself while the counter is positive.
- `decrement_and_loop`: Decrements a global word variable and loops back while the value remains positive, calling another routine during each iteration.
- `decrement_and_wait`: Decrements a global word variable and waits for the raster line until the value reaches zero, then returns.
- `compute_and_accumulate_differences`: Computes differences between corresponding bits of two words, adjusts those differences based on comparison results, and accumulates the adjusted values into a single word.
- `update_copper_list_values`: Updates several values in a data structure by subtracting one value from another, adding a third value, and storing the result back to memory.
