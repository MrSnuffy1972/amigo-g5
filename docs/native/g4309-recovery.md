# Game 4309 (mad bomber v2 (1991)(d. papworth)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04309). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907920 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 128 of 128 named (0 author symbols), 128 of 128 described (47 by rule, 77 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1422 of 1422 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2993 of 2993 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 33200 |
| code | 7312 |
| data | 88668 |
| padding | 1012 |
| unused | 777728 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Mad Bomber v2 (1991)(D. Papworth).adf:MadBomber | 1 | 216 | 5 |
| Mad Bomber v2 (1991)(D. Papworth).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1388 | 46 |
| Mad Bomber v2 (1991)(D. Papworth).adf:MadBomber#unpacked | 1 | 1379 | 76 |

## Cases handled

- runtime segment an address (play-rs-m1500-unpk00): 1235 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- mad bomber v2 (1991)(d. papworth)/Mad Bomber v2 (1991)(D. Papworth).adf:MadBomber: crunched executable decrunched by XFDMaster (Titanics Cruncher 1.1 (xfd), 78508 -> 105776 bytes), 39 of 43 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 2 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Mad Bomber v2 (1991)(D. Papworth).adf:MadBomber

- `initialize_game_memory`: Allocates memory for game structures, initializes system resources including library handles, and sets up data processing operations on allocated memory regions before returning control to the caller.
- `frag_movem_move_jsr_movea_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies a location in the code to d2, then copies 5120 to d3, then calls another routine, then restores saved registers from the stack, then copies a location in the code to a0, then returns.
- `initialize_bomb_data`: Loads a zero value into a register, shifts it left by one position, and branches based on the result.
- `frag_moveq_lsl_bne_bsr_roxl_dbra_rts`: Short code fragment that loads 0 into d2, then shifts d0 left by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_move_cmpa_bne_bsr_roxl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares a0 with a location in the code, then branches if the last result was not zero, then calls another routine, then copies 16 to the condition codes, then rotates d0 left through the extend flag by 1, then returns.

### Mad Bomber v2 (1991)(D. Papworth).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state_2`: Allocates memory for game structures, initializes screen buffers with specific byte patterns, sets up object attribute tables, and configures hardware registers for graphics and input handling.
- `initialize_game_state`: Sets multiple global variables to specific byte values and copies data from a memory location pointed to by another global variable, storing the results at various memory addresses.
- `frag_movea_bsr_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then calls another routine, then copies an address to a0, then copies an address to a1, then calls another routine, then copies an address to a0, then copies an address to a1, then calls another routine, then returns.
- `frag_moveq_movea_move_dbra_rts`: Short code fragment that loads 14 into d0, then copies an address to a0, then copies 0 to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `handle_bomb_activation`: Processes joystick input to activate a bomb, updates global state variables based on button presses and timer conditions, and manages bomb-related counters and flags.
- `check_input_state`: Reads joystick/mouse button status from a hardware register and updates global variables based on conditional checks, setting or clearing specific bits in those variables.
- `process_movement_data`: Processes movement-related data by copying and transforming word values from one memory location to another through multiple iterations.
- `frag_movea_move_bsr_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 15 to d0, then calls another routine, then returns.
- `render_character_glyphs`: Processes character data from a source buffer by converting digits to offsets, accessing glyph data tables, and copying specific bytes to a destination buffer with calculated addressing.
- `draw_sprite_pattern`: Calculates screen positions based on input parameters, accesses sprite pattern data from memory tables, and performs bitwise OR operations to draw patterns onto the screen buffer.
- `render_text_line`: Processes text rendering by calculating screen positions, accessing character glyph data, and performing conditional bit operations to draw characters with specific visual effects.
- `copy_screen_rows`: Copies byte sequences between memory locations in a loop structure, potentially handling screen buffer updates or pattern copying with conditional address adjustments based on input flags.
- `update_object_attributes`: Updates object data structures by writing various values including coordinates, flags, and parameters to memory locations, with conditional logic that modifies values based on input conditions.
- `copy_memory_blocks`: Copies word-sized data from two different source memory locations to a destination buffer in separate loops, performing multiple iterations to transfer complete data blocks.
- `update_game_counters`: Updates multiple game state counters and flags based on conditional checks, then performs initialization and rendering calls before returning.
- `update_counter_values_2`: Updates counter variables by extracting nibbles from input words, processing them through a subroutine, and storing the results back to memory locations.
- `update_counter_values`: Increments or decrements counter variables based on conditional checks and updates other related variables, potentially managing animation frames or timing states in the game loop.
- `handle_sound_and_display`: Manages sound playback on audio channel 1 and updates various display-related global variables based on conditional checks and counter values.
- `copy_screen_patterns`: Copies byte data between multiple memory locations in nested loops, performing screen buffer operations by transferring character patterns from source to destination with calculated address offsets.
- `copy_pattern_data`: Copies pattern data from multiple source locations to destination addresses, handling different offsets based on loop counters and performing byte-wise memory operations.
- `copy_and_or_data`: Copies a large block of data from one memory location to another, then performs bitwise OR operations between corresponding bytes in two memory regions.
- `process_bitwise_operations`: Processes data through multiple bitwise operations including OR, XOR, and AND, with different operations applied based on loop counter values.
- `swap_and_sort_data`: Swaps data between two memory regions, performs sorting operations on word values, and updates memory locations with computed results.
- `process_movement_flags`: Processes movement-related flags and values from input data, applying bitwise operations to set or clear specific bits in output data.
- `update_audio_channel`: Updates audio channel parameters using table lookups and hardware register values, then sets a global flag to indicate channel activity.
- `handle_timer_logic`: Manages timer-based logic by decrementing a counter, checking conditions, and calling another routine based on comparison results.
- `frag_andi_move_or_lsr_rts`: Short code fragment that masks a fixed memory address with 254, then copies d2 to d1, then masks d2 with 1, then merges d2 into a fixed memory address, then shifts d1 right by 1, then copies d1 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `process_joystick_input`: Processes joystick input data from hardware registers, performs calculations based on input values, and updates global variables with computed results.
- `handle_joystick_movement`: Handles joystick movement by reading button states, performing arithmetic operations on a global variable, and clamping values within specified ranges.
- `check_and_update_state`: Checks conditions between input values and global variables, performs multiplication operations, and updates a global variable based on comparison results.
- `update_and_reset_counter`: Updates a counter value by adding or subtracting another value, performs boundary checks, and resets counters with specific values under certain conditions.
- `decrement_and_play_sound`: Decrements a global counter and plays a sound effect when the counter reaches zero, using audio registers to configure the sound parameters.
- `play_sound_channel_2_3`: Configures and starts playback of a sound effect on audio channels 2 and 3 using predefined audio register values.
- `play_sound_channel_2_3_short`: Sets up audio registers for channels 2 and 3 to play a short sound effect with specific frequency and volume settings.
- `play_sound_channel_0_1`: Configures and starts playback of a sound effect on audio channels 0 and 1 using specific register values for length, period, and volume.
- `play_sound_channel_0_1_long`: Sets up audio registers for channels 0 and 1 to play a longer sound effect with particular timing and volume parameters.
- `clear_audio_flags_and_set_addresses`: Clears specific audio flag bytes and sets audio channel addresses when corresponding flags are non-zero, using a fixed address for the channel data.
- `setup_blitter_operations`: Configures blitter registers for graphics operations including setting up memory pointers, control words, and performing multiple blitter operations with different parameters.
- `frag_addi_btst_bne`: Short code fragment that adds 10240 to d2, then tests bit 14 of a fixed memory address, then branches if the last result was not zero.
- `frag_move_rts_2`: Short code fragment that copies d3 to a fixed memory address, then copies d2 to a fixed memory address (2 times in a row), then copies the memory at an offset from a4 to a fixed memory address, then returns.
- `frag_addi_btst_bne_2`: Short code fragment that adds 10240 to d4, then tests bit 14 of a fixed memory address, then branches if the last result was not zero.
- `frag_move_rts_3`: Short code fragment that copies d4 to a fixed memory address, then copies the memory at an offset from a4 to a fixed memory address, then returns.
- `frag_addi_btst_bne_3`: Short code fragment that adds 10240 to d2, then tests bit 14 of a fixed memory address, then branches if the last result was not zero.
- `frag_move_rts_4`: Short code fragment that copies d2 to a fixed memory address, then copies the memory at an offset from a4 to a fixed memory address, then returns.
- `frag_move_ori_btst`: Short code fragment that copies d1 to the memory at a6, then merges an address into the memory at a0, then merges 148 into a fixed memory address, then tests bit d0 of d0, then copies d0 to d1, then tests bit d0 of d2, then merges 8 into d0, then merges 10 into d0, then merges 128 into d0.

