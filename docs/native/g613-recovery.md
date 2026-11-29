# Game 613 (Castle Master): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00613). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922128 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 134 of 134 named (0 author symbols), 134 of 134 described (17 by rule, 110 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1859 of 1859 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 618110 bytes, 71 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5024 of 5030 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 165171 |
| code | 25434 |
| data | 558825 |
| padding | 2714 |
| unused | 169984 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Castle Master.adf:paraintro | 1 | 99 | 3 |
| Castle Master.adf:cm | 1 | 116 | 2 |
| Castle Master.adf:bootblock | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 342 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 485 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1659 | 34 |
| Castle Master.adf:paraintro#unpacked | 1 | 834 | 12 |
| Castle Master.adf:x (raw code file, load address unknown) | 1 | 2251 | 28 |
| Castle Master.adf:intro (raw code file, load address unknown) | 1 | 1657 | 31 |

## Cases handled

- runtime segment an address (play-rs-m1500): 170 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 415 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1081 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Castle Master/Castle Master.adf:paraintro: crunched executable unpacked with ancient scan (TetraPack 2.2 (xfd), 49804 -> 145248 bytes), 32 of 32 windows confirmed in reference RAM, loaded at an address: recovered as u7
- Castle Master/Castle Master.adf:x: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Castle Master/Castle Master.adf:intro: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target, 1 call target, 1 immediate+address
- Castle Master/Castle Master.adf:paraintro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 499018 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- Castle Master.adf:paraintro
- Castle Master.adf:paraintro#unpacked
- Castle Master.adf:intro (raw code file, load address unknown)

## Copy protection found

- `initialize_dma_channels_2` (x (raw code file, load address unknown)): Sets up DMA channel registers by writing specific values to multiple hardware control registers, then performs a loop of delay operations before returning. Kind: disk hardware check. Pass path: ADKCON register is set correctly and DMA channels are initialized properly.

## Functions


### Castle Master.adf:paraintro

- `perform_bit_stream_decompression`: Decompresses a bitstream by reading bits and using them to determine the length and value of subsequent data segments.
- `shift_and_store_word`: Performs a logical right shift on a value and stores the result into a memory location.
- `perform_recursive_bit_shift_loop`: Decrements a value in a register while right-shifting another register until it reaches zero, at which point it calls another routine and continues the loop based on the returned value.

### Castle Master.adf:cm

- `initialize_system_environment`: Initializes the system environment by opening files and allocating memory.
- `print_null_terminated_string`: Measures a null-terminated string and passes its length through a library entry at offset -60.

