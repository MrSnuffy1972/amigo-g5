# Game 2987 (Bubble Dizzy): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02987). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 49 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 293 of 293 named (0 author symbols), 293 of 293 described (99 by rule, 181 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 179 of 179 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 186580 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6048 of 6048 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 602 |
| data | 283986 |
| padding | 5716 |
| unused | 610816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bubble Dizzy.adf:VC | 1 | 182 | 3 |
| Bubble Dizzy.adf:GAMECODE#unpacked | 1 | 5302 | 265 |
| Bubble Dizzy.adf:bootblock | 1 | 29 | 2 |
| logged disk load from Bubble Dizzy.adf boot-block load | 1 | 0 | 0 |
| logged disk load from Bubble Dizzy.adf boot-block load | 1 | 300 | 22 |
| Bubble Dizzy.adf:VC#unpacked | 1 | 235 | 1 |
| Bubble Dizzy.adf:SPRITES.RAW#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Bubble Dizzy/Bubble Dizzy.adf:MAP2: IMP: File Imploder-packed, unpacked with ancient (1878 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:PANEL.RAW: IMP: File Imploder-packed, unpacked with ancient (3748 -> 6432 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP3: IMP: File Imploder-packed, unpacked with ancient (1932 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP4: IMP: File Imploder-packed, unpacked with ancient (2228 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP5: IMP: File Imploder-packed, unpacked with ancient (2160 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP1: IMP: File Imploder-packed, unpacked with ancient (9334 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FIN.PIC: IMP: File Imploder-packed, unpacked with ancient (10168 -> 30752 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP2: IMP: File Imploder-packed, unpacked with ancient (7776 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:OXYGEN.RAW: IMP: File Imploder-packed, unpacked with ancient (558 -> 1440 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP3: IMP: File Imploder-packed, unpacked with ancient (11474 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP4: IMP: File Imploder-packed, unpacked with ancient (10260 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FONT2.RAW: IMP: File Imploder-packed, unpacked with ancient (1492 -> 2560 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP5: IMP: File Imploder-packed, unpacked with ancient (11820 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:TITLEPIC.RAW: IMP: File Imploder-packed, unpacked with ancient (25066 -> 51264 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:BUBBLES.RAW: IMP: File Imploder-packed, unpacked with ancient (348 -> 1024 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:TITLE.RAW: IMP: File Imploder-packed, unpacked with ancient (7840 -> 30752 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:BLOCKS.RAW: IMP: File Imploder-packed, unpacked with ancient (31340 -> 64032 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FONT3.RAW: IMP: File Imploder-packed, unpacked with ancient (1368 -> 2560 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FONT1.RAW: IMP: File Imploder-packed, unpacked with ancient (426 -> 640 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:SPRITES.RAW: IMP: File Imploder-packed, unpacked with ancient (48706 -> 153664 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:BDM: IMP: File Imploder-packed, unpacked with ancient (28066 -> 55324 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:GAMECODE: Imploder Data (xfd)-packed, unpacked with ancient (19218 -> 36476 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP1: IMP: File Imploder-packed, unpacked with ancient (1626 -> 5120 bytes)
- reference crashes at an address (HLE illegal instruction an address at an address: through vector 0, as before (vector 4 is 0 again)): 31 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- Bubble Dizzy/Bubble Dizzy.adf: the boot block reads 22528 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- Bubble Dizzy/Bubble Dizzy.adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Bubble Dizzy/Bubble Dizzy.adf:VC: crunched executable unpacked with ancient scan (IMP: File Imploder, 17514 -> 32916 bytes), 11 of 11 windows confirmed in reference RAM, loaded at an address: recovered as u5
- Bubble Dizzy/Bubble Dizzy.adf:SPRITES.RAW#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bubble Dizzy/Bubble Dizzy.adf: 2 logged loads cover 0 bytes of the image
- Bubble Dizzy/Bubble Dizzy.adf:VC: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 186580 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bubble Dizzy.adf:VC

- `setup_stack_and_trap`: Sets up the stack pointer to a fixed address, loads a program counter relative address into a0, stores it at a fixed memory location, and executes a trap instruction.
- `initialize_hardware`: Sets up custom hardware registers including DMA control, interrupt enable, and color settings, then performs a memory copy operation before trapping to the operating system.
- `decode_compressed_data`: Decompresses compressed data from a source pointer to a destination buffer using a bit-level decoding algorithm with lookup tables.

### Bubble Dizzy.adf:GAMECODE#unpacked