### Mad Bomber v2 (1991)(D. Papworth).adf:MadBomber#unpacked

- `initialize_game_memory_2`: Allocates and initializes memory blocks for game data, sets up graphics registers including DMA control and interrupt enable, and configures bitblt operations for screen rendering.
- `initialize_game_data`: Initializes various game state variables and copies data from a source address to multiple destination locations using direct memory access.
- `frag_movea_bsr_rts_2`: Short code fragment that copies 10888 to a0, then copies 8206 to a1, then calls another routine, then copies 10890 to a0, then copies 8338 to a1, then calls another routine, then copies 10892 to a0, then copies 8470 to a1, then calls another routine, then returns.
- `frag_moveq_movea_move_dbra_rts_2`: Short code fragment that loads 14 into d0, then copies 8206 to a0, then copies 0 to the memory at an offset from a0 (2 times in a row), then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `process_input_events`: Saves all registers and reads hardware input ports to detect joystick or mouse events.
- `update_bomb_state`: Updates bomb-related global variables based on input checks and state transitions, then performs conditional operations including incrementing a counter and calling routines to handle bomb placement or activation.
- `check_input_timeout`: Tests multiple game state conditions including input timeouts and button states.
- `frag_movea_adda_moveq_bsr_cmpi_bne_bra`: Short code fragment that copies a fixed memory address to a0, then adds 320 to a0, then copies 9428 to a1, then loads 0 into d0, then calls another routine, then compares a fixed memory address with 3, then branches if the last result was not zero, then copies 10924 to a0, then jumps to another point in the code.
- `frag_cmpi_bne_movea_bra`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was not zero, then copies 10940 to a0, then jumps to another point in the code.
- `frag_cmpi_bne_movea_bra_2`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then copies 10905 to a0, then jumps to another point in the code.
- `frag_movea_bsr_move_bra`: Short code fragment that copies 10898 to a0, then calls another routine, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `reset_game_flags`: Clears two game state flags and checks a counter value before calling another routine.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `update_bomber_state`: Updates bomber state variables based on conditional checks and increments a global counter, then calls several routines to handle game logic and audio effects.
- `update_sprite_positions`: Calculates screen positions based on input parameters, accesses sprite pattern data from memory tables, and performs bitwise OR operations to update display patterns.
- `frag_move_bra`: Short code fragment that copies 49 to a fixed memory address, then copies 48 to a fixed memory address, then jumps to another point in the code.
- `increment_and_check_input`: Increments a global counter, checks if it exceeds a threshold, resets it to zero if so, then calls another routine to check input conditions.
- `check_input_condition`: Tests joystick button states from a hardware register and updates a global variable based on the results, with conditional branches affecting the variable's value.
- `frag_tst_bpl_beq_andi_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then tests d7, then branches if the last result was zero, then masks a fixed memory address with 127, then copies 255 to a fixed memory address, then calls another routine, then returns.
- `process_position_data`: Processes position data by copying and transforming word values from one memory location to another through multiple iterations with specific offsets.
- `frag_movea_move_bsr_rts_2`: Short code fragment that copies 9250 to a0, then copies 8666 to a1, then copies 15 to d0, then calls another routine, then returns.
- `copy_character_data`: Copies character representation data from a lookup table to a destination buffer using indexed addressing and loop counters to process multiple characters.
- `copy_tile_pattern`: Copies tile pattern data from a source table to screen memory locations, applying bitwise OR operations with existing data at those locations.
- `write_character_data`: Writes character representation data to screen memory using a lookup table, with conditional logic that modifies the write pattern based on a control byte.
- `frag_moveq_move_dbra_tst_bne_suba_adda`: Short code fragment that loads 3 into d1, then copies 279 to d2, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d2, then tests d0, then branches if the last result was not zero, then subtracts 280 from a0, then adds 10240 to a0, then jumps to another point in the code.
- `frag_suba_adda_dbra_rts`: Short code fragment that subtracts 280 from a1, then adds 10240 to a1, then loops back while counting down d1, then returns.
- `update_object_attributes_2`: Updates object attribute fields in a data structure, including position and timing values, while managing loop counters and conditional state changes.
- `copy_memory_block`: Copies a block of memory from one location to another, handling two separate memory regions with different copy counts and offsets.
- `handle_sound_effects`: Manages sound playback on audio channel 1 and updates various display-related global variables based on conditional checks and counter value.
- `update_game_state`: Clears a bit in a global variable, tests another global variable, and branches to a different routine if the test fails.
- `frag_bsr_move_cmpi_bne_rts`: Short code fragment that calls another routine, then copies 75 to a fixed memory address, then calls another routine, then compares a fixed memory address with 4, then branches if the last result was not zero, then copies 150 to a fixed memory address, then returns.
- `encode_tile_data`: Encodes tile data by extracting nibbles from input values, processing them through a subroutine, and storing the results in encoded format.
- `frag_tst_beq_addq_cmp_bcs_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds 1 to d6, then compares d6 with 15, then branches if the carry flag is set, then copies 15 to d6, then adds 1 to d7, then returns.
- `frag_subq_cmp_bcs_move_addq_rts`: Short code fragment that subtracts 1 from d6, then compares d5 with d6, then branches if the carry flag is set, then copies d5 to d6, then adds 1 to d7, then returns.
- `check_bomb_input`: Reads joystick button status from a hardware register, performs conditional checks on global variables, and updates bomb-related state data accordingly.
- `process_audio_display`: Reads joystick/mouse button status from hardware registers, performs conditional checks, and updates global variables.
- `frag_cmpi_bne_move_subq_dbra_rts`: Short code fragment that compares the memory at a0 with 58, then branches if the last result was not zero, then copies 48 to the memory at a0, then subtracts 1 from a0, then loops back while counting down d0, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_screen_pattern`: Copies screen pattern data between different memory locations, handling multiple rows and columns with specific offset calculations.
- `fill_screen_region`: Fills a screen region with data from multiple source locations, applying conditional logic to select different source addresses based on loop counters.
- `transfer_and_combine_data`: Transfers data between memory locations and combines it using bitwise OR operations, repeating this process for multiple iterations.
- `process_screen_layer`: Processes screen layer data by applying different bitwise operations (OR, XOR, AND) to memory regions based on a counter value.
- `rearrange_data_structure`: Rearranges data within a structure by copying values between different memory locations, performing comparisons and updates during the process.
- `copy_position_data`: Reads a word from memory location pointed to by a0, extracts its least significant bit and stores it at offset 3 of memory pointed to by a1.
- `update_game_object`: Loads a value from a global table using index 7, multiplies it by 4, and uses the result as an offset to access another global table.
- `frag_movea_move_eori_ror_cmp_bne_bra`: Short code fragment that copies an address to a1, then copies the memory at an offset from a1 to d3, then exclusive-ors 255 into d3, then rotates d3 right by 1, then compares d3 with 69, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies 49 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_add_bcs_move_bsr_dbra_rts`: Short code fragment that compares the memory at an offset from a0 with 300, then branches if the last result was zero, then adds d2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 284, then branches if the carry flag is set, then copies 1 to a fixed memory address, then calls another routine, then loops back while counting down d0, then returns.
- `decrement_timer_and_check`: Loads a byte from a fixed memory location, checks if it's negative, and branches to another routine if so.
- `frag_move_addi_cmp_beq_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies a fixed memory address to d2, then adds 152 to d2, then copies d2 to a fixed memory address, then compares d0 with 112, then branches if the last result was zero, then calls another routine, then copies 94 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_andi_move_or_lsr_rts_2`: Short code fragment that masks a fixed memory address with 254, then copies d2 to d1, then masks d2 with 1, then merges d2 into a fixed memory address, then shifts d1 right by 1, then copies d1 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `handle_input_processing`: Reads joystick/mouse button status from hardware registers, performs conditional checks, and updates global variables.
- `frag_cmpi_bcs_cmp_bcc_sub_add_bra`: Short code fragment that compares a fixed memory address with 192, then branches if the carry flag is set, then compares d0 with 64, then branches if the carry flag is clear, then subtracts a fixed memory address from d2, then adds d0 to d2, then jumps to another point in the code.
- `compare_and_adjust_value`: Sets d2 to zero, compares a byte from a fixed memory location with d0, and branches to another routine if they are equal.
- `frag_sub_bra`: Short code fragment that subtracts d2 from d4, then jumps to another point in the code.
- `frag_move_sub_cmp_bcc_bra`: Short code fragment that copies d0 to d2, then subtracts a fixed memory address from d2, then copies 432 to d3, then subtracts d4 from d3, then compares d3 with d2, then branches if the carry flag is clear, then copies 432 to d4, then jumps to another point in the code.
- `frag_add_move_rts`: Short code fragment that adds d2 to d4, then copies d1 to a fixed memory address, then copies d4 to a fixed memory address, then returns.
- `process_joystick_input_2`: Loads a word from a fixed memory location into d0, tests bit 7 of another fixed memory location, and branches to another routine if the bit is set.
- `frag_btst_beq_add_cmpi_bcs_move_rts`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then adds d0 to a fixed memory address, then compares a fixed memory address with 432, then branches if the carry flag is set, then copies 432 to a fixed memory address, then returns.
- `validate_and_update_game_state`: Compares a word from a fixed memory location with another word from a third fixed memory location and branches if they are not equal.
- `manage_timer_logic`: Decrements a counter value, checks conditions, and calls another routine based on comparison results.
- `update_sound_timer`: Adds d1 to a word at a fixed memory location, compares the result with d0, and branches to another routine if the sum is less than d0.
- `frag_subq_move_andi_addq_cmpi_bne_rts`: Short code fragment that subtracts 1 from a fixed memory address, then copies 3 to a fixed memory address, then copies 2 to a fixed memory address, then masks a fixed memory address with 127, then adds 1 to a fixed memory address, then compares a fixed memory address with 8, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `initialize_audio_channel`: Decrements a byte from a fixed memory location, tests if it's negative, and branches to another routine if so.
- `setup_audio_channels_2`: Writes specific values to audio registers for channels 2 and 3 including long word addresses, word lengths, word periods, and word volumes.
- `setup_audio_channels_3`: Writes specific values to audio registers for channels 2 and 3 including long word addresses, word lengths, word periods, and word volumes.
- `setup_audio_channels_0_1`: Configures audio registers for channels 0 and 1 with specific values for length, period, and volume, then enables DMA channels 0 and 1.
- `setup_audio_channels_2_3`: Configures audio registers for channels 2 and 3 with different values for length, period, and volume, then enables DMA channels 2 and 3.
- `clear_audio_channel_flags`: Checks and clears flags for four audio channels, writing zero to their respective global variables if the flags are non-zero.
- `configure_bitblt_operations`: Sets up bitblt hardware registers with various values including foreground and background masks, modulos, and control words for graphics operations.
- `frag_addi_btst_bne_4`: Short code fragment that adds 10240 to d2, then tests bit 14 of a fixed memory address, then branches if the last result was not zero.
- `frag_move_rts_6`: Short code fragment that copies d3 to a fixed memory address, then copies d2 to a fixed memory address (2 times in a row), then copies the memory at an offset from a4 to a fixed memory address, then returns.
- `frag_addi_btst_bne_5`: Short code fragment that adds 10240 to d4, then tests bit 14 of a fixed memory address, then branches if the last result was not zero.
- `frag_move_rts_7`: Short code fragment that copies d4 to a fixed memory address, then copies the memory at an offset from a4 to a fixed memory address, then returns.
- `frag_addi_btst_bne_6`: Short code fragment that adds 10240 to d2, then tests bit 14 of a fixed memory address, then branches if the last result was not zero.
- `frag_move_rts_8`: Short code fragment that copies d2 to a fixed memory address, then copies the memory at an offset from a4 to a fixed memory address, then returns.