### Castle Master.adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_audio_parameters_2`: Retrieves sound properties from a table and updates audio hardware registers and target structures.
- `update_audio_parameter_structure`: Retrieves an index from a data structure to look up sound properties in a table and updates a target structure with new pitch, duration, and volume values.
- `mask_and_compare_word`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `update_cursor_position`: Updates a coordinate value based on input flags, handling movement, boundary clamping, and table-based lookups.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `perform_sequence_of_calls`: Executes a series of indirect calls and updates several global variables, including one via a pointer, before entering a loop that waits for a specific bit in a global variable to clear.
- `clear_memory_block`: Clears a large block of memory by setting every byte to zero starting from a specific address up to a defined limit.
- `initialize_and_copy_data_tables`: Clears a memory region and populates it by interleaving bytes from a source table.
- `clear_memory_and_call_function`: Clears a block of memory by writing zeros through a pointer and then calls a function pointer retrieved from a global variable.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `store_global_values`: Copies a global variable into two other memory locations, then updates three global variables with specific constants and a function pointer.
- `enable_hardware_interrupts`: Sets the most significant bit in two hardware registers to enable interrupts.
- `execute_conditional_calls`: Checks a bit in a global variable and calls another routine multiple times if the bit is set, then updates two global variables with specific constants.
- `update_blt_parameters`: Performs calculations based on a global value and updates several hardware registers associated with the Blitter.
- `update_sprite_animation_frames`: Iterates through a table of objects to update their animation state and frame indices.
- `toggle_global_state`: Toggles a global variable between two specific values and updates four other memory locations with different sets of constants based on that state.
- `process_audio_thresholds`: Walks a sound table in a loop, selecting entries against a running threshold, and writes the four audio channel volume registers from the selected values.
- `update_timer_counters`: Decrements a global variable and, if it reaches zero, resets it and updates three separate counter sets by incrementing them based on threshold comparisons.
- `increment_timer_counters`: Increments three separate counters if their corresponding global threshold variables exceed a specific value, while also incrementing those threshold variables by a fixed amount.
- `decrement_timer_counter_2`: Decrements a global variable and, upon reaching zero, updates several other variables and potentially modifies a function pointer.
- `decrement_timer_counter`: Decrements a global variable and resets it to a fixed value when it reaches zero.
- `populate_data_table`: Fills a table in memory with a series of structured short integer values using a loop.
- `execute_library_sequence`: Calls a function pointer stored in a global variable and performs a sequence of indirect function calls through the returned pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_and_store_register`: Performs a short branch, stores a word from a register into a memory location, and then performs a long branch.
- `clear_memory_block_2`: Clears a block of memory by writing zero to a series of words.
- `update_keyboard_state_table`: Calculates an index based on a global variable and checks it against specific bounds.
- `process_string_data`: Iterates through a source string and copies characters to a destination buffer while performing bitwise operations and checking for a specific character.
- `clear_memory_range`: Fills a range of 111 words starting at a specific memory address with zeros.
- `copy_byte_to_global`: Stores a byte from a memory location into a global variable.
- `update_audio_parameters`: Checks a signature in memory and, if matched, performs complex data manipulation involving multiple tables and hardware audio volume registers.
- `reset_globals_to_constant`: Writes zero to five global variables and writes a constant value to a fifth global variable.
- `update_audio_hardware_parameters`: Updates audio hardware registers and internal volume or pitch counters based on command identifiers and table lookups.
- `update_audio_parameter_state`: Modifies internal timing or volume counters based on command identifiers and updates a global state.
- `parse_input_command_stream`: Reads a byte stream to extract command identifiers and parameters, updating internal state and global variables based on the decoded values.
- `calculate_fixed_point_multiplication`: Performs a multiplication of a short integer by a global value and returns the result as a 32-bit value split across two registers.
- `load_music_data_and_update_audio`: Loads music data from a memory location into several global pointers, opens a library, and updates audio parameters.
- `fill_multiple_buffers`: Clears various offsets within a memory block by writing zero to them in a loop.
- `write_shifted_values_to_buffers`: Reads values from a table, shifts them based on a global value, and writes them to multiple destination buffers.
- `copy_shifted_longs_to_planes`: Reads four source longwords per step from a table, shifts them left by the low four bits of a position value, and writes each one to a different plane buffer.
- `copy_table_to_buffers`: Copies data from a source table into multiple destination buffers using nested loops.
- `fill_buffers_from_table`: Reads values from a table and writes them into multiple destination buffers in a repeating pattern.
- `blend_table_to_buffers`: Performs bitwise logical operations between a source table and a destination buffer before clearing the remaining buffer space.
- `clamp_and_update_global`: Checks a global variable against specific bounds and performs conditional updates or calls to other routines.
- `clamp_global_value`: Checks a global variable against specific bounds and performs conditional updates or calls to other routines.
- `draw_clipped_masked_block`: Draws a bit-shifted block from four source planes into four destination planes, limiting the column count by the distance to a 320-pixel edge and keeping destination pixels wherever all source planes are zero.
- `draw_wide_clipped_masked_block`: Draws a bit-shifted, masked four-plane block like the narrower variant, but limits the column count to eight and reads its source planes further apart.
- `draw_masked_planes`: Draws bit-shifted data into four destination planes using a mask, with the specific plane update logic determined by a global variable.
- `draw_shifted_row_with_spill`: Draws up to eight source rows into four planes, each shifted by a value derived from an x position with spilled bits carried into the following word.
- `clear_destination_area`: Iterates through a source table to perform bitwise masking and OR operations on a destination buffer to clear specific pixel patterns.
- `clear_destination_buffer`: Clears a destination buffer by applying bitwise operations from a source table to the memory pointed to by a global variable.
- `execute_repeated_routine`: Calls another routine four times in a loop.
- `blend_nibble_data_to_buffers`: Iterates through a source table of data to perform bitwise masking and logical OR operations on multiple destination buffers.
- `resolve_indirect_pointer`: Traverses multiple levels of indirection through a pointer structure to retrieve a short integer value.
- `interpolate_nibble_values`: Iterates through two tables of 16-bit words to incrementally adjust three nibbles per word toward target values.
- `execute_infinite_loop`: This routine is empty and consists only of an infinite loop.
- `clear_memory_block_3`: Iterates through a memory block pointed to by a global variable and writes zero to various offsets and indices in a loop.
- `copy_table_data`: Decrements a global variable, calls another routine, and then copies a sequence of words from a table to a destination pointed to by a global variable until a specific terminator value is encountered.

### Castle Master.adf:paraintro#unpacked

- `update_audio_channels`: Clears the four audio channel registers and sets the volume for all channels to a fixed value.
- `process_object_command_and_audio`: Reads a control structure from a pointer, uses a nibble from the structure to index into a table to update object properties, and modifies audio hardware registers and DMA control.
- `mask_and_compare_word_2`: The routine reads a word from a pointer, masks it to twelve bits, stores the masked value into an offset of the same structure and clears a byte at another offset.
- `update_object_state`: Processes a control structure in a6 by reading a command byte and performing various arithmetic or bitwise operations on values at offsets 2, 3, 16, and 18.
- `initialize_dma_channels`: Sets up multiple memory regions for DMA transfer by clearing long words at specific addresses and copying data between memory locations using loop counters.
- `restore_interrupts`: Restores interrupt state by saving current interrupt vector address, calling exec.Permit, and setting up various hardware registers including DMACON, INTENA, INTREQ, and INTENAR.
- `process_audio_data`: Processes audio data by manipulating volume settings, handling sound buffer pointers, and performing calculations based on input values to determine audio parameters for playback.
- `update_counter_values_2`: Decrements a byte counter and increments another when the first reaches zero, updating multiple memory locations with specific values based on counter conditions.
- `update_counter_values`: Updates multiple counter values in memory by adding specific increments and checking carry conditions, modifying data at various memory locations.
- `frag_subi_bne_addi_cmpi_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then compares a fixed memory address with 19, then branches if the last result was not zero, then copies 96 to a fixed memory address, then copies 0 to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `update_game_timers`: Updates game timer values by incrementing counter variables and checking carry conditions against threshold values, modifying global state variables based on comparison results.
- `close_audio_libraries`: Closes audio-related libraries and performs cleanup operations by calling exec.CloseLibrary for specific library handles and using exec.OldOpenLibrary to manage library references.