- `setup_system_and_graphics`: Initializes system registers, sets up graphics data structures, configures interrupt handling, loads font information, and prepares memory blocks for game display elements.
- `handle_interrupts_and_updates`: Checks interrupt status flags in hardware registers and branches based on their values, then saves and restores processor registers before calling multiple routines and updating counter variables.
- `frag_movem_jsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_clr_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 136 to a fixed memory address, then copies 32776 to the memory at an offset from a6, then copies 1 to a fixed memory address, then clears a fixed memory address (3 times in a row), then returns.
- `handle_keyboard_input`: Reads a byte from the keyboard serial register, processes it through a bit manipulation routine, and stores the result in a table at offset 92 of the structure in a6.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then compares a0 with a1, then branches if the last result was not zero, then returns.
- `initialize_graphics_data`: Writes a series of predefined 32-bit and 16-bit values into a memory buffer starting at address 5250, with some calls to other routines that fill additional data segments.
- `setup_rendering_parameters`: Writes a sequence of graphics parameters into memory starting at address 53f4, including color values and positioning data, with multiple calls to helper routines for data filling.
- `configure_display_settings`: Initializes display-related data by writing various color and positioning values into memory starting at address 53f4, with calls to helper routines for additional parameter setup.
- `fill_words_with_increments`: Writes a running sequence of word values into a table, four words per iteration: a counter, the high half of a 32-bit value, the counter plus two, and the low half of that value.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies d1 to the memory at a0 (advancing a0), then copies d0 to the memory at a0 (advancing a0), then adds 2 to d1, then loops back while counting down d7, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 21072 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies 34272 to the memory at an offset from a6, then returns.
- `copy_memory_block`: Copies data from one memory location to another in a loop, advancing both source and destination pointers while decrementing a counter until it reaches zero.
- `frag_move_subq_bne_movem_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 2 from d2, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `generate_pseudo_random_value`: Generates a pseudo-random value by performing bit operations on an input word, with conditional execution based on the result of a comparison and loop iterations.
- `validate_memory_locations`: Tests multiple memory addresses for valid data by calling another routine, continues testing until all locations return positive results, then clears a global variable.
- `compare_and_initialize_strings`: Compares memory contents with a specific constant value and initializes string data based on comparison results, managing pointers and returning different values depending on match conditions.
- `process_string_comparison_loop`: Processes character-by-character string comparison with early termination conditions, manages memory pointers, and handles conditional branching based on comparison results.
- `copy_and_branch`: Copies a longword from a structure offset to a register, updates another structure pointer, then performs a bit test on the copied value and branches based on the result.
- `check_and_set_color`: Clears a color register, sets it to a specific value, tests a bit in a hardware register, and branches based on that test result before jumping to another routine.
- `process_data_loop`: Loads data from a table into a register, checks for zero value and branches if found, otherwise copies bytes from one memory location to another in a loop until counter reaches zero.
- `manage_memory_structure`: Moves data between memory locations using pointer arithmetic, updates a counter in a structure, and performs a series of memory operations before returning.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `check_signature_and_decompress`: Compares data at address in a0 against two specific values, branches based on results, and calls a decompression routine when the second comparison fails.
- `frag_move_bra`: Short code fragment that copies an address to the memory at a0, then jumps to another point in the code.
- `frag_lea_move_moveq_rol_addq_andi_dbra`: Short code fragment that loads the address of a location in the code into a0, then copies 177 to d7, then loads 0 into d1, then loads 0 into d0, then copies the memory at a0 to d0, then rotates d0 left by d1, then copies d0 to the memory at a0 (advancing a0), then adds 1 to d1, then masks d1 with 7, then loops back while counting down d7.
- `frag_move_lea_moveq_addi_dbra_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 191 to d1, then copies d0 to the memory at a0 (advancing a0), then adds 168 to d0, then loops back while counting down d1, then returns.
- `check_and_update_frame_data`: Checks if a frame counter is zero, and if not, processes input data to update frame-related variables and calls another routine for further processing.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 8063 to d0, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `initialize_display_registers`: Sets up display registers including color values, DMA control, interrupt enable flags, and clears sprite data by writing zeros to multiple sprite registers.
- `process_input_and_update_flags`: Processes keyboard input based on a specific key value, updates various flag variables, and performs bit testing operations on hardware registers to set additional flags.
- `scale_and_pack_coordinates`: Processes coordinate data by masking and scaling word values, then packs the results into a destination buffer with bit manipulation.
- `update_position_with_clamp`: Updates a position value with clamping logic based on boundary checks and increments, storing the result back to memory.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `scale_coordinates`: Tests global variables for zero values and branches to different sections based on those tests, then calls a scaling routine with parameters from memory locations.
- `frag_lea_moveq_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d7, then copies a fixed memory address to d0, then calls another routine, then returns.
- `copy_and_initialize_buffers`: Copies data between memory locations and initializes several buffers by clearing their contents before performing subsequent data transfers.
- `initialize_memory_blocks`: Initializes memory blocks by writing specific values to arrays at fixed addresses, clears several memory locations, and calls multiple routines for further processing.
- `encode_position_data`: Encodes position and boundary data into a structured byte sequence with conditional increments and bit operations.
- `initialize_graphics_and_input_handling`: Initializes graphics parameters, clears multiple memory locations, processes input handling through subroutine calls, and manages game state transitions based on input conditions.
- `validate_input_flags`: Tests multiple byte values at offsets from a0 and returns 1 if all are non-zero, otherwise returns 0, with early exit conditions for each test.
- `map_input_to_output`: Maps specific input values to corresponding output values through conditional comparisons, clearing the input after processing.
- `update_bubble_data`: Loads data from tables using indexed addressing, performs arithmetic operations on the loaded values, and calls a position update routine while decrementing a counter in a loop.
- `copy_memory_blocks_and_update_counters`: Copies memory blocks between fixed addresses, updates frame counters, and manages conditional execution paths based on counter values and hardware register states.
- `initialize_graphics_parameters`: Initializes various graphics-related parameters including memory addresses, timer values, and flags with specific constant assignments.
- `process_data_structure`: Compares data at an address against a specific value and branches if equal, otherwise copies data from one memory location to another using a helper routine before continuing with further processing.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_display`: Tests global variables for zero values and branches based on those tests, then calls initialization routines and performs memory copying operations in a loop before updating various global counters.
- `frag_move_clr_lea_dbra_rts`: Short code fragment that copies a0 to a fixed memory address, then clears a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then copies 351 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_addq_andi_bne_bsr_move_movea_add_r`: Short code fragment that adds 2 to a fixed memory address, then masks a fixed memory address with 7, then branches if the last result was not zero, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a0, then masks d1 with 7, then adds d1 to d1, then copies a location in the code to the memory at an offset from a0, then returns.
- `copy_sprite_data_3`: Loads data from a table using indexed addressing, checks if the loaded value is zero and branches if so, otherwise updates a counter and calls helper routines to copy sprite information.
- `copy_sprite_data`: Copies multiple bytes from a source table to a destination structure using an index from a register, with fixed offsets for each byte copy operation.
- `copy_memory_block_2`: Copies 44 bytes from one memory location to another, advancing both pointers by 44 bytes after each iteration, for a total of 8 iterations.
- `update_and_mask_counter_values`: Updates multiple counter variables with increment operations, applies bitwise AND operations with mask values, and performs conditional execution based on flag states.
- `transfer_data_blocks`: Transfers data blocks between memory locations using a trap instruction, stores a specific long value at a fixed address, and calls multiple routines for data processing.
- `clear_and_transfer_data_blocks`: Clears two memory blocks and transfers word-sized data between arrays using a double loop structure with specific offsets.
- `generate_random_sequence`: Generates pseudo-random values in a loop, performs bit operations on each value, and stores the results at specific offsets in memory while decrementing a counter.
- `encode_position_data_3`: Calculates addresses based on register values and calls an encoding routine with calculated parameters, then processes data through multiple memory operations with specific offsets.
- `encode_position_data_2`: Performs arithmetic operations on register values to calculate addresses, then calls an encoding routine with calculated parameters while updating memory locations in a loop.
- `encode_position_with_flags`: Encodes position and boundary information into a four-byte sequence with conditional adjustments and bit operations.
- `frag_andi_lsl_add_moveq_move_bsr_rts`: Short code fragment that masks d1 with 65520, then shifts d1 left by 2, then adds d1 to d0, then loads 1 into d6, then copies 2056 to d5, then calls another routine, then returns.
- `check_flags_and_set_value`: Counts enabled flags at specific offsets in a data structure and sets a global variable to 1 when all four flags are enabled, also writing a fixed value to a memory location.
- `check_flags_and_clear_value`: Counts enabled flags at specific offsets in a data structure and sets a global variable to 0 when all four flags are enabled, also writing a different fixed value to the same memory location.
- `initialize_structure_fields`: Initializes multiple fields of a data structure with specific values including a large word, several words, and a long word, then waits for a bit in a status byte to be set.
- `load_font_data`: Loads font data from three different memory locations into video buffers using a system trap call.
- `render_game_elements_2`: Loads program counter relative addresses into a0 and a1, executes a trap instruction, and calls another routine for rendering game elements.
- `copy_block_data`: Copies block data from one memory location to another through multiple loops, processing 24 rows of 16 words each and then copying 16 additional words.
- `populate_table_entries`: Populates two memory locations with pointers to a data table in a loop, advancing the source pointer by 128 bytes each iteration for 500 entries.
- `load_graphics_data`: Loads graphics data from a memory location into a video buffer using a system trap call.
- `process_sprite_data`: Processes sprite data by reading values from multiple tables and writing them to a structure, performing calculations based on a global variable to determine which table entries to use.
- `update_animation_frame`: Updates animation frame data by decrementing a counter, checking for negative values, and updating sprite positions in a loop until all entries are processed.
- `load_heightmap_data`: Loads heightmap data from a memory location into a video buffer using a system trap call.
- `load_sprite_data`: Loads sprite information from a file into memory locations pointed to by registers, then calls another routine to process the loaded sprite data.
- `process_sprite_data_2`: Reads sprite dimensions and data from a structure, processes pixel values through multiple memory locations, and updates corresponding global variables with computed results.
- `update_bubble_position`: Updates bubble position and velocity based on input parameters, then stores transformed coordinates and properties into a global structure.
- `validate_header`: Checks for a specific magic number at a fixed memory location and continues looping until found, calling another routine during the search process.
- `frag_clr_move_rts_2`: Short code fragment that clears the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `decrement_counter`: Decrements a counter in a structure, updates related fields, and copies data from a table based on calculated offsets when the counter reaches zero.
- `initialize_globals`: Sets several global variables to specific values including a large constant, clears multiple word-sized memory locations, and performs indexed memory reads.
- `update_bubble_state`: Increments a global counter, reads multiple word values from memory addresses, performs conditional calculations based on these values, and calls a routine to handle bubble position updates.
- `normalize_coordinate`: Processes a coordinate value by clearing its upper word, comparing it against a threshold, and calculating normalized results with clamping logic.
- `frag_movea_lea_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `clear_structure_array`: Clears all fields of a structure array by setting long words to zero, word words to zero, and then calls another routine multiple times with different data pointers.
- `frag_moveq_bsr_move_addq_dbra_rts`: Short code fragment that loads 7 into d7, then calls another routine, then copies d0 to the memory at an offset from a0, then adds 4 to a0, then loops back while counting down d7, then returns.
- `frag_tst_bne_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `update_bubble_states`: Updates state variables for bubble objects in a structured loop, handling position adjustments and flag settings based on conditional checks against global values.
- `update_bubble_positions`: Processes 18 bubble structures, checking flags and calling another routine when conditions are met, then advances to the next structure.
- `update_bubble_states_2`: Iterates through four bubble structures, updating their state counters and calling another routine to generate and store bubble data based on conditional checks.
- `manage_bubble_states`: Iterates through 8 bubble structures, updating state counters and calling routines to generate and store bubble data based on conditional checks.
- `frag_lea_move_lsl_adda_andi_add_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to d0, then shifts d0 left by 3, then adds d0 to a1, then copies the memory at an offset from a0 to d0, then masks d0 with 3, then adds d0 to d0, then copies an indexed entry from a1 to the memory at an offset from a0, then returns.
- `check_structure_flags`: Iterates through a structure array checking specific flag bits and returns 1 if any are set, otherwise returns 0 after completing the loop.
- `frag_move_bsr_andi_addi_neg_rts`: Short code fragment that copies 512 to d0, then calls another routine, then masks d0 with 127, then adds 64 to d0, then negates d0, then returns.
- `clear_collision_flags`: Clears a global variable, then processes 18 bubble structures, calling a collision routine when a specific flag is set.
- `calculate_collision`: Performs collision detection calculations by comparing coordinates against thresholds, accessing lookup tables with calculated indices, and setting results in global variables.
- `frag_move_beq_movea_subq_rts_bsr`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then copies d0 to a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was zero, then returns, then copies 1 to the memory at an offset from a0, then calls another routine, then returns.
- `manage_bubble_generation`: Increments a global counter, performs bitwise operations on a pseudo-random value, and calls routines to generate bubble data when the counter reaches zero.
- `update_animation_frame_2`: Updates animation state by checking a flag, calculating table addresses, reading values from tables, and calling another routine to update related data when conditions are met.
- `copy_data_blocks`: Copies data from fixed memory locations to other fixed memory locations by calling another routine multiple times with different source and destination addresses.
- `frag_move_bsr_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then copies the memory at a1 to the memory at an offset from a1, then calls another routine, then returns.
- `copy_buffer_with_check`: Copies data between buffers while checking for a specific magic number, performs byte-by-byte copying when the check passes, and calls another routine after completion.
- `check_collision_bounds`: Clears a global variable and iterates through 64 structures, testing collision boundaries and calling another routine when conditions are met.
- `check_collision`: Tests collision boundaries between two sets of coordinates and updates a global flag when conditions are met.
- `frag_move_sub_bsr_movea_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then subtracts a fixed memory address from d1, then copies the memory at an offset from a0 to d2, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `process_coordinate_data`: Loads four long values from memory locations, performs conditional checks on fields in structures, negates a value, accumulates it with another, and sets a global flag based on the result.
- `frag_add_cmp_ble_move_rts_2`: Short code fragment that adds d1 to d0, then compares d0 with d3, then branches if the comparison was less or equal, then copies d3 to d0, then copies 1 to the memory at an offset from a3, then adds d0 to d2, then copies d0 to the memory at an offset from a3, then copies d2 to the memory at a2, then returns.
- `negate_and_accumulate`: Negates two long integers in registers and adds the second to the first, then checks if the result is non-zero and sets a global variable based on that condition.
- `frag_add_cmp_bge_move_rts_2`: Short code fragment that adds d1 to d0, then compares d0 with d3, then branches if the comparison was greater or equal, then copies d3 to d0, then copies 1 to the memory at an offset from a3, then adds d0 to d2, then copies d0 to the memory at an offset from a3, then copies d2 to the memory at a2, then returns.
- `update_counter_state_2`: Updates a counter value in memory by decrementing it and toggling a bit flag, while also clearing another field in a structure and returning immediately.
- `handle_position_overflow`: Moves data between registers and memory locations, performs arithmetic operations including addition and swapping, checks for negative values, and sets a global variable to a specific value before branching.
- `initialize_bubble_position`: Sets up a global variable to a specific value, performs comparisons with a register's content, and then calls two other routines to handle decrementing and movement operations.
- `validate_bubble_bounds`: Compares coordinates from memory with boundary values, branches to an error handler if conditions are met, clears a field in memory, and updates a counter before calling another initialization routine.
- `frag_move_lea_add_bsr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then loads the address of a fixed memory address into a1, then adds d0 to d0, then copies an indexed entry from a1 to the memory at an offset from a0, then calls frag_move_sub_bsr_movea_rts, then returns.
- `shift_data_sequence`: Shifts data values in a sequence by one position, copying from higher indices to lower indices and calling another routine at the end.
- `validate_bubble_collision`: Compares bubble coordinates with boundary values, clears a collision flag if conditions are met, and calls another routine to process bubble data.
- `frag_movem_lea_movea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `validate_bubble_collision_2`: Compares bubble coordinates with boundary values, clears a collision flag if conditions are met, and calls another routine to process bubble data while storing a value from the bubble structure.
- `frag_movem_lea_movea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `validate_bubble_collision_3`: Compares bubble coordinates with boundary values, clears a collision flag if conditions are met, and calls another routine to process bubble data with different parameters.
- `frag_movem_lea_movea_bsr_rts_3`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 979 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 979 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `update_rendering_state`: Updates timer values, manages rendering flags, and calls multiple routines to handle display updates and state transitions based on comparison results.
- `frag_tst_bne_cmpi_bgt_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 168, then branches if the comparison was greater, then returns.
- `frag_add_cmpi_bge_move_clr_ble_rts`: Short code fragment that adds d0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the comparison was greater or equal, then copies 1 to a fixed memory address, then clears a fixed memory address, then compares a fixed memory address with 164, then branches if the comparison was less or equal, then copies 164 to a fixed memory address, then returns.
- `update_timer`: Manages a timer state by checking and modifying values in global variables, including resetting or incrementing counters based on comparison results.
- `frag_tst_beq_move_bsr_subq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies an address to d0, then calls another routine, then subtracts 2 from a fixed memory address, then clears a fixed memory address, then returns.
- `initialize_bubble_data`: Initializes bubble data structures by copying register values to memory locations, then calls another routine for BCD addition when a condition is met.
- `decrement_bubble_timers`: Decrements timers in 8 bubble structures and calls another routine to update bubble positions when timers are active.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_tst_beq_subq_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 2 from a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `frag_tst_beq_subq_addq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 2 from a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `process_grid_check`: Performs bit testing on a grid structure to determine movement validity and updates position coordinates accordingly based on the test results.
- `check_collision_2`: Tests bits in a tile map to determine if a collision occurs with an object, updating global variables based on the result.
- `update_game_state`: Checks multiple conditions based on global variables and updates a specific global variable with different string pointers depending on the comparison results, then calls another routine before returning.
- `frag_clr_cmpi_bge_addi_move_add_rts`: Short code fragment that clears a fixed memory address, then compares a fixed memory address with an address, then branches if the comparison was greater or equal, then adds 12288 to a fixed memory address, then copies a fixed memory address to d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `manage_bubble_generation_conditions`: Checks multiple hardware register conditions, manages bubble generation state flags, and initializes memory structures for bubble data when specific conditions are met.
- `reset_velocity`: Compares two global variables and if their difference is less than 10, clears two global variables and sets one to a specific value before returning.
- `initialize_game_over_sequence`: Checks game state variables and initializes display elements for game over conditions, manages counter values, calls multiple initialization routines, and updates screen rendering parameters.
- `process_input_sequence`: Processes a byte sequence by reading values from a lookup table, calling another routine with calculated parameters, and incrementing the input pointer.
- `handle_timer_events`: Decrements a timer value and calls multiple routines to update rendering when the timer is active and specific flags are set.
- `calculate_distance`: Performs arithmetic operations on global variables to compute distances, handles negative values by taking absolute values, and stores the results in specific global variables after division and multiplication.
- `update_position`: Updates two global variables with values from other global variables and memory locations, sets a flag to indicate an update occurred, then returns.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine (3 times in a row), then returns.
- `update_bubble_coordinates`: Processes bubble position data by loading coordinates from a table, calling a position update routine, and accumulating transformed values while decrementing a loop counter.
- `frag_move_rts_2`: Short code fragment that copies 65520 to a fixed memory address, then returns.
- `manage_game_state`: Checks game state counters and performs conditional operations including decrementing counters, calling routines to update display elements, and modifying global variables based on specific conditions.
- `frag_lea_moveq_addq_cmpi_bne_move_subq`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d7, then adds 1 to the memory at a0, then compares the memory at a0 with 58, then branches if the last result was not zero, then copies 48 to the memory at a0, then subtracts 1 from a0, then loops back while counting down d7, then returns.
- `handle_game_state_transitions`: Processes game state transitions based on counter values, manages input handling with conditional branches, and updates various global variables during gameplay progression.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 5 into d7, then copies 48 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `check_collision_3`: Performs boundary checks on global variables, reads byte values from memory locations based on calculated offsets, compares these values with specific constants, and updates another global variable when certain conditions are met.
- `render_game_elements`: Copies tile data blocks between memory locations using a helper routine, then performs multiple sprite rendering operations with specific parameters and offsets.
- `frag_move_beq_subi_bsr_addq_bra_rts`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then branches if the last result was zero, then subtracts 32 from d2, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then returns.
- `update_collision_mask`: Updates a collision mask by combining bits from a source pattern with existing data at multiple offsets, using bitwise operations to set or clear specific bit positions.
- `copy_tile_data`: Copies 8 blocks of tile data from one memory location to another, advancing both pointers after each block.
- `copy_sprite_data_2`: Copies 4 blocks of sprite data from a source address to a destination address with specific offsets.
- `copy_frame_data`: Copies 4 blocks of frame data from a source address to a destination address with specific offsets.
- `update_sprite_display`: Clears a global flag when set, then processes sprite data by rotating bits in a long word, extracting nibbles, and calling a rendering routine multiple times.
- `render_frame_data`: Checks a global flag and clears it if set, then calls a rendering routine with specific parameters including a word value from memory and a calculated offset.
- `frag_clr_move_st_bsr_rts`: Short code fragment that clears a fixed memory address, then copies 2 to a fixed memory address, then clears a fixed memory address, then copies 2 to a fixed memory address, then sets a fixed memory address to all ones (2 times in a row), then calls another routine (2 times in a row), then returns.
- `bcd_add_value`: Performs BCD addition on a 32-bit value stored at a fixed memory location, updating the result and setting a status byte.
- `manage_bubble_state`: Decrements a counter in memory and checks if the result has a specific bit set, then calls a position update routine when the condition is met.
- `update_digit_display`: Reads a word value from a global variable, adds 48 to it, then writes the resulting byte to two specific memory locations.
- `frag_cmpi_bne_clr_not_rts`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was not zero, then clears a fixed memory address, then inverts a fixed memory address, then returns.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `write_pattern_data`: Writes different patterns of words to two memory locations based on a global condition, with specific values for each case.
- `validate_collision`: Validates collision between two objects by comparing their coordinates against boundary conditions and sets a flag if valid.
- `process_frame_data`: Calls another routine, then processes a table of addresses by shifting and adding offsets before calling a processing routine multiple times in a loop.
- `convert_word_to_ascii`: Converts a 32-bit word into ASCII representation by rotating bits and mapping nibbles to character codes.
- `sort_values`: Sorts pairs of values in memory using a bubble sort algorithm, swapping elements when they are out of order.
- `copy_and_process`: Copies data from a structure to another location, processes the data through multiple routines, and updates fields in the source structure before returning.
- `update_counter_state`: Updates a counter and state based on comparisons with threshold values, resetting or modifying the counter as needed.
- `frag_move_clr_subq_lea_bsr_rts`: Short code fragment that copies d0 to the memory at an offset from a3, then clears the memory at an offset from a3, then subtracts 3 from the memory at a2, then loads the address of a location in the code into a0, then copies a0 to the memory at a3, then calls another routine, then returns.
- `frag_lea_move_cmp_beq_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to d0, then compares d0 with the memory at a3, then branches if the last result was zero, then copies d0 to the memory at a3, then calls another routine, then returns.
- `frag_move_beq_subq_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then returns.
- `frag_tst_bne_move_addq_clr_bsr_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 99 to the memory at an offset from a2, then adds 4 to the memory at a2, then clears the memory at an offset from a3, then calls another routine, then returns.
- `manage_state_flags`: Compares values at specific memory offsets with constants, updates flags based on comparison results, and calls another routine when conditions are met.
- `increment_and_compare`: Increments a value at an offset from a3, compares it with another value, and resets or updates flags accordingly.
- `frag_move_rts_3`: Short code fragment that copies 2 to the memory at an offset from a3, then returns.
- `handle_game_object_update`: Processes object state by calling routines to update positions, comparing values, updating memory locations, and performing operations on structure fields.
- `update_position_2`: Updates a position value based on velocity and boundary checks, then modifies a related structure's position and velocity values.
- `handle_collision`: Processes collision handling logic by checking flags and updating position values based on velocity and boundary conditions.
- `frag_add_cmp_ble_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with d3, then branches if the comparison was less or equal, then copies d3 to d0, then copies 1 to the memory at an offset from a3, then adds d0 to d2, then copies d0 to the memory at a3, then copies d2 to the memory at a2, then returns.
- `frag_neg_tst_beq_add_bne_move_bra`: Short code fragment that negates d1, then negates d3, then tests the memory at an offset from a3, then branches if the last result was zero, then negates d1, then adds d1 to d0, then branches if the last result was not zero, then copies 3 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_add_cmp_bge_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with d3, then branches if the comparison was greater or equal, then copies d3 to d0, then copies 1 to the memory at an offset from a3, then adds d0 to d2, then copies d0 to the memory at a3, then copies d2 to the memory at a2, then returns.
- `toggle_flag`: Updates a flag value based on comparison with a constant, then clears another flag and modifies the flag value using XOR operation.
- `update_counter_and_check`: Increments a counter in a structure and compares it to another value, clearing the counter and calling other routines when the comparison fails.
- `invert_velocity`: Inverts a velocity value when it equals a boundary condition or its negation, then updates the velocity and a related position value.
- `update_input_state`: Checks a global variable for specific values and updates another global variable based on conditional comparisons, then calls a subroutine to handle input state changes.
- `initialize_globals_and_call_routines`: Clears multiple global variables, sets up hardware registers, calls initialization routines, and performs memory operations to prepare for game execution.
- `process_game_counters`: Compares a counter with specific values and performs conditional decrements, checking against multiple thresholds before returning or calling other routines to update game state.
- `decrement_counter_2`: Decrements a global counter and performs conditional checks, returning early if the counter is within a specific range.
- `update_and_reset_counter`: Increments a global variable by two, checks if it's non-negative, and if so, clears another global variable and sets a third global variable to -1.
- `check_and_process_bubble`: Tests a global variable, decrements it if non-zero, and performs bitwise operations to determine if further processing should occur.
- `process_frame_and_display_data`: Compares memory values with a threshold, initializes display parameters, processes frame data through multiple subroutine calls, and manages animation state variables before returning.
- `process_input`: Processes input character values, updates a buffer with decoded characters, and manages an index counter with boundary conditions.
- `process_frame_data_2`: Calls another routine to initialize frame data, then processes a table of addresses by shifting and adding offsets before calling a processing routine multiple times with different parameters.
- `frag_move_beq_cmp_subi_bsr_addq_bra_rts`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then branches if the last result was zero, then compares d2 with 255, then branches if the last result was zero, then subtracts 32 from d2, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then returns.
- `update_collision_mask_2`: Updates a collision mask at a calculated address using data from a lookup table based on a byte value, performing bitwise operations to combine existing mask data with new values from the table.
- `copy_data_blocks_2`: Copies data in blocks of 39 bytes, repeating this process 4 times for each of 3 iterations, then 192 times for the final iteration.
- `frag_lea_moveq_move_dbra_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 23 into d0, then copies 46 to the memory at a0 (advancing a0), then loops back while counting down d0, then clears a fixed memory address, then returns.
- `frag_movem_lea_movea_bsr_rts_4`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_movem_lea_movea_bsr_rts_5`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `compare_and_copy_strings`: Compares strings at two memory locations and copies data from one location to another when strings match, continuing until a termination condition is met.
- `handle_game_input`: Processes input data including joystick/mouse status, updates game variables based on input conditions, and calls routines to handle frame data and display updates while managing game state flags.
- `swap_game_variables`: Exchanges values between global variables and calls another routine to update display elements when specific conditions are met, performing bitwise operations on a counter variable.
- `load_and_write_signatures`: Loads addresses of data locations into registers and calls a routine to write specific signature values to memory locations pointed to by another register.
- `set_memory_signature`: Calls a system trap and then writes a specific 32-bit signature value to a memory location pointed to by a1.
- `frag_movea_move_dbra_bsr_rts`: Short code fragment that copies a1 to a2, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies a2 to a0, then copies a2 to a1, then calls another routine, then returns.
- `initialize_and_copy_data`: Initializes hardware registers, calls three routines, copies data between memory locations, and sets a global variable to point to another routine.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `write_constants_and_copy_memory_block`: Writes specific constants to CIA registers, saves address values into globals, copies 128 longwords from one memory block to another, and calls additional routines.
- `frag_lea_bset_bclr_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_lea_bset_bclr_rts_2`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then clears bit 3 of the memory at a0, then sets bit 3 of the memory at a0, then returns.
- `process_input_hash`: Calculates a hash value from input bytes and uses it to index into a table, then compares the result with stored data and performs conditional operations based on the comparison.
- `compare_and_copy`: Compares bytes from two memory locations and copies data when they match, updating a counter and handling memory operations based on the comparison result.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to a7, then loads 0 into d1, then jumps to another point in the code.
- `divide_index_and_compare`: Divides a value by eleven and compares the quotient's low word with a stored word in a structure.
- `update_bit_flags`: Sets bit 2 of a memory location, performs bit operations based on word comparisons, and updates multiple global variables with specific byte values before returning.
- `set_and_clear_bits`: Sets bit 1 of the memory location pointed to by a5, decrements a word at offset 2 from a1, sets bit 0 of the same memory location, then clears bit 0 and sets it again before calling another routine and looping back to the beginning.
- `frag_move_cmp_beq`: Short code fragment that copies d6 to the memory at an offset from a4, then compares d1 with the top of the stack, then branches if the last result was zero.
- `frag_move_bra_2`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 84 to the memory at an offset from a3, then copies 64 to the memory at an offset from a3, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_btst_beq_bclr_rts`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 100 to the memory at an offset from a3, then copies 8 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a3, then returns.
- `handle_input_and_call_routines`: Sets bits in memory based on input conditions, calls routines, and clears specific memory locations before returning.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a4, then returns.
- `configure_disk_sync_transfer`: Writes disk DMA control words: it sets a sync word, a buffer pointer taken from a structure, and transfer length words, waiting on a global status bit and a CIA-A status bit along the way.
- `process_data_blocks`: Initializes a word at offset 28 of a structure, copies data from two pointers into registers, performs bitwise operations including AND, OR, and shifts, then compares results with a shifted value and branches based on equality.
- `process_data_blocks_and_compare`: Processes data blocks through multiple operations including XOR, AND, and OR calculations, then compares results with expected values and calls other routines based on the comparison.
- `frag_bsr_subq_bge_moveq_bra`: Short code fragment that calls another routine, then subtracts 1 from the memory at an offset from a4, then branches if the comparison was greater or equal, then loads 2 into d0, then jumps to another point in the code.
- `decode_compressed_data_2`: Decompresses compressed data from a source pointer into a destination buffer, handling bit-level operations and conditional copying based on decoded flags.
- `update_sprite_pointers_2`: Loads addresses from memory locations, makes a system call to trap 3, updates sprite pointer table entries by calculating addresses based on a counter and a global value, then copies data from a structure to effective address.
- `update_sprite_pointers`: Updates sprite pointer table entries by calculating addresses based on a counter and a global value, then copies data from a structure to each table entry.
- `frag_move_clr_rts`: Short code fragment that copies 15 to a fixed memory address, then clears a fixed memory address (4 times in a row), then returns.
- `manage_audio_channel_counters`: Updates audio channel counters, performs conditional operations based on counter comparisons, and manages hardware register states for audio processing.
- `frag_moveq_move_add_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_beq_cmp_lsr_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then copies a location in the code to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_move_andi_lea_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then masks d0 with 15, then loads the address of a location in the code into a0, then adds d0 to d0, then copies the memory at an offset from a2 to d1, then adds d0 to d1, then copies an indexed entry from a0 to d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a2, then returns.
- `frag_moveq_move_sub_cmp_bcc_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then subtracts d0 from the memory at an offset from a2, then copies the memory at an offset from a2 to d0, then compares d0 with 113, then branches if the carry flag is clear, then copies 113 to the memory at an offset from a2, then copies 113 to d0, then copies d0 to the memory at an offset from a1, then returns.
- `adjust_position_and_limit`: Adds a byte value to a word at an offset in a structure, compares the result with a constant, and if the result is greater than or equal to that constant, modifies the word value to a fixed constant.
- `subtract_and_clamp_minimum_2`: Reads a byte from offset 23 of a structure, if it's not zero moves it to offset 27 and clears the original location, then performs conditional arithmetic operations on a word at offset 28 of the structure with values from other offsets.
- `subtract_and_clamp_minimum`: Subtracts a register value from a word at an offset in a structure, and if the result is less than or equal to a value at offset 28 of that structure, sets the value to that minimum and clears the minimum value.
- `calculate_and_update_position`: Loads a byte from a structure, performs bit manipulation on it, uses the result as an index into a lookup table, adds a value from the table to a word at offset 0 of the structure, and updates another byte in the structure.
- `frag_sub_move_lsr_andi_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a1, then copies the memory at an offset from a2 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a2, then returns.
- `frag_moveq_move_cmp_bcs_lsr_add_bmi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then compares d0 with 16, then branches if the carry flag is set, then shifts d0 right by 4, then adds the memory at an offset from a2 to d0, then compares d0 with 64, then branches if the last result was negative, then loads 64 into d0, then jumps to another point in the code.
- `frag_andi_neg_add_bpl_moveq_move_rts`: Short code fragment that masks d0 with 15, then negates d0, then adds the memory at an offset from a2 to d0, then branches if the last result was not negative, then loads 0 into d0, then copies d0 to the memory at an offset from a2, then copies d0 to the memory at an offset from a1, then returns.
- `initialize_and_process`: Clears specific memory words, calculates offsets using a shift operation, processes data through multiple subroutine calls, and sets a hardware status bit before returning.
- `store_and_modify_2`: Loads data from memory locations based on byte values from a3 and a2, stores it to various offsets in a2, then performs conditional operations including comparisons with a global value and updates a counter at offset 26 of the structure.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a2, then jumps to another point in the code.
- `store_and_modify`: Stores a 16-bit value from a register to multiple memory locations with specific offsets, clears a byte at offset 31 of a pointer, performs a bitwise OR operation on a value at offset 8 of another pointer, and copies data from a table to a structure before returning.
- `frag_addq_tst_bne_cmpi_beq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 2, then branches if the last result was zero, then copies 1 to a fixed memory address, then copies a location in the code to a fixed memory address, then returns.
- `setup_audio_registers`: Clears a word at a fixed address, saves registers to the stack, loads data from a table into audio register addresses, restores registers from the stack, and returns.
- `frag_moveq_move_add_jmp_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.

