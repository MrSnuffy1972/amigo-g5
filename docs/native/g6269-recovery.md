# Game 6269 (hotshot (1988)(addictive)[t +1 laser]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06269). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907216 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 17 raw-word lines |
| Functions named and described | pass, 162 of 162 named (0 author symbols), 162 of 162 described (71 by rule, 77 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1755 of 1755 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 552704 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3558 of 3558 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 198484 |
| code | 15708 |
| data | 629145 |
| padding | 3975 |
| unused | 59904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Hotshot (1988)(Addictive)[t +1 Laser].adf:DEMO | 2 | 569 | 34 |
| Hotshot (1988)(Addictive)[t +1 Laser].adf:hots | 2 | 83 | 3 |
| Hotshot (1988)(Addictive)[t +1 Laser].adf:  | 2 | 2112 | 56 |
| Hotshot (1988)(Addictive)[t +1 Laser].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 784 | 68 |
| Hotshot (1988)(Addictive)[t +1 Laser].adf:LEVEL (raw code file, load address unknown) | 1 | 0 | 0 |
| Hotshot (1988)(Addictive)[t +1 Laser].adf:main (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- 9 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- hotshot (1988)(addictive)[t +1 laser]/Hotshot (1988)(Addictive)[t +1 Laser].adf:hots: ByteKiller 1.3 (xfd) stream found by ancient scan (14268 -> 73728 bytes) but only 0 of 11 sampled windows are in reference RAM: not used
- hotshot (1988)(addictive)[t +1 laser]/Hotshot (1988)(Addictive)[t +1 Laser].adf:LEVEL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- hotshot (1988)(addictive)[t +1 laser]/Hotshot (1988)(Addictive)[t +1 Laser].adf:main: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate+address, 1 call target
- 2 never-loaded region(s), 552704 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Hotshot (1988)(Addictive)[t +1 Laser].adf:DEMO

- `initialize_graphics_data_4`: Writes word values to a memory area pointed to by a register, increments the pointer, and returns the updated pointer value.
- `initialize_graphics_data_3`: Writes word values to a memory area pointed to by a register, increments the pointer, and returns the updated pointer value.
- `frag_movem_move_btst_bne_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then tests bit 14 of d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns from the exception.
- `frag_and_move_btst_beq_jsr_bra`: Short code fragment that masks d1 with a fixed memory address, then copies 112 to a fixed memory address, then tests bit 5 of d1, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `initialize_audio_system`: Initializes audio hardware by configuring registers, copying data patterns, and setting up memory pointers while managing interrupt and DMA enable states.
- `initialize_audio_volumes`: Initializes audio volume registers to zero for four sound channels and clears multiple global variables while processing a data buffer with looped comparisons and calculations.
- `update_audio_and_counters_2`: Updates audio hardware registers and clears several flags while managing a counter that controls audio channel processing.
- `dispatch_command`: Extracts a nibble from memory, performs conditional branches based on the value, and calls different routines or stores data depending on which condition is met.
- `check_game_state`: Compares a global variable with constants 1 through 5 and branches to different locations based on the result, then returns.
- `frag_clr_move_lsr_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `frag_lsl_clr_move_lea_cmp_beq_addq_bra`: Short code fragment that shifts d0 left by 1, then clears d1, then copies the memory at an offset from a6 to d1, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d2, then compares d1 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_add_cmpi_bmi_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to the memory at a4, then compares the memory at a4 with 856, then branches if the last result was negative, then copies 856 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_bsr_clr_move_andi_sub_cmpi_bpl_rts`: Short code fragment that calls another routine, then clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then subtracts d0 from the memory at a4, then compares the memory at a4 with 113, then branches if the last result was not negative, then copies 113 to the memory at a4, then copies the memory at a4 to the memory at an offset from a5, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `set_flag_bit_from_command`: Sets bit value 2 of a global variable from bit zero of a command byte, leaving the other bits unchanged.
- `store_masked_byte`: Extracts the lower four bits from a byte at a memory location and stores the result in a global variable.
- `frag_cmpa_bne_lea_rts`: Short code fragment that compares a6 with 1978, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_2`: Short code fragment that compares a6 with 2002, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_3`: Short code fragment that compares a6 with 2026, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a location in the code into a4, then returns.
- `update_audio_and_counters`: Updates audio hardware registers and clears several flags.
- `update_audio_parameters`: Processes audio data by reading from memory, performing bit shifts and multiplications, then writes results to multiple memory locations including DMA control registers.
- `update_dma_and_registers`: Updates DMA control registers and various memory locations with values from indexed arrays, performs conditional operations based on register states, and calls another routine before returning a word value.
- `modify_memory_bytes`: Iterates through a memory region, modifying byte values based on comparison with a specific marker, and handles bit manipulation for a memory location.
- `frag_bset_adda_dbra_rts`: Short code fragment that sets bit 0 of the memory at a0, then adds 6 to a0, then loops back while counting down d4, then returns.
- `frag_move_bra_2`: Short code fragment that copies 64 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 64 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 64 to the memory at a0, then jumps to another point in the code.
- `frag_move_adda_bra`: Short code fragment that copies 64 to the memory at a0, then adds 2 to a0, then jumps to another point in the code.
- `initialize_graphics_data`: Populates a graphics data structure with calculated values from a lookup table, then sets up additional parameters in the structure and writes a final zero value.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.

### Hotshot (1988)(Addictive)[t +1 Laser].adf:hots

- `intro_bytekiller_depack`: Cracktro start: ByteKiller depacker that decodes the packed stream after it backwards into 50000 hex onwards, showing progress on COLOR00, checks the checksum and jumps to the unpacked cracktro at 50000 hex.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Hotshot (1988)(Addictive)[t +1 Laser].adf: 

- `initialize_game`: Initializes game resources by setting up library connections, configuring hardware registers for DMA and interrupts, and preparing memory structures with specific patterns.
- `write_word_pair`: Writes a 16-bit value from a register to a memory location, then writes the high word of another register's value to the next memory location, and increments the pointer by two words.
- `setup_audio_structures`: Initializes multiple audio parameter structures with specific values, copies data from input to output locations, and updates global control variables.
- `clear_and_init_globals`: Clears and initializes multiple global variables and memory areas, including audio-related structures and system registers.
- `initialize_audio_data`: Copies data from one memory area to another using a loop that processes 59 words, clears several global variables, sets up audio-related parameters including a pointer to another routine, and initializes memory with specific values.
- `initialize_graphics_data_5`: Clears a global variable, initializes memory with specific values, copies data from one location to another using a loop that processes 96 longwords, and sets up various graphics-related parameters including pointers and register values.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `handle_interrupt_request`: Saves registers to the stack, reads interrupt status from a hardware register, checks for specific interrupt bits, clears pending interrupts, and calls another routine when conditions are met before restoring registers and returning via rte.
- `update_game_loop`: Calls eighteen different routines in sequence, reads a word value from a hardware register at offset 34 of the custom chip, then returns.
- `setup_rendering_parameters`: Calls multiple routines to update game state and rendering data, then sets a specific color register value to configure display parameters.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `enable_dma_interrupts`: Sets DMA control registers to enable channels and interrupts, clears a global variable, and configures audio interrupt settings.
- `update_audio_parameters_2`: Checks a global variable against a constant value and returns immediately if they don't match, otherwise updates audio-related parameters including DMA control register values, performs arithmetic calculations on global variables, and calls another routine.
- `update_laser_state`: Updates the state of a laser object by modifying its position or resetting its counter based on conditional checks.
- `frag_move_addi_cmpi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with 100, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 3008 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `setup_rendering_parameters_2`: Tests a global word variable and returns immediately if it is zero.
- `frag_tst_bne_rts_move`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns, then copies 1 to a fixed memory address, then returns.
- `configure_audio_channels`: Selects audio parameters based on bit flags in a global variable, then writes these parameters to audio hardware registers to configure sound output.
- `manage_audio_state`: Updates audio-related global variables based on conditional checks and increments counters, while managing state transitions for audio playback.
- `update_sound_sequences`: Manages two separate counters that control different sound sequence operations, updating values and performing data transfers based on counter states.
- `process_audio_operations`: Sets up audio processing parameters including memory addresses and loop counters, then calls another routine multiple times to perform audio calculations.
- `frag_move_rts_4`: Short code fragment that copies d7 to the memory at an offset from a5, then copies d4 to the memory at an offset from a5, then copies 1025 to the memory at an offset from a5, then returns.
- `manage_shot_state`: Updates a shot counter and manages related game state flags based on input and timing conditions.
- `update_laser_collision`: Updates laser collision detection state based on hardware register values and modifies global variables accordingly.
- `update_game_state`: Updates game state variables and performs conditional operations based on comparison results, including incrementing counters and modifying data structures through pointer arithmetic.
- `process_game_objects`: Processes game objects by reading from a memory buffer, performing comparisons against stored values, and updating linked list structures when conditions are met.
- `update_object_positions`: Updates object positions in a memory buffer by decrementing byte values, checking for boundary conditions, and calling another routine to handle specific cases.
- `update_pointer_chain`: Updates a linked list pointer chain by copying data from one structure to another and advancing the pointer, continuing until a null terminator is encountered.
- `initialize_sequence`: Initializes a sequence of operations by checking a counter and either decrementing it or performing arithmetic calculations with pointer dereferencing.
- `update_multiple_entries`: Updates multiple entries in a data structure by iterating through them, decrementing counters, and performing arithmetic operations on values pointed to by specific offsets.
- `update_frame_and_graphics`: Increments a frame counter in a global variable, wraps it to 15, and resets it to zero when it reaches one.
- `update_animation_frame`: Increments a frame counter in a global variable, wraps it to 15, and resets it to zero when it reaches one.
- `store_position_data`: Stores longword values from two data registers into global memory locations, and sets a word value at another global location before returning.
- `initialize_graphics_data_2`: Sets up multiple graphics-related parameters in a data structure starting at a5, including timer values, memory addresses, and transfer configurations, then performs a loop of arithmetic operations on pointers before branching to another routine.
- `frag_move_rts_5`: Short code fragment that copies d7 to the memory at an offset from a5, then copies d4 to the memory at an offset from a5, then copies 1025 to the memory at an offset from a5, then returns.
- `adjust_values`: Adjusts numerical values by performing subtraction, division, and bit manipulation operations while updating global variables with computed results.
- `setup_render_parameters`: Sets up rendering parameters by clearing and initializing various memory locations with specific values, including bitwise operations on a global variable.
- `frag_move_rts_6`: Short code fragment that copies d7 to the memory at an offset from a5, then copies d4 to the memory at an offset from a5, then copies 3526 to the memory at an offset from a5, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bset.b) and then falls through into the code that follows, with no return of its own.
- `calculate_and_store_coordinates_2`: Calculates coordinate values using division and multiplication operations, stores results in memory locations, and updates multiple data structures.
- `calculate_and_store_coordinates`: Calculates coordinate values using division and multiplication operations, stores results in memory locations, and updates multiple data structures with computed values.
- `configure_dma_transfer`: Configures DMA transfer parameters by checking hardware status registers, copying data to memory locations, and setting up multiple transfer configurations.
- `modify_memory_pattern`: Modifies a memory pattern by iterating through bytes, performing conditional operations based on byte values, and updating bits in memory locations.
- `read_joystick_input`: Reads joystick input from hardware registers, performs bitwise operations on the input value, and calls other routines based on specific bit conditions to handle different input states.
- `frag_cmpi_bge_addi_rts`: Short code fragment that compares a fixed memory address with 230, then branches if the comparison was greater or equal, then adds 2 to a fixed memory address, then returns.
- `frag_cmpi_beq_subi_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then subtracts 2 from a fixed memory address, then returns.
- `check_and_set_flag`: Checks a global variable for a specific value and branches if not equal, otherwise sets the variable to 40 and updates another global variable with a fixed value before returning.
- `frag_move_rts_7`: Short code fragment that copies 1 to a fixed memory address, then returns (2 times in a row).
- `update_rendering_data`: Updates rendering data by setting memory values to specific addresses, calling another routine multiple times with different parameters, and managing conditional execution paths.
- `generate_data_table`: Generates a data table by performing arithmetic operations on input bytes, storing results in memory locations, and setting up final table entries with specific values.
- `initialize_audio_volumes_2`: Initializes audio volume registers to zero for four sound channels and clears multiple global variables while processing a data buffer with looped comparisons and calculations.
- `process_audio_dma`: Processes audio DMA operations by managing counters, calling input processing routines, and updating hardware registers based on conditional checks and loop iterations.
- `process_input_data`: Processes input data based on a byte value from memory, performs conditional updates to a value in a4, and modifies the CIAA_PRA register.
- `compare_a6_against_global_variable`: Compares the address in a6 against three different global variable addresses in succession and returns immediately upon finding a match.
- `update_dma_and_render_object`: Loads object data from memory tables, performs arithmetic operations to update rendering parameters, and writes updated values to DMA control registers while managing conditional rendering states through multiple branches.

### Hotshot (1988)(Addictive)[t +1 Laser].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_structure`: Initializes various structure fields with specific values and calls another routine in a loop with repeated conditions.
- `frag_move_rts_8`: Short code fragment that copies d7 to the memory at an offset from a5, then copies d4 to the memory at an offset from a5, then copies 1025 to the memory at an offset from a5, then returns.
- `update_frame_data`: Updates frame data by calculating values from memory, writing to a memory address, and performing conditional operations based on a counter.
- `frag_btst_beq_clr_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `update_screen_buffer`: Updates a screen buffer entry with calculated position data derived from global variables, then sets a specific bit in a status register.
- `update_collision_flags`: Reads a hardware register value and updates collision-related flags in a global variable based on bitwise operations and comparisons.
- `frag_movea_move_swap_clr_bra`: Short code fragment that copies the memory at a0 to a1, then copies 27194 to d0, then copies d0 to the memory at an offset from a2, then swaps the halves of d0, then copies d0 to the memory at an offset from a2, then clears the memory at a1, then copies 27194 to the memory at a0, then jumps to another point in the code.
- `frag_beq_subi_bra`: Short code fragment that branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `update_collision_data_2`: Updates collision-related data based on boundary checks and modifies global variables accordingly, then branches to another routine.
- `validate_and_update`: Checks if a value from a register falls within a range determined by memory contents, and updates global variables and memory locations accordingly when the condition is met.
- `validate_range_and_update`: Validates a range condition against memory values and performs conditional updates to global variables and memory locations.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_rts_3`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `update_game_state_2`: Updates game state by modifying flags, incrementing counters, and writing values to memory locations with specific offsets.
- `update_collision_data`: Updates collision-related data by incrementing a counter, comparing it with a stored value, and conditionally copying memory blocks based on the comparison result.
- `frag_cmpi_bne_movea_lea_bra`: Short code fragment that compares a fixed memory address with 27194, then branches if the last result was not zero, then copies a fixed memory address to a0, then loads the address of a fixed memory address into a2, then copies a fixed memory address to a3, then jumps to another point in the code.
- `process_collision_data`: Processes collision data by copying values between arrays, updating flags, and performing conditional operations on memory locations.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_6`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_7`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_lea_tst_bne_rts`: Short code fragment that merges 40 into d7, then loads the address of a fixed memory address into a0, then tests the memory at a0, then branches if the last result was not zero, then returns.
- `frag_clr_move_cmpi_bcs_rts`: Short code fragment that clears d2, then copies the memory at a0 to d2, then compares d2 with 170, then branches if the carry flag is set, then returns.
- `handle_game_objects`: Handles game objects by checking conditions, updating counters, and modifying memory values based on calculated positions.
- `update_display_buffer`: Updates display buffer by clearing memory locations, writing specific values, and performing conditional operations on memory data.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_adda_tst_bne_suba_movea_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a0 to d0, then copies d0 to the memory at a0, then adds 36 to a0, then tests d0, then branches if the last result was not zero, then subtracts 36 from a0, then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `frag_btst_beq_clr_rts_2`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_tst_beq_rts_4`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_beq_rts_5`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_beq_rts_6`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `calculate_position_and_update`: Calculates position values based on memory data and performs conditional updates to memory locations with specific offsets.
- `frag_move_addi_lsr_adda_ori_rts`: Short code fragment that copies d4 to the memory at a0, then adds 8 to d4, then copies d4 to the memory at an offset from a0, then shifts d2 right by 1, then copies d2 to the memory at an offset from a0, then adds 36 to a0, then copies a0 to a fixed memory address, then merges 4 into a fixed memory address, then returns.
- `frag_lea_tst_beq_subi_rts`: Short code fragment that loads the address of a fixed memory address into a3, then tests the memory at an offset from a3, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a3, then returns.
- `initialize_loop_data`: Copies data from a structure to a global variable, performs arithmetic operations on a counter, and stores intermediate results in memory locations pointed to by a3.
- `return_immediately`: Returns without performing any operation.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_ori`: Short code fragment that merges 88 into d3 (5 times in a row).
- `initialize_dma_parameters`: Initializes DMA parameters by setting various memory locations with specific word and longword values, then performs iterative updates using a loop.
- `frag_move_rts_9`: Short code fragment that copies d7 to the memory at an offset from a5, then copies d4 to the memory at an offset from a5, then copies 1025 to the memory at an offset from a5, then returns.
- `fill_graphics_table`: Writes graphics data to a memory location by processing byte values from another memory area, with shifting and masking operations applied to generate specific word values.
- `setup_audio_parameters`: Initializes audio volume registers and processes sound data from a memory area, updating a global variable with calculated addresses based on byte comparisons.
- `update_audio_dma_channels_2`: Increments a global counter and branches to another routine when the counter reaches six.
- `handle_state_branches_2`: Compares a global variable with several constants and branches to different locations based on the comparison results, returning immediately.
- `handle_state_branches`: Compares a global variable with several constants and branches to different locations based on the comparison results, returning immediately if no match is found.
- `frag_clr_move_lsr_bra_2`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_clr_move_andi_bra_2`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `process_sound_index`: Shifts a value left by one bit, clears a register, copies data from memory with an offset, and performs comparisons to determine branching behavior.
- `frag_move_rts_10`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `update_position_add`: Calls another routine, clears a register, copies data from memory with an offset, masks the value with 15, adds it to a memory location, and performs boundary checks.
- `update_position_subtract`: Calls another routine, clears a register, copies data from memory with an offset, masks the value with 15, subtracts it from a memory location, and performs boundary checks.
- `frag_move_rts_11`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `set_flag_bit_from_command_2`: Sets bit value 2 of a global variable from bit zero of a command byte, leaving the other bits unchanged.
- `frag_clr_move_andi_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then copies d0 to a fixed memory address, then returns.
- `frag_cmpa_bne_lea_rts_4`: Short code fragment that compares a6 with 26554, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_5`: Short code fragment that compares a6 with 26578, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_6`: Short code fragment that compares a6 with 26602, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_lea_rts_2`: Short code fragment that loads the address of a location in the code into a4, then returns.
- `update_audio_dma_channels`: Configures audio DMA parameters by setting up channel registers and enabling DMA channels, then manages counters and flags for audio sequence control.
- `update_dma_parameters_2`: Copies word values from memory with offsets, performs arithmetic operations on long values, updates global variables, and enables DMA channels.
- `update_dma_parameters`: Copies word values from memory with offsets, performs arithmetic operations on long values, updates global variables, and enables DMA channels based on conditional checks.
