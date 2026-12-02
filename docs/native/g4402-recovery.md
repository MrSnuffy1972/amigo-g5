# Game 4402 (MikeReadsComputerPopQuiz v1.0 0867): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04402). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (827100 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 261 of 261 named (0 author symbols), 261 of 261 described (136 by rule, 122 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3196 of 3196 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5894 of 5894 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 337838 |
| code | 20216 |
| data | 463922 |
| padding | 4 |
| unused | 5120 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 184 | 16 |
| logged disk load from Disk.1 | 1 | 117 | 4 |
| logged disk load from Disk.1 | 1 | 5501 | 209 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 43 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 26 |

## Cases handled

- MikeReadsComputerPopQuiz_v1.0_0867/MikeReadsComputerPopQuiz_v1.0_0867_hdf/MikeReadsComputerPopQuiz/Disk.1: raw disk image (344064 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- MikeReadsComputerPopQuiz_v1.0_0867/MikeReadsComputerPopQuiz_v1.0_0867.hdf: hard-disk image (AmigaDOS OFS, 896 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree MikeReadsComputerPopQuiz_v1.0_0867_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- MikeReadsComputerPopQuiz_v1.0_0867/MikeReadsComputerPopQuiz_v1.0_0867_hdf/MikeReadsComputerPopQuiz/Disk.1: 2 logged loads cover 337920 bytes of the image
- MikeReadsComputerPopQuiz_v1.0_0867/MikeReadsComputerPopQuiz_v1.0_0867_hdf/MikeReadsComputerPopQuiz/Disk.1: chunks 0-3 (bytes 0-1024) outside the filesystem hold data, not code (opcode density 0.049, entropy 4.40)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `setup_audio_parameters` (Disk.1 +an address loaded at an address (319488 bytes)): Configures audio channel settings by calculating offsets, copying values, and setting up multiple entries with specific parameters in a data table. Kind: disk hardware check. Pass path: ADKCON register read or track sync validation.

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system_2`: Initializes memory regions, sets up interrupt handlers, configures DMA and interrupt control registers, and calls initialization routines before jumping to a final routine.
- `initialize_system`: Initializes system registers and clears memory, then sets up hardware configuration including display and interrupt settings before jumping to a fixed address.
- `frag_move_nop_rte`: Short code fragment that copies a fixed memory address to a fixed memory address, then pauses for one no-operation step (4 times in a row), then returns from the exception.
- `frag_btst_beq_dbra_rts_jmp`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then returns, then jumps to another point in the code.
- `frag_bsr_ror_cmp_beq_cmpi_rts`: Short code fragment that calls frag_pea_bra, then rotates d1 right by 1, then compares d0 with a location in the code, then branches if the last result was zero, then compares d0 with 88, then returns.
- `spin_in_infinite_loop`: Reads the vertical-position hardware register and then enters an infinite loop, never returning to its caller.
- `process_input_byte`: Reads a byte from the CIA input port, processes its bits to update a global variable, and writes the updated value to the CIA output port.
- `frag_move_lea_movea`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then copies d0 to the memory at a0, then copies the top of the stack to a0.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `calculate_screen_position`: Calculates screen coordinates based on input values and stores the result in a global variable, then calls another routine through a function pointer.
- `frag_movem_moveq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads 1 into d2, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_jsr_tst_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `set_interrupt_handler`: Stores a routine address as the interrupt handler, programs a CIA interrupt control value and a control register, then sets interrupt enable bits and returns.
- `process_interrupt`: Checks interrupt status flags from hardware registers, processes joystick input data, performs bit manipulation on input values, and handles conditional branching based on comparison results.
- `process_byte_comparison`: Compares bytes from memory locations and handles different conditions based on the comparison results, including looping and conditional branching.

### logged disk load from Disk.1

- `initialize_video_mode`: Sets up video hardware registers including bitplane and display window configuration, enables DMA, and performs a loop that decrements a counter before jumping to another routine.
- `parse_file_format`: Parses a file structure by checking magic numbers, processes different chunk types including header, body, and colormap data, performs bit manipulation operations on pixel data, and handles memory copying for image data.
- `copy_byte_sequence`: Copies bytes between memory locations in a loop, handling both positive and negative counts by either copying or duplicating bytes based on the count value.
- `update_video_registers`: Updates video hardware registers including setting a bit in a global variable, checking a status flag, and writing to specific register addresses.

### logged disk load from Disk.1

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_btst_bne_bclr_beq_rts`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was not zero, then clears bit 0 of a fixed memory address (2 times in a row), then branches if the last result was zero, then returns.
- `shift_random_seed`: Performs bit shifting operations on a global variable using loop iterations and bitwise operations to generate a pseudo-random sequence.
- `initialize_memory_blocks`: Initializes memory blocks by setting up pointers, calling another routine multiple times, and clearing specific memory locations with zero values.
- `generate_random_bit`: Generates a pseudo-random number by calling a seed shifting routine, performs bit comparisons with memory values, sets bits in a global array based on the random value, and updates global variables.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies a fixed memory address to d1, then calls another routine, then copies d1 to a fixed memory address, then returns.
- `set_random_bit`: Calls a random seed routine multiple times, extracts specific bits from the result, sets bits in a memory location based on those extracted values, and updates global variables.
- `shuffle_array_elements`: Initializes an array with sequential values, performs multiple iterations of swapping elements at random positions, uses a random seed routine to determine swap locations, and updates the array in-place.
- `swap_array_elements`: Copies data from one memory location to another, performs bit manipulation operations on random values, swaps byte elements at calculated positions in an array, and updates global variables.
- `process_input_character`: Reads a byte from a memory location, compares it to ASCII range 97-123, and if within range, clears bit 5 of that byte.
- `process_input_characters`: Processes characters from an input buffer, skips control characters, updates counters, and calls routines to process each character while handling case conversion for alphabetic characters in a specific range.
- `initialize_and_execute_sequence`: Initializes a sequence of operations by setting up register values and calling multiple subroutines to perform character processing and buffer operations.
- `convert_character_case`: Loads a character from a buffer, compares it to ASCII range 97-122, and if within range, clears bit 5 of the character byte.
- `parse_text_buffer`: Parses text from an input buffer, processes characters based on conditions, and builds a formatted output string with special handling for spaces and end markers.
- `setup_memory_pointers`: Calculates memory addresses based on global variables, sets up multiple pointer locations in global memory, calls an initialization routine, and clears specific memory locations with zero values.
- `initialize_game_state`: Sets up initial game display registers including bitplane control, sprite configuration, and DMA settings, then configures copper lists and interrupt handlers before returning.
- `setup_game_configuration`: Sets up game configuration by initializing memory addresses, configuring hardware registers, and preparing data structures for gameplay.
- `configure_display_registers`: Configures display hardware registers by copying data from a source location to the color register address at a fixed address.
- `setup_game_state_variables`: Sets up various game state variables including memory addresses, counter values, and configuration parameters before initiating gameplay.
- `configure_game_parameters`: Configures game parameters by setting up memory locations with specific values, initializing counters, and preparing data structures for game execution.
- `update_counters_and_execute_operations`: Updates multiple counters in a global variable structure by adding four to each, performs conditional operations based on counter values, and executes several subroutines with specific parameters when certain conditions are met.
- `execute_four_subroutines`: Loads word values from two global memory locations, calls four different routines with those values as parameters, and returns immediately after all calls complete.
- `manage_game_configuration`: Manages game configuration by setting up parameters, processing input conditions, and calling routines to update game state and perform bit-block transfers.
- `compare_coordinates`: Compares coordinate values from memory locations using bitwise operations and conditional branches to determine relative positions and set flags accordingly.
- `initialize_and_execute_sequence_2`: Initializes a sequence of operations by setting up register values and calling multiple routines to perform character processing and buffer management, then updates game state variables based on input validation and random number generation.
- `update_game_state`: Updates game state variables based on input validation and random number generation, then calls a rendering routine and sets a bit in a global flag variable.
- `validate_coordinate_difference`: Validates differences between coordinate values by comparing them with specific thresholds and setting flags based on the comparison results.
- `frag_bset_bra_3`: Short code fragment that sets bit 1 of d0, then jumps to another point in the code.
- `frag_bset_rts_2`: Short code fragment that sets bit 7 of d0, then returns.
- `update_quiz_state`: Updates quiz-related game state variables based on input validation and random number generation, then calls a rendering routine and sets a bit in a global variable.
- `update_quiz_state_2`: Updates quiz-related game state variables based on input validation and random number generation, then calls a rendering routine and sets a bit in a global variable.
- `process_input_sequence`: Processes input characters by reading bytes from memory, validating them against ASCII ranges, and updating game state variables based on comparisons.
- `validate_coordinate`: Validates coordinate differences by comparing them with specific thresholds and sets a flag based on the comparison results.
- `initialize_game_data`: Initializes game data structures by setting up memory pointers, clearing variables, and configuring various game state parameters.
- `process_game_state`: Updates a global variable based on input conditions and bit operations, then performs conditional execution paths including loops and subroutine calls before returning a status value.
- `update_sprite_data`: Reads a word value from a pointer, uses it as an index to access a table, copies data from the table to multiple global variables, and calls several routines to process the data.
- `handle_input_and_update_state`: Handles input processing by checking conditions, updating state variables, and calling routines to manage game flow based on input validation.
- `parse_and_execute_commands_2`: Parses byte values from a buffer, performs conditional branches based on value comparisons, and calls other routines to execute different commands.
- `process_input_bits`: Tests bits in a global variable and updates a counter based on the results, with conditional jumps and memory writes.
- `frag_move_bsr_btst_bne_clr_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bsr_btst_bne_clr_bra_3`: Short code fragment that copies the memory at an offset from a5 to d2, then calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bsr_btst_bne_clr_bra_5`: Short code fragment that copies the memory at an offset from a5 to d2, then calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `check_and_update_flag`: Tests a global variable and updates a word at offset 16 of a structure in a5 based on the test results, then returns the value of the global variable.
- `frag_move_bsr_tst_beq_btst_bne_clr_bra`: Short code fragment that copies 15 to the memory at an offset from a5, then calls another routine, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_move_rts_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies a fixed memory address to d0, then branches if the last result was zero, then returns.
- `return_constant`: Returns the constant 128 in d0 to the caller without any other effect.
- `frag_move_bsr_btst_bne_clr_bra_6`: Short code fragment that copies the memory at an offset from a5 to d2, then calls another routine, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `check_and_update_state`: Tests a word value at offset 18 of a structure, branches if zero, then tests a global variable and returns 128 if it is zero.
- `initialize_and_test`: Sets a word value 15 at offset 16 of the structure in a5, calls another routine, then tests a long value at memory address 2fca and branches if zero.
- `frag_tst_beq_move_rts_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies a fixed memory address to d0, then branches if the last result was zero, then returns.
- `return_constant_2`: Returns the constant 128 in d0 to the caller without any other effect.
- `parse_input_chars`: Reads characters from a buffer, skips control characters, updates counters, and calls routines to process each character.
- `frag_move_bpl_tst_bmi_bsr_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was not negative, then tests the memory at a0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bmi_bsr_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `shift_and_multiply`: Copies data from a table indexed by a masked value from d0 register, performs bit rotation on d0, and stores the result on stack before returning.
- `frag_move_bra`: Short code fragment that copies the top of the stack to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_tst_beq_cmp_bne_subq_rts`: Short code fragment that copies d1 to the stack, then tests d0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to d1, then compares d1 with 255, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies the top of the stack to d1, then returns.
- `configure_display_dma`: Sets up hardware display registers including bitplane control, sprite control, and DMA configuration with specific values, then enables DMA channels and interrupts.
- `initialize_display_registers`: Initializes multiple hardware display registers including bitplane control, sprite control, and DMA configuration with specific values, then sets up copper list pointers and enables interrupts.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 15 into d1, then copies d0 to the memory at a1 (advancing a1), then adds 2 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then returns.
- `copy_and_filter_data`: Copies word values from one memory location to another, applies conditional comparisons to filter values within a range, and continues processing until specific termination conditions are met.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to a0, then copies a1 to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `combine_multiplications`: Processes three values derived from input word through shifts and masking operations, multiplies them with another word value, then combines results using bitwise OR operations.
- `initialize_coprocessor`: Initializes a coprocessor by calling another routine multiple times, writing a global variable to a hardware register, and looping 17 times.
- `decrement_and_execute`: Decrements a counter from 16 down to zero while repeatedly calling another routine, writing a global variable to a hardware register during each iteration.
- `handle_interrupts`: Reads joystick or mouse port data, processes bit tests on input values, calls other routines based on test results, updates global variables with processed values, and handles interrupt requests.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `conditional_execution`: Tests a global variable for specific values and calls another routine based on the comparison results, then updates a global variable with an address.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `check_and_process_condition`: Checks a condition using a memory value comparison, then processes data through multiple operations including address calculations and subroutine calls.
- `update_and_process_data`: Calculates a new value by adding and XORing word values from memory locations, performs bit operations on the result, and calls other routines based on conditional checks.
- `process_data_blocks`: Processes data blocks by calling another routine multiple times with specific parameters, using addresses from global variables to calculate offsets.
- `iterate_and_offset`: Processes data by iterating a counter down from 32, calculating an address offset based on the counter value, and calling another routine with the calculated offset.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (btst.l, btst.l, eori.b) and then falls through into the code that follows, with no return of its own.
- `frag_moveq_movea_lea_move_bsr_rts`: Short code fragment that loads 30 into d0, then copies a fixed memory address to a1, then loads the address of a location in the code into a3, then copies an indexed entry from a3 to d0, then loads 11 into d1, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then loads the address of a location in the code into a2, then calls another routine, then returns.
- `calculate_offset_and_loop`: Calculates a memory offset using multiplication and addition operations, then performs a loop that decrements a counter until it reaches zero.
- `clear_and_test_bits`: Writes a word value from d3 register to memory address 78e of a0 register, clears bit in memory pointed by a4 register, and performs multiple bit tests on values from a2 register.
- `process_array_elements`: Processes array elements by calculating addresses through multiple additions and jumps, then calls subroutines to handle data transfer and memory operations.
- `frag_lea_add_cmp_bra`: Short code fragment that loads the address of a location in the code into a1, then adds d0 to d0, then compares d0 with 24, then jumps to another point in the code.
- `iterate_and_process_data`: Iterates through data using incrementing counter values, performs address calculations with multiple memory operations, and calls routines for data processing.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (andi.l, andi.l) and then falls through into the code that follows, with no return of its own.
- `iterate_and_process`: Iterates through a byte sequence, processes each byte with a lookup table, and performs conditional operations based on the byte value.
- `load_and_process_table_entry`: Loads a word value from a table using a register as an index, pushes it onto the stack, then calls two routines with values from the stack before adjusting the stack pointer and returning.
- `frag_movem_lea_move_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a6, then copies 40 to d0, then copies 175 to d1, then copies 240 to d2, then copies 20 to d3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_lea_bra`: Short code fragment that copies 65535 to a fixed memory address, then loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6, then copies 64 to d0, then copies 16 to d1, then copies 191 to d2, then copies 55 to d3, then jumps to another point in the code.
- `frag_lea_move_bsr_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6, then copies 128 to d0, then copies 112 to d1, then copies 63 to d2, then copies 63 to d3, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to the memory at an offset from a6, then copies 96 to d0, then copies 16 to d1, then copies 127 to d2, then copies 95 to d3, then jumps to another point in the code.
- `initialize_and_execute_functions`: Initializes global variables with memory addresses, calls multiple routines with specific parameters, and performs bit-block transfers using pattern data from tables.
- `frag_move_bsr_movea_adda_lea_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then calls another routine, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then adds the memory at a0 to a0, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then calls another routine, then returns.
- `reset_and_execute_operations`: Resets specific memory locations to zero values, initializes global variables, and calls other routines to perform operations based on conditional checks.
- `copy_memory_blocks`: Copies 8 words at a time from one memory block to another, processing 64 memory locations in total through a loop that decrements d7 register.
- `frag_move_movea_lea_moveq_movem_dbra_rt`: Short code fragment that copies d0 to d1, then copies a fixed memory address to a0, then loads the address of the memory at an offset from a0 into a0 (2 times in a row), then loads 63 into d2, then copies several registers to or from memory, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `frag_lea_add_adda_movea_jsr_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then adds d6 to d6, then adds an indexed entry from a3 to a3, then copies a1 to a2, then calls the routine whose address is in a3, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `update_pixel_mask`: Processes four 16-bit values from a source pointer and updates pixel mask data at multiple offsets in a target array using bitwise OR and AND operations.
- `execute_function_table`: Uses a function table indexed by d6 register to call functions, increments a2 register and decrements d7 register until loop completes.
- `copy_pattern_data`: Copies word-sized data from a source buffer through a pointer to multiple destinations in memory, with specific offsets of 7998, 15998, and 23998 bytes from the base address.
- `execute_function_table_2`: Uses a function table indexed by d6 register to call functions, increments a2 register and decrements d7 register until loop completes.
- `setup_blitter`: Initializes blitter registers with specific values and waits for a bit in the DMA control register to clear before returning.
- `frag_move_dbra_rts`: Short code fragment that copies 3999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then loops back while counting down d0, then returns.
- `xor_data_blocks`: Processes data blocks by reading word values, performing bit shifts, calculating addresses, and applying XOR operations to memory locations with specific offsets.
- `rotate_left_words`: Performs a left rotate operation on 13 consecutive words from a memory location, repeating this process for 47 iterations.
- `blit_and_process`: Performs multiple bit block transfers using hardware registers and processes pixel data through bitwise operations on a global buffer.
- `frag_move_clr_bmi_bsr_bra`: Short code fragment that copies a1 to the stack, then clears d1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then clears d1, then calls another routine, then jumps to another point in the code.
- `parse_and_execute`: Parses byte values from a buffer, performs conditional branches based on comparisons, and calls other routines to execute different commands while managing stack pointers.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `parse_and_execute_commands`: Parses byte values from a buffer, performs conditional branches based on value comparisons, and calls other routines to execute different command types with data processing.
- `update_table_index`: Writes a byte value from a register to a table at an offset, increments the offset, and resets it to zero when reaching a limit.
- `buffer_read_increment`: Reads a byte value from a buffer at an offset, increments the offset, and resets it to zero when reaching a limit.
- `frag_move_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `copy_word_table_entries`: Reads a word value from a table, uses it as an offset to calculate a source address, then copies 47 consecutive 16-bit values from that source location to a destination buffer.
- `bitwise_or_accumulate`: Performs bitwise OR operations on data from two sources with a shift value, accumulating results in a destination structure while handling boundary conditions.
- `bitwise_or_with_negation`: Processes data through bitwise OR and negation operations, storing results in a destination structure with specific offset calculations.
- `data_copy_with_shift`: Copies data from source to destination with shifting and swapping operations, handling multiple iterations and boundary conditions.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 31 to d2, then copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d2, then returns.
- `process_table_entry`: Reads a table entry using a counter value, calculates offsets based on the entry, and processes data through two subroutine calls before returning.
- `process_and_loop`: Processes data through a loop that decrements a counter and performs bit testing and clearing operations, then returns.
- `loop_with_increment`: Executes a loop that increments a counter and calls routines for data processing, handling boundary conditions and returning when the counter reaches a specific value.
- `transfer_and_swap_data_2`: Transfers data between memory locations using movem instructions, performs word swapping operations on data values, and stores results at sp.
- `transfer_and_swap_data`: Transfers data between memory locations using movem instructions, performs word swapping operations on data values, and stores results at specific offsets in memory.
- `clear_and_transfer_data_2`: Clears memory locations with zero values, transfers data between memory areas using movem instructions, and performs word swapping operation.
- `clear_and_transfer_data`: Clears memory locations with zero values, transfers data between memory areas using movem instructions, and performs word swapping operations on data values before returning.
- `memory_fill_pattern`: Fills memory locations with repeated patterns of values from a register, using multiple offset calculations and loop iterations.
- `memory_fill_pattern_clear`: Fills memory locations with repeated patterns of values from a register while clearing specific high-order memory locations.
- `process_bit_data`: Processes 16-bit word data by performing bitwise OR operations on multiple source values, inverts the result, and stores the inverted and original values at specific offsets in a memory area pointed to by a register.
- `frag_adda_move_bsr_movea_lea_bra`: Short code fragment that adds 6572 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 32768 to d0, then copies 32767 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_adda_move_bsr_movea_lea_bra_2`: Short code fragment that adds 6574 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 1 to d0, then copies 65534 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_adda_move_bsr_movea_lea_bra_3`: Short code fragment that adds 6584 to a1, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies 32768 to d0, then copies 32767 to d1, then copies 27 to d2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `execute_repeated_operations`: Executes a series of operations by calling a routine multiple times in a loop, adjusting memory pointers and counters before returning.
- `frag_moveq_move_lea_dbra_rts`: Short code fragment that loads 0 into d0, then copies 311 to d1, then loads the address of a fixed memory address into a0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `frag_move_lea_moveq_addi_dbra_rts`: Short code fragment that copies an address to a fixed memory address (3 times in a row), then copies 199 to d0, then loads the address of a fixed memory address into a0, then loads 0 into d1, then copies d1 to the memory at a0 (advancing a0), then adds 40 to d1, then loops back while counting down d0, then returns.
- `compare_and_execute_operations`: Compares register values, exchanges them when necessary, calculates differences, and calls routines to execute operations based on the comparison results.
- `calculate_and_call`: Calculates an address by scaling a register, adding a table offset, and calling a function through a pointer in a global variable.
- `fetch_and_execute`: Fetches function pointers from a table using a counter, executes each function, and decrements the counter until it reaches zero.
- `blit_pattern_copy`: Performs multiple bit-block transfers using pattern data from a table, copying rows of pixels with specific horizontal and vertical offsets into graphics memory locations.
- `frag_move_add_lea_adda_rts`: Short code fragment that copies d0 to the memory at an offset from a6, then adds d0 to d0, then loads the address of a location in the code into a0, then adds an indexed entry from a0 to a0, then copies a0 to the memory at an offset from a6, then returns.
- `frag_btst_bchg_and_rts`: Short code fragment that tests bit d0 of the memory at a2, then tests bit d0 of the memory just below a6 (moving a6 down), then tests bit d0 of a location in the code, then flips bit d0 of the memory just below a2 (moving a2 down), then masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (4 times in a row), then returns.
- `frag_or_and_rts`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (4 times in a row), then returns.
- `frag_and_or_rts`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_or_and_rts_2`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_and_or_rts_2`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_3`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_3`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_or_and_rts_4`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1 (2 times in a row), then returns.
- `frag_and_or_rts_4`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_5`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1 (2 times in a row), then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_5`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_6`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1, then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_6`: Short code fragment that masks the memory at a1 with d1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_7`: Short code fragment that merges d0 into the memory at a1, then masks the memory at an offset from a1 with d1, then merges d0 into the memory at an offset from a1 (2 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_and_or_rts_7`: Short code fragment that masks the memory at a1 with d1, then merges d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_or_and_rts_8`: Short code fragment that merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `frag_eor_and_rts`: Short code fragment that exclusive-ors d0 into the memory at a1, then exclusive-ors d0 into the memory at an offset from a1 (3 times in a row), then masks the memory at an offset from a1 with d1, then returns.
- `process_input_byte_2`: Processes an input byte by storing it in a buffer and updating counters, then executes a function from a table when the buffer is full.
- `set_interrupt_mask`: Sets the interrupt mask bits in the status register and writes a series of byte values to data registers d1, d2, and d4, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then returns.
- `frag_addq_rts`: Short code fragment that adds 8 to the memory at an offset from a6, then returns.
- `frag_clr_move_bsr_rts`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then calls another routine, then returns.
- `frag_clr_move_rts_movem`: Short code fragment that clears d0, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then returns, then restores saved registers from the stack, then returns.
- `update_and_process`: Updates counters and pointers in a structure, performs bitwise operations on data from a buffer, and calls a handler routine based on computed values.
- `process_bit_operations`: Reads two bytes from a buffer, performs bitwise operations on data at a calculated address, and updates multiple memory locations with modified values based on bit shifts and rotations.
- `frag_movea_move_bra`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies 4649 to d0, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to a0, then copies 300 to d0, then jumps to another point in the code.
- `setup_audio_dma`: Configures audio DMA settings and waits for interrupt flags before setting up audio registers and starting playback.
- `check_condition_and_execute`: Tests a global variable condition, then executes a series of function calls based on the result and another global variable check.
- `execute_function_with_parameter`: Prepares a parameter value, navigates through memory locations, and executes two function calls using a table pointer.
- `process_input_with_mask`: Sets up a parameter, navigates through memory locations, executes function calls, applies a bitwise AND mask to the result, and continues processing if the result is non-zero.
- `frag_bra_3`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `setup_audio_parameters`: Configures audio channel settings by calculating offsets, copying values, and setting up multiple entries with specific parameters in a data table.
- `frag_tst_bmi_subq_bne_movea_clr_move_jm`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was negative, then subtracts 1 from the memory at an offset from a2, then branches if the last result was not zero, then copies the memory at an offset from a2 to a3, then clears d4, then copies the memory at a3 (advancing a3) to d4, then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `load_and_process_data`: Reads a byte from a buffer and uses it as an index to fetch a word value from a table, then stores that word on the stack.
- `frag_move_ext_bra`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then sign-extends d4, then copies d4 to the memory at an offset from a2, then jumps to another point in the code.
- `store_and_branch`: Copies a byte from a buffer to a global variable, then stores another word value from a table into a specific offset of another global structure.
- `update_pointer_and_offset`: Calculates an address by adding a byte value to a table pointer, then stores the value at that address into a global structure.
- `update_pointer_and_calculate_offset`: Reads bytes from a source pointer, updates memory locations with the pointer value, calculates an offset using a lookup table, and updates another memory location with the result.
- `frag_moveq_move_movea_bra`: Short code fragment that loads 0 into d4, then copies the memory at a3 (advancing a3) to d4, then copies the memory at an offset from a2 to a4, then copies a3 to the memory just below a4 (moving a4 down), then copies d4 to the memory just below a4 (moving a4 down), then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_movea_subq_beq_bra`: Short code fragment that copies the memory at an offset from a2 to a4, then subtracts 1 from the memory at a4, then branches if the last result was zero, then copies the memory at an offset from a4 to a3, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of the memory at an offset from a4 into a4, then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_movea_move_bra_3`: Short code fragment that copies the memory at an offset from a2 to a4, then copies a3 to the memory just below a4 (moving a4 down), then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a2 to a4, then copies the memory at a4 to a3, then jumps to another point in the code.
- `frag_movea_move_lea_bra`: Short code fragment that copies the memory at an offset from a2 to a4, then copies the memory at a4 (advancing a4) to a3, then copies a4 to the memory at an offset from a2, then loads the address of a location in the code into a4, then copies a4 to the memory at an offset from a2, then jumps to another point in the code.
- `update_flags_and_memory`: Sets up a flag word, copies data from one memory location to another, performs bitwise operations on a global variable, and stores the result back to memory.
- `initialize_hardware_registers`: Initializes multiple hardware registers including CIAA_ICR, CIAA_PRA, CIAA_TAHI, CIAA_TALO, INTENA, and INTREQ with specific values.
- `process_keyboard_input`: Reads a byte from the keyboard serial register, processes its bits through a series of bitwise operations, compares the result with specific values, and updates a global variable based on the comparison outcomes.
- `update_joystick_state`: Reads joystick port data, sets or clears bits in a working word based on bit tests, updates a global variable with the result, and performs bitwise operations on another global variable.
- `update_mouse_state`: Reads mouse port data, sets or clears bits in a working word based on bit tests, updates a global variable with the result, and performs bitwise operations on another global variable.
- `frag_move_lea_movea_add_dbra_rts`: Short code fragment that copies 27 to d0, then loads the address of a location in the code into a0, then copies a0 to a1, then copies the memory at a1 to d1, then adds a0 to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `execute_until_zero`: Executes a routine through a function pointer, continues looping while the result is non-zero, and calls another routine when the result becomes zero.
- `execute_until_masked_zero`: Executes a routine through a function pointer, continues looping while the masked result (with 7) is non-zero, and calls another routine when the masked result becomes zero.
- `initialize_hardware`: Initializes several CIA and custom hardware registers with specific values, sets up interrupt vectors, and configures timer and interrupt control registers for system operation.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_bra_move_movem_rte`: Short code fragment that jumps to another point in the code, then copies d0 to a fixed memory address, then restores saved registers from the stack, then copies 8 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
