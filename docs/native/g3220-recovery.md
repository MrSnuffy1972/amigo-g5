# Game 3220 (count duckula 2 (1992)(alternative software)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03220). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 19 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 232 of 232 named (0 author symbols), 232 of 232 described (87 by rule, 135 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 697 of 697 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 108399 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5534 of 5535 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 177572 |
| code | 20590 |
| data | 146970 |
| padding | 5076 |
| unused | 550912 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 687 | 14 |
| stack | 2 | 154 | 2 |
| endcli | 2 | 208 | 2 |
| echo | 2 | 117 | 2 |
| Loader | 1 | 28 | 1 |
| Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:DuckII | 1 | 4711 | 210 |
| Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:bootblock | 1 | 10 | 1 |
| Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:DS.BIN (raw code file, load address unknown) | 1 | 0 | 0 |
| Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:DPIC2.BIN (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- reference crashes at an address (OSHLE RUNAWAY: PC reached an address after an address (op 4E75) A7=an address (A7)=an address, slid to exec.library -an address): 542 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- count duckula 2 (1992)(alternative software)[cr qtx]/Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:DS.BIN: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- count duckula 2 (1992)(alternative software)[cr qtx]/Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:DPIC2.BIN: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 displacement+displacement
- 2 never-loaded region(s), 108399 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `synchronize_access` (DuckII): Synchronizes access to shared resources by calling system permit and forbid routines, then waits for a specific hardware bit to clear. Kind: disk hardware check. Pass path: The routine waits for a bit in CIAB_PRB to be set (specifically bit 7), then calls u5__sub_0954(). If the check passes, execution continues normally through u5__sub_0954(), which likely loads or verifies data from disk. The use of exec_Perm.

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_sprite_data_3`: Writes multiple values to a structure at an offset, updates sprite frame data using a table indexed by a counter, and performs conditional operations based on a global variable's value.
- `update_sprite_frame`: Reads a byte from a table using a counter as index, stores it in a structure, then updates sprite data and performs conditional operations based on counters and memory values.
- `update_sprite_data_2`: Writes sprite attributes and clears certain data fields in a structure, then performs conditional updates based on counters and memory value.
- `update_sprite_data`: Writes sprite attributes and clears certain data fields in a structure, then performs conditional updates based on counters and memory values before returning.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `load_sprite_data`: Loads sprite-related data from a structure into memory locations, initializes multiple fields with values from registers, and performs conditional operations based on data checks.
- `initialize_sprite_data_2`: Initializes sprite-related data by setting multiple memory locations with values from registers and performing several conditional operations.
- `initialize_sprite_data`: Initializes sprite-related data by setting multiple memory locations with values from registers and performing several conditional operations based on structure offsets before jumping to another routine.
- `check_and_modify_flag`: Tests a bit in a global variable, toggles another bit in a different global variable, loads a constant into a register, performs a conditional branch based on the value, and then updates a pointer in a global variable before branching to another location.
- `update_game_state`: Processes game data by loading values from memory tables based on an index, storing results in local variables, and performing conditional operations including array element updates and bit manipulations.

### stack

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### endcli

- `find_max_and_prepare_buffer_3`: Walks a linked list to find the maximum value in a field, writes a header with that value, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### echo

- `find_max_and_prepare_buffer_4`: Walks a linked list to find the maximum value, writes a header with that value, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Loader

- `initialize_system`: Initializes system resources by opening and closing a library, setting up a global variable with a fixed value, and configuring interrupt servers.

### Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:DuckII

- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `setup_display_memory`: Allocates multiple memory blocks for display-related data using a system library call, stores pointers to these allocations in global variables, and configures video registers including DMA control and coprocessor settings before returning.
- `setup_interrupt_servers`: Configures two interrupt servers with different parameters by setting up memory addresses, interrupt vectors, and control bytes for each server.
- `load_and_process_data`: Loads data from global variables, passes it to another routine for processing, and then copies a block of memory from one location to another using a loop with a counter.
- `calculate_and_store_values`: Performs arithmetic operations on input values and stores the results in a structured memory layout with both word and swap operations.
- `configure_video_registers`: Sets up various video display registers including bitplane control, display window coordinates, and DMA configuration for graphics rendering.
- `copy_dma_data_with_wait`: Waits for a specific vertical blank condition, then copies register values to a memory location and updates a global counter before returning.
- `copy_dma_data_with_delay`: Waits for a specific vertical blank condition, then copies register values to a memory location and sets a delay counter before returning.
- `copy_and_transform_pixel_data`: Copies pixel data between memory locations, processes word values with conditional logic, and updates color registers while performing bit manipulation operations.
- `process_pixel_data`: Processes pixel data by performing bit shifting operations on input values and combining results into a single output value with conditional clearing.
- `frag_bsr_lea_moveq_move_dbra_bra`: Short code fragment that calls another routine, then loads the address of a location in the code into a4, then loads the address of a fixed memory address into a0, then loads 7 into d0, then copies the memory at a4 (advancing a4) to the memory at a0 (advancing a0), then loops back while counting down d0, then loads 1 into d4, then jumps to another point in the code.
- `process_color_data`: Reads 16 words from a pointer, rotates and masks bits to index a lookup table, combines results into bytes, and stores 16 words to another location.
- `set_color_bits`: Sets bits 0-2 of a byte in d3 and copies a word from memory at offset 3343 of a3 to d4, then loads an address from pc offset 1560 into a4.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a4, then jumps to another point in the code.
- `update_color_registers`: Calculates an address offset based on a global variable, calls two routines for processing, and then copies data between memory locations and color registers using a loop with a counter.
- `frag_movem_lea_move_cmp_beq_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then compares d0 with the memory at a0, then branches if the last result was zero, then restores saved registers from the stack, then returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_moveq_movea_bsr_move_beq`: Short code fragment that loads 255 into d1, then loads 0 into d2, then copies the memory at an offset from a6 to a5, then calls another routine, then copies the memory at an offset from a6 to a5, then calls another routine, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to a5.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a5, then loads 4 into d0, then copies d1 to the memory at a5, then copies d1 to the memory at an offset from a5 (2 times in a row), then copies d2 to the memory at an offset from a5, then loads the address of the memory at an offset from a5 into a5, then loops back while counting down d0, then returns.
- `frag_movea_bsr_move_beq_bra`: Short code fragment that copies the memory at an offset from a6 to a5, then calls another routine, then copies the memory at an offset from a6 to a5, then calls another routine, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to a5, then calls another routine, then jumps to another point in the code.
- `copy_screen_data`: Copies screen data from a source buffer to multiple destination locations using indexed addressing and loop counters for 40 rows of data.
- `frag_bsr_move_mulu_add_bra`: Short code fragment that calls another routine (2 times in a row), then copies 2560 to d0, then copies the memory at an offset from a6 to d1, then multiplies d1 by 1280 (unsigned), then adds d1 to d0, then copies 6400 to d1, then jumps to another point in the code.
- `frag_move_mulu_add_bra`: Short code fragment that copies 10240 to d0, then copies the memory at an offset from a6 to d1, then multiplies d1 by 1280 (unsigned), then adds d1 to d0, then copies 6408 to d1, then jumps to another point in the code.
- `calculate_screen_addresses`: Performs arithmetic operations to calculate screen addresses, loads values from global variables, and calls routines to copy screen data with offset calculations.
- `copy_screen_data_with_offset`: Copies screen data with offset calculations, using input parameters to adjust source and destination addresses while processing 40 rows of data.
- `initialize_graphics`: Saves all registers on the stack, sets a word value in memory at offset 3484 of a6 to 56797, loads a word from memory at offset 3586 of a6 into d0, masks it with 255, calls another routine, loads an address from pc offset 2024 into a5, copies a byte from memory at offset 4 of a0 to memory at offset 2 of a5, calls another routine, then restores all registers from the stack.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_move_bsr_lea_addq_bra`: Short code fragment that copies 56797 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then calls another routine, then loads the address of a location in the code into a5, then adds 2 to a0, then copies the memory at a0 (advancing a0) to the memory at an offset from a5 (3 times in a row), then jumps to another point in the code.
- `frag_lea_move_movea_bsr_beq`: Short code fragment that loads the address of a fixed memory address into a0, then copies 6440 to d0, then copies the memory at an offset from a6 to a1, then calls another routine, then copies the memory at an offset from a6 to a1, then calls another routine, then copies the memory at an offset from a6 to d1, then branches if the last result was zero, then copies d1 to a1.
- `configure_dma_and_wait`: Configures DMA settings and waits for specific conditions before updating memory locations, repeating this process multiple times with different values.
- `clear_and_wait`: Clears two 16-bit values in global variables and waits for a character input, looping until the input is received.
- `frag_bsr_btst_beq_tst_bmi_moveq_rts`: Short code fragment that calls another routine, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was negative, then loads 0 into d0, then returns, then loads 255 into d0, then returns.
- `frag_bsr_btst_beq_move_rts`: Short code fragment that calls another routine, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then copies a location in the code to d0, then branches if the last result was zero, then returns.
- `read_joystick_input`: Reads joystick and mouse input from hardware registers, processes button states, and stores the combined input byte in a global variable.
- `process_bitwise_operations`: Processes data through bitwise OR operations on arrays of words, storing results back to memory locations.
- `frag_movem_moveq_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then loads 90 into d0, then calls another routine, then loads 120 into d0, then calls another routine, then loops back while counting down d4, then restores saved registers from the stack, then returns.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `manage_file_operations`: Manages file I/O operations including opening, reading, and closing files, with error checking and blitter management.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `frag_movem_addq_move_lea_jsr_rts`: Short code fragment that saves registers on the stack, then adds 1 to the memory at a1 (advancing a1), then copies 32 to a fixed memory address, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then calls another routine, then restores saved registers from the stack, then returns.
- `synchronize_access`: Synchronizes access to shared resources by calling system permit and forbid routines, then waits for a specific hardware bit to clear.
- `frag_moveq_move_not_lsr_bcc_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then inverts d0, then shifts d0 right by 1, then branches if the carry flag is clear, then loads 0 into d0, then copies a location in the code to the memory at a1, then loads 0 into d0, then returns.
- `frag_movea_lea_move_rts`: Short code fragment that copies the memory at an offset from a6 to a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to the memory at an offset from a6, then returns.
- `frag_movea_lea_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to the memory at an offset from a6, then returns.
- `frag_bsr_tst_bpl_rts`: Short code fragment that calls another routine, then tests the memory at a5, then branches if the last result was not negative, then returns.
- `process_bitmapped_data_2`: Saves and restores registers, loads addresses from global variables, calls a routine to process bitmapped data, and manages stack operations for function calls.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies a0 to a4, then loads 255 into d5, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.l) and then falls through into the code that follows, with no return of its own.
- `process_bitmapped_data`: Processes bitmapped data through multiple operations including shifting, masking, and bitwise OR operations on memory locations.
- `update_animation_frame`: Updates an animation frame counter and resets it when reaching a limit, while also managing related position and boundary data.
- `copy_memory_blocks_2`: Copies data between multiple memory locations in a loop structure, copying 20 rows of 20 words each from one location to four different destinations with specific offsets.
- `calculate_position_offsets`: Calculates position offsets based on input values, performs comparisons and arithmetic operations, and updates flags in a structure with conditional logic.
- `initialize_display_dma`: Initializes DMA display settings by setting register values, calling multiple routines, and managing a counter that controls loop execution until certain conditions are met.
- `update_dma_registers`: Copies data between memory locations using a loop that processes 2000 longwords, then calls multiple routines with different register values and addresses, decrements a counter at offset 3632 of a6, and handles conditional execution based on the counter value.
- `read_joystick_input_loop`: Reads joystick input from hardware registers, processes button states, and loops until a specific condition is met while calling routines to handle input processing.
- `toggle_and_display`: Toggles a global variable's value and updates a text display buffer with either 'EASY' or 'HARD' based on the variable's state, then performs character rendering operations.
- `validate_string_sequence`: Validates a string sequence against specific criteria and sets a flag in a global variable when conditions are met.
- `copy_memory_blocks`: Copies memory blocks from one location to another using multiple move operations with different offsets and loop counts.
- `transform_byte_data`: Transforms byte data by looking up values in a table based on input bytes and copying transformed data to output locations.
- `map_input_to_memory`: Maps input data to memory locations using multiplication and addition operations, storing calculated addresses in a destination array.
- `setup_blitter_registers`: Configures blitter hardware registers with specific values, performs a nested loop structure to process data, and updates DMA control registers before returning.
- `update_position_loop`: Updates position data in a structure through multiple iterations, modifying values at offsets 80, 84, and 88, while checking a status bit and adjusting pointers and counters accordingly.
- `rotate_and_update_coordinates`: Rotates word values in global variables and updates coordinate data through bit manipulation, then performs memory operations based on calculated values.
- `update_coordinates`: Updates coordinate values using multiplication and addition operations, then performs bit manipulation on memory locations based on calculated offsets.
- `setup_dma_transfer`: Configures DMA transfer parameters including buffer addresses and control registers, waits for hardware readiness, and executes multiple transfer operations.
- `set_and_copy_byte`: Sets a bit in a global variable and copies bytes between memory locations pointed to by a0, using d0 as temporary storage.
- `frag_ori_move`: Short code fragment that merges 40 into d0 (2 times in a row), then copies d0 to d0, then copies the memory just below a0 (moving a0 down) to the memory just below a0 (moving a0 down), then copies d0 to d0, then copies the memory just below a0 (moving a0 down) to the memory at a0.
- `frag_ori`: Short code fragment that merges 40 into d0 (4 times in a row).
- `frag_movea_movem_lea_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then saves registers on the stack, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_movea_movem_lea_bra_2`: Short code fragment that copies the memory at an offset from a6 to a0, then saves registers on the stack, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `initialize_entity_data`: Sets up entity data structure with calculated positions and copies byte values from input buffer to output locations while updating counters and flags.
- `frag_movea_st_lea_tst_bpl_rts`: Short code fragment that copies a6 to a0, then sets the memory at a0 to all ones, then sets the memory at an offset from a0 to all ones, then loads the address of the memory at an offset from a0 into a0, then tests the memory at an offset from a0, then branches if the last result was not negative, then returns.
- `process_data_chunk`: Loads data from a table based on index calculations, copies bytes to another location, and applies conditional negation to the result.
- `frag_addi_cmp_blt_subi_rts`: Short code fragment that adds 160 to d0, then compares d0 with 32000, then branches if the comparison was less, then subtracts 31992 from d0, then compares d0 with 160, then branches if the comparison was less, then subtracts 158 from d0, then returns.
- `copy_byte_pairs`: Copies pairs of bytes from source to destination memory locations based on index calculations and conditional negation logic, updating loop counters and indices.
- `copy_display_data`: Copies display-related data from a source structure to a global buffer, including dimensions and a data table, then transfers the next 32 bytes from the source to another global location.
- `frag_move_rts_2`: Short code fragment that copies d0 to the memory at an offset from a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then returns.
- `lookup_value_with_offset`: Calculates an index using arithmetic operations on input values, performs a lookup in a global table, and returns the value or a modified version based on conditions.
- `lookup_with_fallback`: Calculates an index from input parameters, performs a primary lookup in a global table, and falls back to alternative indices if the first lookup fails.
- `calculate_and_lookup`: Computes an index using arithmetic operations on input values, performs a lookup in a global table, and returns the value or a fallback based on conditions.
- `lookup_with_alternative_calculation`: Calculates an index using arithmetic operations on input values, performs a lookup in a global table, and returns the value or a fallback based on conditions.
- `decode_table_values`: Performs division operations using values from a table, uses quotients to index into another table, and stores results in memory locations.
- `initialize_game_state`: Calls several subroutines in sequence, sets a specific flag in memory, and performs conditional execution based on branch conditions.
- `update_game_counters`: Updates multiple counter values in a structure based on comparison results with threshold values, performs conditional assignments and calls another routine when conditions are met.
- `update_counters_and_branch`: Updates multiple counter values in a structure, compares one of them against a threshold, and branches to another routine when the condition is met.
- `initialize_dma_registers`: Initializes DMA register values by clearing a block of memory, then copying specific data to DMA control registers based on conditional states, while managing a vertical blank wait loop and updating global counters.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_position_data`: Copies position-related data from a source table to a destination structure, incrementing coordinates by 4096 units in two fields while processing eight entries.
- `load_and_process_data_2`: Loads data from various memory locations using address calculations, processes file operations including reading and copying data blocks, and manages DMA transfers.
- `update_color_registers_2`: Updates color register values from a table using data from a global variable, then branches to another routine.
- `check_input_timeout`: Checks joystick and mouse input conditions against timeout values, decrements a global counter, and returns different values based on input state and counter status.
- `copy_block_data`: Transfers 15-word blocks of data between memory locations, advancing both source and destination pointers through a nested loop structure that processes 19 rows of 16 elements each.
- `frag_lsl_add_movem_rts`: Short code fragment that shifts d0 left by 5, then shifts d1 left by 5, then adds the memory at an offset from a6 to d0, then adds the memory at an offset from a6 to d1, then copies several registers to or from memory, then returns.
- `calculate_collision_bounds`: Processes collision boundary calculations for game objects, storing computed coordinates in a structured format while skipping entries based on specific condition checks.
- `frag_bsr_movea_tst_bmi_bne_beq_subq_bra`: Short code fragment that calls another routine, then copies a6 to a0, then tests the memory at a0, then branches if the last result was negative, then tests the memory at an offset from a6, then branches if the last result was not zero, then tests the memory at an offset from a6, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `process_object_checks`: Iterates through object data structures, checking conditions at specific offsets and calling another routine when conditions are met.
- `check_collision`: Tests if two game objects overlap by comparing their coordinates against boundary values from global structures, and updates game state flags and counters when a collision occurs.
- `update_duckula_state`: Updates the Duckula game state by setting a bit in a global variable based on a value from another global, increments a counter, and modifies color registers when a condition is met.
- `check_timer_condition`: Compares a byte value at offset 21 of a1 with 146, branches if not equal, stores d0 to stack, loads 12 into d0, calls another routine, restores d0 from stack, checks a word value at offset 3572 of a6, branches if zero, increments the value at offset 3572 of a6, and sets bytes in memory locations.
- `frag_move_moveq_bsr_tst_bne_cmpi_bra`: Short code fragment that copies d0 to the stack, then loads 11 into d0, then calls another routine, then copies the top of the stack to d0, then tests the memory at an offset from a0, then branches if the last result was not zero, then compares the memory at an offset from a6 with 0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_subq_bne_movea_bra`: Short code fragment that calls another routine, then subtracts 1 from the memory at an offset from a1, then branches if the last result was not zero, then copies a1 to a2, then calls another routine, then jumps to another point in the code.
- `update_duckula_timer`: Decrements two countdown timers in object structures and increments a global counter when either timer reaches zero.
- `update_object_state`: Manages object state transitions and updates position data, performing conditional operations based on object flags and executing subroutines to modify movement parameters.
- `frag_move_lsl_lsr_sub_subq_moveq_bra`: Short code fragment that copies d1 to d0, then shifts d0 left by 4, then shifts d0 right by 2, then copies d0 to the memory at an offset from a2, then copies 4256 to the memory at an offset from a2, then subtracts d1 from the memory at an offset from a2, then subtracts 1 from d1, then copies d1 to the memory at an offset from a2, then loads 1 into d0, then jumps to another point in the code.
- `update_position_bounds`: Checks object position against boundary limits and updates coordinates when within range, with conditional jumps based on comparison results.
- `frag_move_mulu_addi_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then multiplies d0 by 1509 (unsigned), then adds 41 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `frag_move_mulu_addi_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then multiplies d0 by 1509 (unsigned), then adds 41 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `update_counter`: Updates a word value at offset 3434 of a6 by multiplying it with 1509, then adding 41 to the result.
- `initialize_audio_system`: Saves all registers to stack, calls audio initialization routines, sets up multiple audio channels, and restores registers before returning.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movem_moveq_jsr_rts`: Short code fragment that copies 1 to a fixed memory address, then saves registers on the stack, then loads 1 into d0, then calls another routine (3 times in a row), then restores saved registers from the stack, then returns.
- `frag_movem_bsr_moveq_clr_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then loads 1 into d0, then clears a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_render_state`: Sets specific bit patterns in multiple global variables, updates a counter with multiplication and addition, and conditionally calls routines based on a zero comparison.
- `setup_entity_data`: Initializes entity data structure with calculated positions, copies byte values from input buffer to output locations while updating counters, and handles conditional logic based on a global variable value.
- `initialize_system_state`: Sets up system flags and registers, calls several initialization routines, manages DMA synchronization, and performs conditional execution based on bit tests and counter values.
- `toggle_and_update_flags`: Toggles a global boolean flag at offset 3625, increments and masks counters at offsets 3626 and 3627, then calls multiple routines based on conditional checks involving global variables and flags.
- `frag_move_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_timer`: Decrements a timer value at offset 30 of a structure and performs conditional operations based on the result, updating position coordinates and calling another routine to process collision detection.
- `process_object_collision`: Processes object collision detection by calculating offsets and performing lookups in a global table based on object coordinates and velocity.
- `load_and_process_input`: Loads a word value from a global table into a register, stores a fixed word value into memory, loads an address from another table into a register, calls a routine, processes bytes from a buffer until a specific value or zero is encountered, then restores the loaded word value to memory and returns.
- `process_input_byte`: Reads a byte from a global location, clears that location, and performs conditional operations based on the byte value.
- `update_movement_flags`: Checks bits in a register and updates word values at specific offsets in memory based on the bit states, then returns.
- `frag_addq_cmpi_bne_clr_move_lsr_add_rts`: Short code fragment that adds 1 to the memory at an offset from a6, then compares the memory at an offset from a6 with 12, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then shifts d0 right by 1, then adds the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then returns.
- `set_flag_and_modify`: Checks conditions involving memory values and sets a bit in memory at offset 3617 of a6, then modifies several memory locations with specific values.
- `process_object_movement`: Updates object movement coordinates based on input flags and boundary conditions, clearing velocity values when limits are exceeded.
- `calculate_movement_parameters`: Computes movement-related values for game elements, storing results in memory locations while applying conditional logic based on input parameters and performing bit manipulation operations.
- `initialize_audio_channels_2`: Saves all registers on the stack, clears multiple memory locations, handles conditional logic based on global variable values, calls another routine when conditions are met, and manages audio channel initialization.
- `validate_entity_count`: Stores a word value from stack, loads a word from memory at offset 13704 of a6 into d0, compares it with 8, branches if less or equal, sets the value at offset 1136 of a6 to 8, and restores the stored value.
- `validate_object_flags`: Checks object flag conditions in a loop, advancing through memory entries until reaching a specific limit or encountering a negative flag value.
- `frag_moveq_lea_tst_bmi_addq_cmp_bne_rts`: Short code fragment that loads 18 into d7, then loads the address of the memory at an offset from a6 into a2, then tests the memory at a2, then branches if the last result was negative, then loads the address of the memory at an offset from a2 into a2, then adds 1 to d7, then compares d7 with 29, then branches if the last result was not zero, then loads 255 into d7, then returns.
- `tiny_tst_rts`: Small routine of 2 instructions that tests d7, then returns.
- `initialize_object_data`: Initializes object data structures by setting flags and clearing numerical values across multiple entries in a sequential memory layout.
- `initialize_object_fields`: Sets multiple word values in memory locations, loads a word from memory at offset 13378 of a6 into d0, calculates a value based on d0 and stores it in memory at offset 4 of a6, clears several memory locations, and calls multiple routines.
- `update_byte_fields`: Updates byte fields in a structure with computed values derived from bit shifting operations, performing conditional updates based on comparison results.
- `frag_move_lsl_cmp_beq_add_lsr_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 8, then copies the memory at an offset from a5 to d0, then compares d0 with 65535, then branches if the last result was zero, then adds a location in the code to d0, then copies d0 to the memory at an offset from a5, then shifts d0 right by 8, then copies d0 to the memory at an offset from a5, then returns.
- `process_coordinate_update_2`: Updates coordinate fields in a structure with computed values derived from bit shifting operations, performing conditional updates based on comparison results.
- `process_coordinate_update`: Processes coordinate calculations by combining input values with lookup table data, updating position fields and applying conditional modifications to movement parameters.
- `frag_move_add_lsl_lea_adda_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then copies a location in the code to d1, then shifts d1 left by 8, then copies a location in the code to d1, then loads the address of a location in the code into a5, then adds d1 to a5, then returns.
- `frag_move_add_lsl_lea_adda_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then copies a location in the code to d1, then shifts d1 left by 8, then copies a location in the code to d1, then loads the address of a location in the code into a5, then adds d1 to a5, then returns.
- `update_byte_fields_2`: Copies byte values between structure fields, performs bit testing and clearing operations, and updates field values based on conditional logic.
- `update_entity_position`: Updates entity position coordinates based on movement flags and boundary checks, then stores computed values in a structure.
- `frag_lea_move_mulu_adda_rts`: Short code fragment that loads the address of a location in the code into a1, then copies d6 to d1, then multiplies d1 by 40 (unsigned), then adds d1 to a1, then adds d5 to a1, then copies 1 to the memory at a1 (advancing a1) (4 times in a row), then returns.
- `update_two_byte_fields`: Updates two consecutive byte fields in a structure with computed values derived from bit manipulation operations and lookup table additions.
- `frag_move_andi_add_jmp_rts_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies d0 to the memory at an offset from a6, then masks d0 with 3, then adds d0 to d0, then copies d0 to the memory at an offset from a6, then copies a location in the code to d2, then jumps to another point in the code, then returns, then jumps to another point in the code.
- `load_animation_data`: Loads animation data from a table using an index offset and stores the result in a structure field, then jumps to the address indicated by that data.
- `dispatch_animation_action`: Reads a word from a table using an index from a structure field, then jumps to the address indicated by the table entry.
- `handle_entity_movement`: Manages entity movement patterns by updating position coordinates, handling counter decrements, and performing conditional operations based on comparison results.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a6 to d1, then copies a location in the code to d1, then jumps to another point in the code.
- `check_entity_conditions`: Tests two byte values in a structure and calls another routine when both are zero, then advances through a table of structures with a counter.
- `process_entity_state`: Reads a byte value from a structure and uses it as an index to jump to different code paths through two lookup tables.
- `validate_entity_sequence`: Iterates through a sequence of values, compares them with a target, updates counters when matches are found, and sets flags based on sequence length.
- `update_object_parameters`: Compares a word value at offset 26 of a structure with 100, and if equal, calls another routine.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `set_movement_parameters`: Copies data from one structure to another, sets a byte value, calls a routine twice with different parameters, and updates fields in the target structure based on the results.
- `check_entity_condition`: Tests a global word value against a constant, performs bitwise operations on a register, and checks a memory location before updating entity properties.
- `update_counter_state`: Checks conditions based on global variables and structure fields, decrements a counter, and updates other structure fields accordingly.
- `initialize_entity_group`: Initializes a group of entity structures with predefined values including coordinates, flags, and counters.
- `dispatch_action`: Loads a word from a table using an index from a structure field, then jumps to the address indicated by the table entry.
- `copy_and_modify_entity_data`: Copies entity data from one structure to another while modifying specific fields such as position coordinates and flags.
- `decrement_and_check`: Loads a byte from memory, decrements it, and returns different values based on whether the result is zero or not.
- `frag_moveq_lea_bra`: Short code fragment that loads 3 into d6, then loads the address of a location in the code into a3, then jumps to another point in the code.
- `frag_rts_bsr_beq_bmi_bra`: Short code fragment that returns, then calls another routine, then branches if the last result was zero, then branches if the last result was negative, then jumps to another point in the code, then returns.
- `handle_collision_response`: Processes collision detection by comparing values from multiple sources, updates flags and counters in a structure, and modifies velocity components based on comparison results.
- `validate_array_elements`: Iterates through an array of elements, checking each element's sign, and returns a specific value when all elements are positive or when a limit is reached.
- `update_velocity`: Updates velocity values based on comparisons between structure fields and global variables, with conditional negation of the velocity value.
- `initialize_audio_parameters`: Clears a structure field, copies a global value to another field, compares values, and updates fields based on comparison results.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a1, then returns.
- `adjust_velocity_components`: Compares coordinate differences with thresholds, modifies velocity components based on comparison results, and sets specific values in structure fields depending on conditions.
- `configure_audio_dma_channels`: Sets up audio DMA channels by writing data to hardware registers, copying global values to multiple locations, and clearing a control flag after processing each channel.
- `initialize_audio_channels`: Initializes audio channels by setting up register values for different channels, calling initialization routines with specific parameters, and restoring registers from the stack.
- `reset_audio_system`: Resets audio system registers by writing zero values to various hardware registers, clears multiple global variables, and sets up initial audio channel configurations.
- `update_sprite_data_3`: Updates sprite-related data by copying values from a lookup table based on an index, clears a buffer of 204 words, and sets multiple global variables to specific values.
- `process_audio_flags`: Checks multiple global variables for zero or non-zero values and branches to different code paths based on these conditions, calling other routines in some cases.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then jumps to another point in the code.
- `frag_move_add_lea_adda_clr_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then loads the address of a fixed memory address into a1, then adds d0 to a1, then copies the memory at a1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 1 to d5, then copies 33281 to d1, then jumps to another point in the code.
- `update_audio_channel_0`: Manages audio DMA channel 0 operations by updating hardware registers and processing audio data based on global state variables, including handling volume changes and period updates.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then jumps to another point in the code.
- `frag_move_add_lea_adda_clr_rts_2`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then loads the address of a fixed memory address into a1, then adds d0 to a1, then copies the memory at a1 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_lea_move_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 2 to d5, then copies 33282 to d1, then jumps to another point in the code.
- `update_audio_channel_1`: Manages audio DMA channel 1 operations by updating hardware registers and processing audio data based on global state variables, including handling volume changes and periodic updates.
- `frag_lea_move_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then jumps to another point in the code.
- `clear_table_entry`: Stores a value from a table indexed by a global variable into another global variable, then clears two global variables.
- `frag_lea_move_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 4 to d5, then copies 33284 to d1, then jumps to another point in the code.
- `update_audio_dma`: Manages audio DMA channel 2 operations by updating hardware registers and processing audio data based on global state variables.
- `frag_lea_move_bra_7`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 0 to d5, then jumps to another point in the code.
- `clear_table_entry_2`: Stores a value from a table indexed by a global variable into another global variable, then clears two global variables.
- `frag_lea_move_bra_8`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then copies 8 to d5, then copies 33288 to d1, then jumps to another point in the code.
- `process_dma_channel_2`: Manages DMA channel operations by updating structure fields, writing to hardware registers, and performing conditional calculations based on state variables.
- `process_dma_channel`: Processes DMA channel operations by updating structure fields, writing to hardware registers, and performing conditional calculations based on comparison results.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_movea_bra`: Short code fragment that copies the memory at a1 to a1, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `process_dma_channel_2_2`: Reads data from a structure through a pointer, writes word and longword values to memory locations at specific offsets, and branches to another location based on conditions.
- `frag_movea_cmpi_beq_addq_bra`: Short code fragment that copies the memory at an offset from a0 to a1, then compares the memory at a1 with 0, then branches if the last result was zero, then adds 4 to the memory at an offset from a0, then copies the memory at a1 to a1, then jumps to another point in the code.
- `frag_movea_move_bra`: Short code fragment that copies the memory at a1 (advancing a1) to a4, then copies the memory at a4 (advancing a4) to the memory at an offset from a0, then copies a4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 1 to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0 (3 times in a row), then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_beq`: Short code fragment that compares the memory at a0 with 6, then branches if the last result was zero, then compares the memory at a0 with 5, then branches if the last result was zero, then compares the memory at a0 with 7, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies d5 to a fixed memory address, then copies 1 to a fixed memory address, then copies 0 to the memory at an offset from a2, then copies 0 to a fixed memory address, then returns.
- `reset_audio_dma_state`: Writes a word from d5 to a hardware register, writes a constant to another hardware register, writes zero to an offset of 8 in a structure in a2, and clears a global variable while enabling DMA.
- `reset_audio_dma_state_v2`: Writes a word from d5 to a hardware register, writes a constant to another hardware register, writes zero to an offset of 8 in a structure in a2, and clears a global variable while modifying audio and DMA registers.
- `reset_audio_dma_state_v3`: Writes a word from d5 to a hardware register, writes a constant to another hardware register, writes zero to an offset of 8 in a structure in a2, and clears a global flag while modifying audio and DMA registers.
- `frag_move_bra_addq_movea`: Short code fragment that copies 1 to the memory at an offset from a0, then jumps to another point in the code, then adds 4 to a1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies the memory at an offset from a0 to a1, then adds 4 to the memory at an offset from a0, then copies the memory at a1 to a1, then jumps to another point in the code.

### Count Duckula 2 (1992)(Alternative Software)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