### Castle Master.adf:x (raw code file, load address unknown)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `calculate_and_accumulate`: Performs arithmetic calculations involving multiplication and addition operations on word-sized values, updating pointers and accumulating results based on conditional branches.
- `configure_audio_channels_2`: Processes audio channel parameters by calculating differences, handling negative values through conditional jumps, and setting up timer values for audio playback.
- `configure_audio_channels`: Configures audio channel settings by clearing volume registers, setting frequency parameters, initializing timer values, and configuring hardware registers including DMACON and INTENA for audio playback.
- `update_audio_buffer`: Updates audio buffer state by comparing input values against stored thresholds, clearing audio channel registers when conditions are met, and updating pointer addresses for subsequent processing.
- `frag_andi_add_adda_bra`: Short code fragment that masks d1 with 255, then adds d1 to d1, then adds d1 to a0, then jumps to another point in the code.
- `initialize_dma_channels_2`: Sets up DMA channel registers by writing specific values to multiple hardware control registers, then performs a loop of delay operations before returning.
- `copy_table_entries_2`: Copies data from one memory location to another using indexed addressing, updates table entries with calculated values, and manages memory pointers during the copy operation.
- `copy_table_entries`: Copies 31 word-sized entries from one table to another, then copies 68 longword-sized entries from a second table to a third location.
- `frag_addq_cmpi_bne_clr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `configure_audio_channels_3`: Configures audio channel registers by loading addresses from memory, testing input flags, and calling another routine to process audio data for each configured channel.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_input_events`: Reads keyboard input data from a register, processes different input types through conditional branches, and updates various game state variables based on input conditions.
- `update_audio_registers`: Updates audio register values by reading from memory tables, performing arithmetic operations on word-sized values, and writing results to multiple audio hardware registers with DMA control.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `handle_input_data`: Processes input data by combining byte values, performs arithmetic operations on word-sized values, and updates multiple memory locations with calculated results.
- `read_keyboard_input`: Reads keyboard serial data from the CIAA_SDR register and processes input events through multiple conditional checks and branch operations.
- `validate_collision_data_2`: Validates collision detection parameters by comparing coordinate values against threshold limits, performs arithmetic operations on word-sized values, and updates collision state variables.
- `validate_collision_data`: Validates collision detection data by comparing coordinate values against threshold parameters, performing arithmetic operations on word-sized values, and branching based on comparison results.
- `frag_move_add_adda_dbra_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0, then adds d0 to a0, then loops back while counting down d6, then returns.
- `calculate_distance_components`: Calculates distance components by subtracting values from registers, handling negative results through conditional jumps, and accumulating absolute differences into a total value.
- `calculate_distance_components_2`: Calculates distance components by subtracting register values, handles negative results through conditional jumps, and accumulates a total distance value for processing.
- `validate_collision_parameters_2`: Validates collision parameters by comparing coordinate values against thresholds, performs arithmetic operations on word-sized values, and updates collision detection state variables.
- `validate_collision_parameters`: Validates collision parameters by comparing coordinate values against thresholds, performing arithmetic operations on word-sized values, and updating memory locations with calculated results based on conditional branches.
- `frag_movea_move_beq_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to d6, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a0, then copies a fixed memory address to d6, then branches if the last result was zero, then calls another routine, then returns.
- `calculate_collision_distances`: Performs collision detection calculations by comparing coordinates against boundary values, computes distances using multiplication and division operations, and stores results in memory locations for further processing.
- `frag_move_moveq_sub_bmi_addq_bra_add`: Short code fragment that copies the memory at a0 (advancing a0) to d3, then loads 0 into d4, then subtracts d3 from d0, then branches if the last result was negative, then adds 1 to d4, then jumps to another point in the code, then adds d3 to d0.
- `frag_addi_cmp_blt_addq_move_rts`: Short code fragment that adds 48 to d4, then compares d4 with 58, then branches if the comparison was less, then adds 7 to d4, then copies d4 to the memory at a1 (advancing a1), then returns.