### Bubble Dizzy.adf:bootblock

- `initialize_dma_and_interrupts`: Sets up DMA and interrupt controllers by enabling specific channels and interrupts, configures I/O request structure with command and addresses, then performs a direct I/O operation before copying a block of data from a source to a destination address.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address, then copies 96 to a fixed memory address, then jumps to the address in a2.

### logged disk load from Bubble Dizzy.adf boot-block load

- `clear_memory_and_copy_2`: Disables interrupts and DMA channels by writing specific values to hardware registers, clears memory from address 1536 up to but not including the stack pointer, then copies data from a fixed location to another location using a loop.
- `clear_memory_and_copy`: Clears memory from address 1536 up to but not including the stack pointer, then copies data from a fixed location to another location, and finally executes a routine pointed to by a table.
- `frag_lea_movea_move_subq_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a0 to a1, then copies a1 to a2, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d1, then branches if the last result was not zero, then jumps to the address in a2.
- `initialize_hardware_and_copy_block`: Writes constants to a global and to a CIA-B register, saves two address values into globals and calls several routines.
- `frag_lea_bset_bclr_rts_3`: Short code fragment that loads the address of the memory at an offset from a3 into a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_lea_bset_bclr_rts_4`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then clears bit 3 of the memory at a0, then sets bit 3 of the memory at a0, then returns.
- `compute_hash_and_compare`: Computes a hash value from a sequence of bytes and compares it with entries in a table, updating a global variable when a match is found.
- `compare_and_copy_2`: Compares bytes from two memory locations, increments a pointer on match, and copies data between memory regions based on calculated loop counts.
- `frag_movea_moveq_bra_2`: Short code fragment that copies the memory at an offset from a4 to a7, then loads 0 into d1, then jumps to another point in the code.
- `divide_index_and_compare_2`: Divides a value by eleven and compares the quotient's low word with a stored word in a structure.
- `update_bit_flags_and_compare`: Sets bit 2 of a memory location, performs bit operations on a register value, compares results, and updates flags based on the comparison outcome.
- `set_clear_bits`: Sets bit 1 and decrements a word at an address in a5, then sets bit 0, clears bit 0, sets bit 0 again, and calls another routine before looping back to the beginning.
- `frag_move_cmp_beq_2`: Short code fragment that copies d6 to the memory at an offset from a4, then compares d1 with the top of the stack, then branches if the last result was zero.
- `frag_move_bra_3`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 84 to the memory at an offset from a3, then copies 64 to the memory at an offset from a3, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_hardware_registers`: Writes specific byte values to memory locations offset from register a3, then tests a bit in one location and clears another bit if the test condition is met, before returning.
- `initialize_hardware_2`: Initializes hardware by setting bit 1 of a memory location, testing a bit in CIAA_PRA, and conditionally setting or clearing bits based on that test result.
- `frag_bsr_clr_rts_2`: Short code fragment that calls another routine, then clears the memory at an offset from a4, then returns.
- `configure_disk_sync_transfer_2`: Writes disk DMA control words: it sets a sync word, a buffer pointer taken from a structure, and transfer length words, waiting on a global status bit and a CIA-A status bit along the way.
- `process_data_blocks_2`: Processes data blocks through multiple arithmetic operations including XOR, AND, and OR operations on word-sized values from two memory regions, then compares results with a shifted value.
- `perform_data_processing`: Processes data through multiple arithmetic operations including XOR, AND, and OR operations on word-sized values from two memory regions, then compares results and may call another routine based on the comparison outcome.
- `frag_bsr_subq_bge_moveq_bra_2`: Short code fragment that calls another routine, then subtracts 1 from the memory at an offset from a4, then branches if the comparison was greater or equal, then loads 2 into d0, then jumps to another point in the code.

### Bubble Dizzy.adf:VC#unpacked

- `fill_memory_pattern`: Fills a memory region with sequential word patterns by incrementing values and copying them to consecutive memory locations, while also performing arithmetic operations on data from registers and memory.