### Castle Master.adf:intro (raw code file, load address unknown)

- `initialize_system_resources`: Opens a library, checks a return value, and copies a block of data from a source to a destination based on a loop terminated by a specific word.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 111 into d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `initialize_audio_channels`: Configures audio channel volumes by clearing multiple volume registers and setting frequency parameters, then initializes timer values and hardware registers.
- `frag_addq_cmpi_bne_clr_bra_2`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `configure_audio_output`: Sets up audio output registers by loading addresses from memory, testing input flags, and calling another routine to process audio data for each configured channel with specific register updates.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_input_data`: Processes input data by reading a byte from memory, masking and testing its value, then branching to different sections based on comparison results.
- `update_audio_settings`: Updates audio settings by reading from memory tables, performing arithmetic operations on word-sized values, and writing results to multiple audio hardware registers with DMA control while managing loop counters.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `update_graphics_data`: Reads graphics configuration data from memory tables, performs arithmetic operations on word-sized values, and updates various display registers and memory locations with calculated results.
- `setup_system_resources`: Allocates memory for system resources, opens required libraries, and sets up data structures for system operations while managing library handles and memory addresses.
- `clear_long_slots_across_planes`: Zeroes pairs of longword slots spread across four plane-sized regions over a fixed run of passes.
- `blit_shifted_source_to_planes`: Copies rows of a source table into four plane buffers, shifting each word left by the low four bits of a position value.
- `copy_shifted_longs_to_planes_2`: Reads four source longwords per step from a table, shifts them left by the low four bits of a position value, and writes each one to a different plane buffer.
- `copy_four_plane_block`: Copies a twenty-word-wide block from a source whose four sub-blocks sit twenty words apart into four plane buffers spaced 8000 bytes apart.
- `fill_run_length_plane_rows`: Reads records of a row count and three words from a table, then writes the three words across twenty columns of planes 0 to 2 and zeroes plane 3 for count plus one rows.
- `merge_masked_planes_and_clear`: Merges a twenty-column block from four source planes into four destination planes, keeping destination pixels wherever all four source planes are zero.
- `clamp_and_update_global_2`: Validates a global variable against specific numerical limits and performs conditional updates or calls to other routines.
- `advance_phase_counter_once`: Resets a signed counter to zero when it is below minus twelve, otherwise calls an unnamed routine and, when the counter equals three, resets it and calls the routine again.
- `draw_clipped_masked_block_2`: Draws a bit-shifted block from four source planes into four destination planes, limiting the column count by the distance to a 320-pixel edge and keeping destination pixels wherever all source planes are zero.
- `blend_bitplane_data_2`: Performs bitwise logical operations to merge multiple source words into a destination buffer using variable bit-shifting.
- `draw_mode_selected_plane_row`: Draws one source word per row into destination planes after a sub-word shift, clamping the column count to two and adding an extra plane write when the mode value equals two.
- `draw_shifted_row_with_spill_2`: Draws up to eight source rows into four planes, each shifted by the low four bits of an x position with spilled bits carried into the following word.
- `merge_sparse_table_at_offset`: Walks a fixed source table four words at a time, skipping all-zero groups and merging the others into four destination planes at an offset while keeping background pixels where the source is zero.
- `merge_sparse_table_at_base`: Walks a second fixed source table four words at a time, skipping all-zero groups and merging the others into the base of the plane area.
- `repeat_call_four_times`: Loops four times, calling another routine on each iteration and decrementing a counter, then returns.
- `blend_pixel_data_tables`: Iterates through nested loops to perform bitwise masking and logical OR operations between source table values and multiple destination buffers.
- `wrap_position_and_read_words`: Adds an offset to a 16-bit position and wraps it when it passes 318, repeating for a second offset.
- `nudge_palette_components_toward_source`: Compares the 4-bit red, green and blue components of sixteen words with those of a second table, nudging a component one step toward it only when the two differ by fifteen.
- `spin_in_infinite_loop`: An empty infinite loop that performs no operations and contains no hardware access or function calls.
- `clear_memory_blocks`: Iterates through a loop to clear multiple specific memory locations and offsets by writing zero to them.
