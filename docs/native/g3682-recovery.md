# Game 3682 (flying shark (1988)(firebird)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03682). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (923376 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 43 raw-word lines |
| Functions named and described | pass, 431 of 431 named (0 author symbols), 431 of 431 described (187 by rule, 244 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3448 of 3448 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 24576 bytes, 160 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10839 of 10861 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 43012 |
| data | 784083 |
| padding | 25 |
| unused | 96256 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Flying Shark (1988)(Firebird).adf:bootblock | 1 | 65 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 312 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5085 | 258 |
| Flying Shark (1988)(Firebird).adf bytes 793600-818176 (code never loaded by a reference run) | 1 | 5399 | 160 |

## Cases handled

- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: custom-format (non-DOS) disk, 1570 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 276 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3172 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: bytes 793600-818176 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: 1 logged loads cover 24576 bytes of the image
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 21-100 (bytes 10752-51712) outside the filesystem hold data, not code (opcode density 0.011, entropy 4.72)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 132-133 (bytes 67584-68608) outside the filesystem hold data, not code (opcode density 0.006, entropy 3.16)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 135-210 (bytes 69120-108032) outside the filesystem hold data, not code (opcode density 0.009, entropy 4.73)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 213-326 (bytes 109056-167424) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.14)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 328-467 (bytes 167936-239616) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.31)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 469-723 (bytes 240128-370688) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.12)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 725-979 (bytes 371200-501760) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.90)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 981-1408 (bytes 502272-721408) outside the filesystem hold data, not code (opcode density 0.005, entropy 4.67)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 1430-1504 (bytes 732160-770560) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.23)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 1607-1607 (bytes 822784-823296) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.31)
- flying shark (1988)(firebird)/Flying Shark (1988)(Firebird).adf: blocks 1615-1710 (bytes 826880-876032) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.60)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Flying Shark (1988)(Firebird).adf:bootblock

- `initialize_io_request`: Sets up an I/O request structure with command code 2 and specific memory addresses, then performs a synchronous I/O operation.
- `frag_tst_beq_move_movea_rte`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a0 to the memory at an offset from a7, then copies a fixed memory address to a0, then returns from the exception.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a0, so the target is only known at run time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_tst_bne_clr_bsr_rts`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns.
- `play_audio_sample`: Loads audio sample data from a table into sound hardware registers and updates the current sample index when a valid sample is available.
- `frag_subi_bne_move_clr`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 18050 to a fixed memory address, then clears a fixed memory address.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_subi_ble_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then subtracts 2 from a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the comparison was less or equal, then returns.
- `manage_audio_volume`: Decrements a global counter and updates an audio period register when the counter is positive, otherwise clears audio volume registers for specific channels.
- `clear_audio_channels`: Sets audio volume registers to zero for three channels, configures DMA control register to enable specific channels, and returns immediately.
- `process_audio_dma_2`: Configures audio DMA channels by reading a global variable and setting up register values based on its value, then updates global state variables with channel configurations.
- `process_audio_dma`: Sets up audio DMA channels by configuring register values and updating global state variables, handling three different audio channel configurations with specific timing parameters.
- `process_game_object`: Processes game object data by reading from a table, performing calculations, and updating object properties with DMA setup.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_game_state_5`: Calls multiple subroutines in sequence, increments a global counter at offset 11b62, and then branches to a label.
- `frag_move_rts`: Short code fragment that copies 43314 to a fixed memory address, then copies 43258 to a fixed memory address, then copies 43446 to a fixed memory address, then returns.
- `dispatch_action`: Reads a word value from the stack, uses it as an index to look up a function pointer in a table, and jumps to that function.
- `frag_movem_move_rte`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to a fixed memory address, then copies a fixed memory address to the memory at an offset from a7, then returns from the exception.
- `frag_movem_move_rts`: Short code fragment that copies several registers to or from memory, then copies the top of the stack to a fixed memory address, then copies a fixed memory address to the top of the stack, then returns.
- `frag_movem_move_rts_2`: Short code fragment that copies several registers to or from memory, then copies a fixed memory address to the stack, then returns.
- `process_input_event`: Reads a word from the stack, checks bit 13 of that word, and if it's set, reads another word from a memory location pointed to by the USP register.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `tiny_rte_2`: Small routine of 1 instruction that returns from the exception.
- `frag_bsr_tst_bne_move_rte`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a2 to a fixed memory address, then copies 1 to d0, then returns from the exception.
- `frag_move_bra`: Short code fragment that copies 65535 to d0, then jumps to another point in the code.
- `setup_blitter_dma`: Writes values from two registers to specific memory locations in the custom chip registers, sets up blitter parameters including source and destination addresses, and configures blitter control registers with fixed values.
- `update_game_state_3`: Updates game state variables based on comparisons with specific values, modifying counters and memory addresses through conditional branches.
- `update_game_state`: Loads a pointer from a table, reads two words from memory locations relative to that pointer, and if both conditions are met, writes three specific bytes to another memory location.
- `initialize_shark_object`: Sets up shark object data including position, movement parameters, and state flags.
- `copy_object_data_4`: Copies word values from a table at offset a fixed address to fixed memory locations, then calls another routine multiple times with different addresses.
- `copy_object_data_4_2`: Copies object position and movement data from source to destination locations, performing arithmetic operations on coordinates and handling different data types based on control values.
- `frag_move_lea_movea_dbra_rts`: Short code fragment that copies 12 to d7, then loads the address of the memory at an offset from a0 into a0, then copies a0 to a1, then loads the address of the memory at an offset from a1 into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
- `frag_movem_lea_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies 5 to d7, then copies 197 to the memory at an offset from a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `compare_memory_blocks_3`: Compares bytes from two memory locations sequentially using a loop that decrements a counter, returning -1 if first block is less, 1 if greater, or -1 if equal.
- `initialize_object_data`: Writes a series of predefined values including words and bytes to a memory location, setting up object parameters for rendering or game logic.
- `compare_memory_blocks`: Compares bytes from two memory locations sequentially, and if any byte in the first block is greater than the corresponding byte in the second block, it sets a global variable to 255 and returns.
- `copy_and_modify_data_2`: Copies data between memory regions with specific size parameters, then conditionally copies additional data based on a global counter value.
- `copy_and_modify_data`: Copies data from one memory location to another while modifying values through incrementing and shifting operations, processing four iterations of data transfer.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_move_cmpi_beq_rts_clr_lea_dbra`: Short code fragment that copies 4 to d7, then compares the memory at an offset from a1 with 197, then branches if the last result was zero, then returns, then clears the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `decode_nibbles`: Reads bytes from a source location, splits each byte into two nibbles, applies arithmetic operations to each nibble, and writes the results to a destination location.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_3`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_4`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_5`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_6`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_7`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_8`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_cmpi_bne_bsr_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_movem_lea_bsr_rts_9`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `add_bcd_values`: Performs three successive BCD addition operations between bytes from two memory locations, updating values in a memory block with carry propagation.
- `execute_trap_calls`: Saves all registers to the stack, performs several trap calls with different parameters, and restores all registers from the stack before returning.
- `update_animation_frame`: Checks a global variable for zero, and if not zero, calls two other routines, then processes animation data by reading values from memory tables and performing arithmetic operations on coordinates.
- `copy_collision_data`: Copies collision detection parameters from a source buffer to a destination structure when a condition is met, otherwise clears the destination structure.
- `process_collision_check`: Performs a series of character-by-character comparisons between two memory regions and executes a function pointer if matches are found, with multiple conditional branches based on comparison results.
- `frag_tst_beq_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_movea_jsr_move_rts`: Short code fragment that copies 0 to a0, then calls the routine whose address is in a0, then copies 1 to a fixed memory address, then returns.
- `update_position_data`: Updates position coordinates and related values in memory based on calculations involving a counter and memory addresses, or resets certain flags when conditions are not met.
- `transfer_object_state`: Transfers object state information between memory locations when specific conditions are satisfied, otherwise clears the destination structure.
- `execute_rendering_tasks`: Calls a series of rendering subroutines with different parameters based on game state and object properties, potentially modifying object states or triggering visual effects.
- `frag_move_bsr_rts`: Short code fragment that copies 3 to d7, then copies 4 to d3, then copies 3 to d4, then copies 27 to d6, then copies 57 to d1, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies 6 to d7, then copies 17 to d3, then copies 12 to d4, then copies 23 to d6, then copies 27 to d1, then calls another routine, then returns.
- `handle_collision_response`: Processes collision detection results by comparing coordinates and dimensions, updating flags and calling additional routines when collision conditions are met.
- `frag_tst_bne_lea_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `validate_object_bounds`: Checks if an object's position falls within specified boundaries defined by a lookup table, setting flags and triggering actions when boundary conditions are violated.
- `check_and_update_flags`: Compares memory blocks and updates flags based on comparison results, incrementing a counter and setting specific memory locations to 1 when conditions are met.
- `frag_addi_move_subi_lsr_rts`: Short code fragment that adds 2 to a fixed memory address, then copies a fixed memory address to d0, then subtracts 48 from d0, then shifts d0 right by 1, then copies d0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `update_input_flags`: Updates several global variables based on the value of a single global variable, then performs a loop that modifies memory locations starting at a fixed address, and finally writes specific values to two memory locations.
- `initialize_shark_object_2`: Clears multiple memory locations with zero values, copies global variables to other memory locations, and calls several routines to set up shark object state and parameters.
- `clear_and_initialize`: Clears multiple global variables and initializes several with specific values, including a word-sized counter and a table index.
- `frag_move_lea_clr_cmpa_blt_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with 73978, then branches if the comparison was less, then copies the top of the stack to a0, then returns.
- `clear_memory_block`: Clears a fixed-size memory block by writing zero values to each word and byte location sequentially.
- `frag_move_lea_clr_cmpa_blt_movem_rts`: Short code fragment that copies a0 to the stack, then copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then restores saved registers from the stack, then returns.
- `frag_move_lea_cmpi_beq_clr_bra_movea_rt`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then compares the memory at a0 with 999, then branches if the last result was zero, then clears the memory at a0 (advancing a0), then jumps to another point in the code, then copies the top of the stack to a0, then returns.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (2 times in a row), then clears the memory at a0, then loads the address of a fixed memory address into a0, then copies 197 to the memory at an offset from a0, then returns.
- `read_input_state`: Reads joystick and mouse input states from hardware registers, updates global variables with button press information, and increments a counter.
- `manage_game_objects_2`: Checks flags at specific offsets in three different memory locations and calls another routine with different parameters based on the flag values.
- `manage_game_objects`: Handles object management by checking collision boundaries, clearing flags, calling update routines, and modifying game state counters based on object properties.
- `frag_lea_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_movea_tst_beq_bsr_dbra_rts`: Short code fragment that copies 3 to d7, then copies the memory at a0 (advancing a0) to a1, then tests the memory at an offset from a1, then branches if the last result was zero, then calls another routine, then loops back while counting down d7, then returns.
- `check_collision`: Tests collision between two objects using bounding box comparison and sets a flag in the first object based on the result.
- `vertical_overlap_check_2`: Tests vertical overlap between two objects by checking a flag at offset 14, then calls another routine to perform the actual comparison when the flag is set.
- `vertical_overlap_check`: Compares vertical positions of two objects and sets a flag if the first object is above the second by a certain threshold.
- `update_animation_frame_2`: Increments animation frame counters in a table and clears flags when frame limits are exceeded.
- `process_object_movement_2`: Calls different routines with varying parameters on multiple memory locations, each call potentially updating object state or position based on movement logic.
- `frag_tst_beq_addi_cmpi_blt_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then clears the memory at an offset from a0, then returns.
- `frag_tst_beq_subi_bmi_addi_rts_clr`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then adds 2 to the memory at an offset from a0, then returns, then clears the memory at an offset from a0, then returns.
- `process_object_movement`: Updates object position and state based on movement parameters, clearing active flags when reaching certain boundaries.
- `copy_object_data`: Copies object properties from source locations to destination locations based on conditional checks and global states.
- `update_global_variables`: Updates multiple global variables by reading from indexed memory locations based on a control value.
- `process_multiple_objects`: Calls another routine multiple times with different data pointers, processing various object states in sequence.
- `frag_move_tst_beq_movea_bra_rts`: Short code fragment that copies 3 to d7, then tests a fixed memory address, then branches if the last result was zero, then copies a0 to a1, then jumps to another point in the code, then returns.
- `handle_object_interaction`: Performs complex object interaction checks including position comparisons and boundary calculations, with conditional calls to other routines.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_st_bsr_rts`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `initialize_object_state`: Sets an object flag and performs several mathematical operations on coordinates before calling three other routines.
- `initialize_object_state_2`: Sets an object flag and performs several mathematical operations on coordinates before calling three other routines.
- `update_position`: Updates position coordinates and calls three subroutines while setting a byte to 255 at offset 16 of a3.
- `frag_tst_bne_st_bsr_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decrement_and_check`: Decrements a word value at offset 22 of a3, checks conditions, and calls subroutines based on comparison results while setting bytes to 255 at offsets 40 and 38 of a3.
- `frag_st_bsr_rts_2`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `process_movement`: Decrements a word value at offset 22 of a3, checks conditions, and calls subroutines while setting a byte to 255 at offset 38 of a3 and adding 12 to a word at offset 20 of a3.
- `frag_st_bsr_rts_3`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `handle_boundary`: Decrements a word value at offset 22 of a3, checks conditions, and calls subroutines while setting a byte to 255 at offset 38 of a3.
- `frag_st_bsr_rts_4`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `frag_st_bsr_rts_5`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `frag_cmpi_beq_tst_bne_subi_bmi_bsr_rts`: Short code fragment that compares the memory at an offset from a3 with 999, then branches if the last result was zero, then tests the memory at an offset from a3, then branches if the last result was not zero, then subtracts 6 from the memory at an offset from a3, then branches if the last result was negative, then calls another routine (2 times in a row), then returns.
- `frag_st_bsr_rts_6`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `frag_lea_bsr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `check_collision_2_2`: Repeatedly calls another routine with different memory addresses and parameters to perform collision detection between pairs of game objects.
- `check_collision_2`: Performs collision detection between two game objects by comparing their coordinates and dimensions, and triggers a callback routine when a collision is detected.
- `frag_st_clr_bsr_rts`: Short code fragment that sets the memory at an offset from a3 to all ones, then clears the memory at an offset from a1, then calls another routine (2 times in a row), then returns.
- `update_position_data_2`: Updates position coordinates and clears a word at a fixed offset, then calls three subroutines to process the data.
- `process_object_coordinates`: Sets a byte flag, clears a word value, processes object coordinates through multiple subroutine calls, and returns.
- `initialize_object_state_3`: Initializes object state by setting a flag, clearing a word value, then calling three subroutines to handle the initialization process.
- `validate_and_process_entry`: Validates entry conditions and processes data when conditions are met, otherwise clears flags and returns immediately.
- `call_frag_movem_lea_bsr_rts`: Call stub: calls frag_movem_lea_bsr_rts, then returns to its own caller.
- `check_timer_expire_flag`: Stores -1 at offset 16 of the structure pointed to by a3, then calls two subroutines and returns.
- `frag_st_bsr_rts_8`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls frag_move_rts_6, then calls frag_movem_lea_bsr_rts_2, then returns.
- `call_frag_movem_lea_bsr_rts_2`: Call stub: calls frag_movem_lea_bsr_rts, then returns to its own caller.
- `frag_st_bsr_rts_9`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls frag_move_rts_6, then calls frag_movem_lea_bsr_rts_5, then returns.
- `frag_clr_st_bsr_rts`: Short code fragment that clears the memory at an offset from a1, then sets the memory at an offset from a3 to all ones, then calls frag_move_rts_6, then calls frag_movem_lea_bsr_rts_2, then returns.
- `call_frag_movem_lea_bsr_rts_3`: Call stub: calls frag_movem_lea_bsr_rts, then returns to its own caller.
- `frag_st_bsr_rts_7`: Short code fragment that sets the memory at an offset from a3 to all ones, then calls another routine (2 times in a row), then returns.
- `frag_move_rts_6`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies 65535 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_rts_7`: Short code fragment that copies 2 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_9`: Short code fragment that copies 3 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_movem_move_movea_tst_beq_bne_bra`: Short code fragment that saves registers on the stack, then copies 6 to d7, then copies the memory at a0 (advancing a0) to a1, then tests the memory at an offset from a1, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_dbra_tst_beq_cmp_bra`: Short code fragment that loops back while counting down d7, then tests d2, then branches if the last result was zero, then compares d2 with 1, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_lea_move_clr_st_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then clears the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_lea_move_st_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then copies 50 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_clr_st_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies d0 to the memory at a0, then copies d1 to the memory at an offset from a0, then clears the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `process_multiple_sprites_2`: Calls routines to generate sprite coordinate data for multiple sprite entries, using different source and destination addresses for each call.
- `generate_sprite_data`: Generates sprite coordinate data based on object properties, writes to output buffer, and clears unused fields when conditions are met.
- `process_multiple_sprites`: Processes multiple sprite entries in a loop, generates coordinate data with conditional adjustments, and updates output buffer for each entry.
- `clear_memory_block_2`: Clears memory regions by setting specific byte values to zero, then fills memory with structured data based on a counter value when conditions are met.
- `manage_game_state`: Manages game state by checking various conditions, updating counters, and handling different game phases through conditional branches.
- `frag_movem_tst_bne_move_bmi_rts`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was not zero, then copies d0 to a fixed memory address, then copies 1 to a fixed memory address, then tests d0, then branches if the last result was negative, then copies 1 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_tst_bne_cmpi_blt_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 1180, then branches if the comparison was less, then copies 1 to a fixed memory address, then copies a fixed memory address to d0, then calls another routine, then returns.
- `copy_sprite_entries`: Copies sprite entry data from one buffer to another, skipping entries with zero values and setting specific flags for valid entries.
- `process_object_coordinates_2`: Processes object coordinate data by loading position values, incrementing coordinates, and calling multiple subroutines to update object states based on different memory locations.
- `calculate_and_store_coordinates_2`: Processes object data by checking flags and bounds, then calculates new coordinates using lookup tables and stores results in memory locations.
- `process_object_entries`: Processes object entries by checking multiple conditions on their properties, updating a counter, and calling another routine when conditions are met.
- `process_object_data`: Processes object data by testing multiple conditions on structure fields, then copies a word value and calls another routine when conditions are met.
- `frag_tst_beq_addq_rts_subi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds 4 to a7, then returns, then subtracts 1 from the memory at an offset from a2, then branches if the last result was zero, then jumps to another point in the code.
- `update_coordinates`: Updates coordinate values in a structure by decrementing a counter field, then calls another routine and modifies global variables before continuing.
- `calculate_and_store_coordinates`: Calculates new coordinates based on input values, retrieves lookup table data, stores results in output buffer, and calls a processing routine.
- `update_sprite_positions`: Updates sprite position coordinates by adding velocity values, validates bounds, and clears entry flags when out-of-bounds conditions are detected.
- `copy_data_blocks`: Copies data blocks from multiple fixed memory locations to another location using a loop that processes 14 blocks total, with some blocks processed by one routine and others by another.
- `frag_move_movea_tst_beq_bne_bsr_dbra_rt`: Short code fragment that copies 3 to d7, then copies the memory at a1 (advancing a1) to a0, then tests the memory at an offset from a0, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then loops back while counting down d7, then returns.
- `frag_move_movea_bsr_dbra_rts`: Short code fragment that copies 3 to d7, then copies the memory at a1 (advancing a1) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `initialize_parameters`: Sets up multiple parameter tables by loading different addresses into registers and calling another routine with each set of parameters.
- `process_object_attributes`: Processes object attributes by testing various conditions on source data, then either clearing the destination or copying and modifying specific fields based on those tests.
- `calculate_collision_response`: Calculates a collision response value based on position differences and lookup table data, then sets flags in a structure based on comparison results.
- `execute_routine_sequence_2`: Executes a sequence of routine calls by loading addresses from tables and processing multiple blocks of data through repeated subroutine invocations with loop counters.
- `frag_move_lea_movea_bsr_dbra_rts`: Short code fragment that copies 3 to d7, then loads the address of a fixed memory address into a6, then copies the memory at a6 (advancing a6) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `execute_routine_sequence`: Executes a sequence of routine calls with different memory addresses, processing 5 blocks in total by calling another routine with varying parameters.
- `frag_move_movea_bsr_dbra_rts_2`: Short code fragment that copies 3 to d7, then copies the memory at a6 (advancing a6) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `frag_lea_bsr_rts_5`: Short code fragment that loads the address of a fixed memory address into a6, then calls another routine, then loads the address of a fixed memory address into a6, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_movea_bsr_rts`: Short code fragment that copies the memory at a6 to a0, then calls another routine, then returns.
- `frag_lea_move_movea_bsr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 3 to d7, then copies the memory at a6 (advancing a6) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `update_object_position`: Updates object position coordinates by adding velocity values, decrementing a counter field, and handling various conditional branches based on object state flags and memory comparisons.
- `manage_object_list`: Manages an object list by incrementing a counter, testing conditions on list entries, and copying data to the next available slot when conditions are met.
- `handle_game_state`: Handles game state transitions by checking conditions on global variables and memory locations, then executing function pointers based on those conditions while updating global counters.
- `frag_lea_move_st_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to the memory at a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then sets the memory at an offset from a1 to all ones, then returns.
- `frag_lea_bsr_rts_6`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_7`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_8`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_9`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_10`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `update_object_positions`: Updates object positions by copying coordinates from source data to destination objects, with some objects having special handling for boundary conditions and others using a loop to process multiple entries.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies an address to the memory at an offset from a3, then jumps to another point in the code.
- `frag_lea_bsr_rts_11`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `frag_lea_bsr_rts_12`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `frag_lea_bsr_rts_13`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `update_sprite_positions_2`: Updates sprite coordinates and properties based on input data, handling special cases for specific sprite values.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies an address to the memory at an offset from a3, then jumps to another point in the code.
- `frag_lea_bsr_rts_14`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_15`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_16`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_17`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_18`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `update_shark_positions`: Updates shark position coordinates and related data fields based on input parameters and performs conditional updates on associated structures.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a3, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies an address to the memory at an offset from a3, then jumps to another point in the code.
- `frag_lea_bsr_rts_19`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_20`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_21`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_22`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_23`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_24`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_25`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_26`: Short code fragment that loads the address of a fixed memory address into a5, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `update_projectile_positions`: Updates projectile coordinates and related data for four projectiles, handling boundary conditions and copying movement data from source structures to target locations.
- `frag_lea_bsr_rts_27`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `frag_lea_bsr_rts_28`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `frag_lea_bsr_rts_29`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `frag_lea_bsr_rts_30`: Short code fragment that loads the address of a fixed memory address into a5, then calls another routine, then returns.
- `update_large_projectiles`: Processes large projectile movements for six projectiles, updating positions and copying detailed movement parameters while managing collision states and velocity data.
- `frag_bsr_rts`: Short code fragment that calls another routine (6 times in a row), then returns.
- `copy_three_objects`: Copies object data for three objects by loading source and destination addresses into registers and calling another routine to perform the copy operation.
- `copy_object_data_3`: Copies object position and movement data for three objects, applying velocity adjustments and storing updated coordinates in a destination buffer.
- `copy_object_data_3_with_offset`: Copies object position and movement data for three objects with specific offset calculations, applying velocity adjustments and storing updated coordinates in a destination buffer.
- `frag_lea_bsr_rts_31`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `copy_string_blocks`: Copies twelve-byte blocks of data between memory locations by loading source and destination addresses into address registers, then calling another routine to perform the copy operation.
- `copy_object_data_3_with_counter`: Copies object position and movement data for three objects, applying velocity adjustments and updating a counter field before storing results in a destination buffer.
- `update_object_with_decay_2`: Updates object positions with velocity adjustments, manages a decay counter that decrements and resets, and stores updated coordinates in a destination buffer.
- `update_object_with_decay`: Updates an object's position with velocity adjustments, manages a decay counter that decrements and resets, and stores updated coordinates in a destination buffer.
- `copy_object_data_3_with_custom_offset`: Copies object position and movement data for three objects using custom offset values, applying velocity adjustments and storing updated coordinates in a destination buffer.
- `copy_six_objects`: Copies object data for six objects by loading source and destination addresses into registers and calling another routine to perform the copy operation.
- `copy_object_data_6`: Copies object position and movement data for six objects, applying velocity adjustments and storing updated coordinates in a destination buffer.
- `frag_lea_move_dbra_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 4 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then clears a fixed memory address, then returns.
- `copy_four_words`: Copies four 16-bit values from one memory location to another, followed by clearing a specific memory location.
- `update_shark_state`: Updates the state of a shark object based on its current condition and memory values, modifying counters and flags accordingly.
- `update_counter_value`: Updates a global counter by incrementing or decrementing it based on comparisons with a fixed value, then returns without further processing.
- `copy_and_modify_position`: Copies position data from one location to another, modifies the copied values by adding a fixed offset and incrementing a byte value, then returns.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a fixed memory address into a2, then adds a fixed memory address to a2, then copies the memory at a2 to the memory at an offset from a0, then returns.
- `transfer_object_data`: Transfers object data between memory locations, copying position and movement information while updating a byte field in the process.
- `update_game_state_2`: Checks multiple global variables and updates game state based on conditions, storing values from a pointer through a memory address.
- `frag_cmpi_blt_subi_rts`: Short code fragment that compares the memory at an offset from a0 with 12, then branches if the comparison was less, then subtracts 6 from the memory at an offset from a0, then returns.
- `frag_cmpi_bgt_addi_rts`: Short code fragment that compares the memory at an offset from a0 with 186, then branches if the comparison was greater, then adds 6 to the memory at an offset from a0, then returns.
- `process_object_loop`: Processes an object by testing its value, decrementing it, and updating memory locations in a loop until completion.
- `frag_cmpi_bgt_addi_lea_adda_tst_bmi_rts`: Short code fragment that compares the memory at a0 with 288, then branches if the comparison was greater, then adds 6 to the memory at a0, then loads the address of a fixed memory address into a2, then adds a fixed memory address to a2, then tests the memory at an offset from a2, then branches if the last result was negative, then adds 1 to a fixed memory address, then returns.
- `frag_tst_bne_bsr_st_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then sets a fixed memory address to all ones, then returns.
- `initialize_game_objects`: Initializes game objects by checking flags, setting values, calling another routine, and clearing a global variable.
- `frag_lea_tst_beq_move_lsl_adda_movea_js`: Short code fragment that loads the address of a fixed memory address into a0, then tests a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies a fixed memory address to d1, then shifts d1 left by 2, then adds d1 to a0, then copies the memory at a0 to a0, then calls the routine whose address is in a0, then returns.
- `set_object_coordinates`: Sets object coordinates and properties by loading data from memory, performing arithmetic operations, and storing results in multiple locations.
- `create_multiple_objects`: Creates multiple objects with different properties by loading coordinates, performing arithmetic, and storing values at various memory addresses.
- `configure_object_attributes`: Configures object attributes by loading coordinates, performing arithmetic operations, and storing values with specific bit patterns in multiple locations.
- `setup_object_positions`: Sets up object positions and properties by loading coordinates, performing arithmetic, and storing values with specific flags in multiple memory locations.
- `initialize_object_parameters`: Initializes object parameters by loading coordinates, performing arithmetic operations, and storing values with specific bit patterns in multiple memory locations.
- `frag_lea_bsr_rts_32`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `update_object_positions_2`: Updates object positions in a loop by adding values to coordinates, decrementing timers, and clearing flags when conditions are met.
- `call_three_routines`: Calls three unnamed routines in sequence and returns.
- `render_game_objects`: Renders game objects by copying data from source to destination, setting flags based on conditions, and managing a counter in a loop.
- `load_and_process_data`: Loads data from fixed memory locations into address registers and calls another routine three times with different data pointers.
- `frag_move_movea_tst_bne_dbra_clr_rts`: Short code fragment that copies 4 to d7, then copies the memory at a0 (advancing a0) to a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then loops back while counting down d7, then clears the memory at a4, then returns (2 times in a row).
- `handle_keyboard_input`: Reads keyboard data from a hardware register, processes bit patterns, and updates a global variable based on comparisons with memory values.
- `clear_bits_and_handle_interrupt`: Compares bytes from a source buffer with a register value, clears corresponding bits in memory when matches occur, increments a counter, and handles CIA interrupt registers before returning.
- `tiny_move_rte`: Small routine of 2 instructions that copies (a7)+ to d1, then returns from the exception.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_tst_beq_move_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then calls another routine, then returns, then copies a fixed memory address to d0, then calls another routine, then returns.
- `process_shark_state`: Updates shark object state based on bit flags in a global variable, clears specific bits, and manages state transitions through conditional branches.
- `process_enemy_data`: Processes enemy-related data by checking conditions on global variables and table entries, updating pointers and counters based on comparisons, and calling functions through a jump table.
- `perform_bitwise_operations`: Processes data through multiple bitwise operations including OR, NOT, AND, and OR combinations, storing results at specific memory offsets with calculated addresses.
- `copy_memory_blocks`: Copies 8 blocks of data from one memory location to another, advancing both pointers by 48 bytes after each copy operation.
- `clear_memory_blocks`: Clears 8 blocks of memory, writing zero values to specific offsets with 48-byte spacing between each write operation.
- `manage_game_data_loop`: Executes a loop that processes game data through multiple memory locations, performs calculations on table entries, and calls several routines while managing counter values.
- `frag_movea_jsr_move_clr_rts_2`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies 49192 to a fixed memory address, then clears a fixed memory address, then returns.
- `call_enable`: Wrapper that calls the exec library function Enable and returns its result to the caller.
- `frag_bsr`: Short code fragment that calls another routine.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies 65535 to the memory at an offset from a6, then copies 34760 to the memory at an offset from a6, then returns.
- `fill_pattern_data`: Writes word values from a register into a pattern buffer at specific offsets, incrementing the register value by 48 after each write operation.
- `setup_blitter_parameters`: Configures multiple blitter hardware registers with fixed values and calculates memory addresses for source and destination pointers before returning.
- `frag_move_bra_5`: Short code fragment that copies 3 to d1, then copies 42 to d2, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 4 to d1, then copies 40 to d2, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 5 to d1, then copies 38 to d2, then jumps to another point in the code.
- `copy_and_blit`: Copies data from a source table to a destination based on calculated offsets, then configures and initiates multiple bitmap blitting operations using hardware registers.
- `copy_graphics_data`: Copies graphics data from a source table to a destination buffer based on calculated offsets, then configures multiple blitter registers for graphics rendering.
- `setup_blitter_dma_2`: Configures multiple blitter registers with specific values for graphics rendering, including setting up source and destination pointers, moduli, and transfer sizes.

### Flying Shark (1988)(Firebird).adf bytes 793600-818176 (code never loaded by a reference run)

- `increment_and_loop`: Increments a global variable by one and enters an infinite loop, calling another routine multiple times in each iteration without modifying any other data.
- `save_dma_pointers`: Saves two memory pointers to custom hardware registers and sets up blitter control registers with predefined values for DMA operations.
- `update_game_state_4`: Updates game state variables based on input conditions and performs arithmetic operations on memory pointers, then calls another routine multiple times.
- `set_flag_bytes`: Updates three specific bytes in a data structure with fixed character values when certain conditions are met in the same structure.
- `initialize_shark_data`: Initializes shark-related game data by setting up memory addresses, copying vertex information, and configuring sprite attributes.
- `copy_vertex_data`: Calculates an index into a table, copies data from that table to fixed memory locations, and then calls another routine several times.
- `process_vertex_data`: Reads byte values from a source buffer and processes them based on their values, writing transformed data to a destination buffer.
- `copy_bytes_forward`: Copies 12 consecutive bytes from one memory location to another, advancing both pointers during each iteration of the loop.
- `fill_memory_with_byte`: Writes a fixed byte value to a specific offset in 6 consecutive memory locations, incrementing the address after each write.
- `compare_byte_sequences`: Compares bytes from two memory locations using a loop that processes up to six bytes, returning -1 if the first sequence is less than the second, or 1 if it's greater.
- `write_data_block`: Writes a sequence of 8 bytes to a fixed memory location, including word and byte values with specific numeric assignments.
- `compare_memory_blocks_2`: Compares 5 consecutive bytes between two memory locations and sets a global flag to -1 if any byte in the second block is greater than the corresponding byte in the first.
- `write_vertex_coordinates`: Writes vertex data to memory buffers with specific parameters, conditionally changing the source address based on a flag value.
- `write_vertex_data`: Writes vertex information including coordinates, color values, and flags to a memory buffer, incrementing pointers and adding offsets during each iteration.
- `frag_lea_bsr_rts_33`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `clear_flag_bytes`: Clears specific bytes in a data structure when a condition is met, advancing through the structure with a loop counter.
- `frag_lea_bsr_rts_34`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `decode_nibbles_2`: Decodes two nibbles from each byte in an input buffer and writes the resulting values to an output buffer, processing pairs of bytes sequentially.
- `frag_movem_lea_bsr_rts_10`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_11`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_12`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns, then saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_13`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_14`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_15`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_16`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_cmpi_bne_bsr_rts_movem_lea`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then returns, then saves registers on the stack, then loads the address of a fixed memory address into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `bcd_add_three_bytes`: Performs three-byte binary-coded decimal addition with carry propagation, reading from memory locations and updating values at specific offsets.
- `call_trap_and_save_restore`: Saves all general-purpose and address registers on the stack, makes two system calls using trap instructions, restores registers, and returns the result of the second call.
- `process_object_movement_3`: Processes object movement by incrementing a counter and updating position values from fixed memory locations using indexed addressing.
- `copy_or_clear_structure_data`: Copies structured data from one memory location to another based on a condition, or clears the destination structure if the condition is not met.
- `compare_and_execute_function`: Compares character sequences and executes a function pointer when matches are found, with multiple comparison paths and loop iterations.
- `update_and_copy_data`: Updates data values based on comparisons between memory locations, or copies data from one structure to another when conditions are met.
- `copy_or_clear_structure_fields`: Copies specific fields from one structure to another, or clears the destination structure when certain conditions are not satisfied.
- `call_multiple_functions`: Calls several functions sequentially with different parameters based on conditional checks and loop iterations.
- `frag_move_bsr_rts_3`: Short code fragment that copies 3 to d7, then copies 4 to d3, then copies 3 to d4, then copies 27 to d6, then copies 57 to d1, then calls another routine, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies 6 to d7, then copies 17 to d3, then copies 12 to d4, then copies 23 to d6, then copies 27 to d1, then calls another routine, then returns.
- `perform_collision_detection`: Performs collision detection between objects by comparing coordinates and dimensions, setting flags when collisions are detected.
- `frag_tst_bne_lea_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `handle_object_collision`: Handles object collision detection by comparing bounding boxes and updating object states when collisions occur.
- `check_and_update_flags_2`: Tests multiple global variables for zero, loads addresses into registers based on the first non-zero variable, calls a comparison routine, and updates flags accordingly.
- `frag_addi_move_subi_lsr_rts_2`: Short code fragment that adds 2 to a fixed memory address, then copies a fixed memory address to d0, then subtracts 48 from d0, then shifts d0 right by 1, then copies d0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `handle_input_and_display`: Processes input from a fixed memory address, updates display registers based on input values, and manages data in memory locations related to screen rendering and object positioning.
- `clear_game_variables`: Sets multiple game-related variables to zero or specific values, including clearing various memory locations and initializing some with fixed values like 80 and 50.
- `clear_entity_flags`: Clears multiple global variables and sets specific values in memory locations based on conditional checks.
- `frag_move_lea_clr_cmpa_blt_movea_rts_2`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with 56542, then branches if the comparison was less, then copies the top of the stack to a0, then returns.
- `clear_memory_structure`: Clears a memory structure by setting all its fields to zero, using a series of clear operations on word and byte sized elements.
- `frag_move_lea_clr_cmpa_blt_movem_rts_2`: Short code fragment that copies a0 to the stack, then copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with an address, then branches if the comparison was less, then restores saved registers from the stack, then returns.
- `clear_collision_flags`: Clears a sequence of short values starting at a fixed address until it encounters the value 999, then returns.
- `frag_lea_clr_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0) (2 times in a row), then clears the memory at a0, then loads the address of a fixed memory address into a0, then copies 197 to the memory at an offset from a0, then returns.
- `check_object_collision`: Checks for collisions between objects by testing flags and calling another routine with different parameters based on the test results.
- `handle_object_collision_2`: Performs collision detection between two objects and updates collision flags based on the results, with conditional updates to global counters.
- `update_sprite_positions_3`: Calls another routine four times with different memory addresses, updating sprite data in sequence.
- `frag_move_movea_tst_beq_bsr_dbra_rts_2`: Short code fragment that copies 3 to d7, then copies the memory at a0 (advancing a0) to a1, then tests the memory at an offset from a1, then branches if the last result was zero, then calls another routine, then loops back while counting down d7, then returns.
- `check_object_intersections`: Tests for intersections between objects using bounding box comparisons and sets a flag based on the results of multiple collision checks.
- `validate_vertical_bounds`: Tests vertical position flags of objects and calls another routine when a flag is set, using indirect addressing to access object data.
- `validate_vertical_collision`: Checks if an object's vertical position intersects with another object's vertical bounds, setting a flag when they do not overlap.
- `advance_animation_frames`: Increments animation frame counters and updates flags based on frame limits, processing a fixed number of animation entries.
- `process_object_updates`: Calls multiple routines with different parameters to update object states, performing operations on memory locations based on object data.
- `frag_tst_beq_addi_cmpi_blt_clr_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 200, then branches if the comparison was less, then clears the memory at an offset from a0, then returns.
- `update_timer_and_position`: Decrements a timer value and increments a position value when the timer is positive, otherwise clears a flag.
- `process_movement_and_collision`: Updates object movement based on stored values, performs collision checks with a fixed data table, and clears movement flags when conditions are met.
- `copy_object_data_2`: Copies object properties from multiple source locations to corresponding destination locations, setting flags and clearing data based on object states.
- `load_animation_data`: Loads animation frame data into global variables using indexed memory access based on a control value, updating multiple data fields.
- `perform_collision_detection_2`: Executes collision detection routines by calling a subroutine multiple times with different memory addresses, processing object data through various coordinate calculations and state checks.
- `handle_collision_detection`: Performs complex collision detection between objects by calculating positions and calling various routines with computed values, handling different collision scenarios based on flags.
- `frag_lea_bsr_rts_35`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `check_entity_collisions`: Performs entity collision checking by iterating through multiple memory locations, calling a subroutine with different parameters, and processing object data for collision detection.
- `check_collision_3`: Iterates through object pairs to detect collisions between two sets of game entities, updating collision flags and calling a handler routine when a match is found.
- `frag_move_rts_movem_bsr`: Short code fragment that copies 1 to a fixed memory address (2 times in a row), then returns, then saves registers on the stack, then copies 65535 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_rts_10`: Short code fragment that copies 2 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_11`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_12`: Short code fragment that copies 3 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `initialize_projectile_data`: Initializes projectile data structures based on a condition value, writing coordinates and flags to different memory locations depending on whether the value is 0, 1, or another value.
- `update_projectile_data`: Updates projectile position data by reading from source structures, applying offsets from a global table, and writing results to destination.
- `update_projectile_position`: Updates projectile position data by reading from source structures, applying offsets from a global table, and writing results to destination memory locations with specific bit flags set.
- `process_projectile_collision`: Processes projectile collision handling by checking multiple conditions, calculating modified coordinates based on a counter value, and writing updated position data to memory locations.
- `initialize_projectile_structures`: Initializes projectile structure data by clearing specific byte fields and setting up multiple word and byte values based on conditional checks.
- `reset_shark_flags`: Resets specific global flags and initializes counter variables based on conditional checks, then performs a recursive call before entering an infinite loop.
- `set_global_flag`: Sets a global flag variable to the value in a register and optionally sets additional flags based on the register's sign bit.
- `check_global_flags`: Tests three global variables for zero values and a comparison against a fixed value, then sets a global variable to one if all conditions are met.
- `copy_projectile_data`: Copies projectile data from one memory location to another, skipping entries with zero values while copying coordinates and setting specific flags for active entries.
- `update_projectile_data_2`: Processes projectile information by loading coordinate values, calling subroutines to update positions, and managing multiple memory locations related to projectile state and movement calculations.
- `update_projectile_positions_2`: Processes projectile data structures, performs boundary checks on coordinates, updates velocity calculations, and decrements a counter field in each structure.
- `process_projectile_data`: Iterates through projectile structures, validates movement flags and counters, copies velocity data, performs coordinate boundary checks, and calls a velocity update routine.
- `handle_projectile_update`: Processes projectile entries by checking multiple flags, copying velocity values, performing coordinate validation, and calling a velocity calculation routine in a loop.
- `frag_tst_beq_addq_rts_subi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then adds 4 to a7, then returns, then subtracts 1 from the memory at an offset from a2, then branches if the last result was zero, then jumps to another point in the code.
- `manage_entity_velocity`: Iterates through entity structures, validates various flag conditions, performs coordinate boundary checks, calls a velocity update routine, and modifies global velocity values.
- `update_projectile_velocity`: Updates projectile velocity by calculating a new position based on input coordinates, performing arithmetic operations, and storing the result in a memory structure with additional calculations.
- `validate_projectile_bounds`: Validates projectile positions against boundary conditions, clearing the active flag for projectiles that exceed specified coordinate limits.
- `process_entity_groups`: Processes multiple entity groups by loading different memory addresses into a1 and calling another routine with each address.
- `validate_entity_state`: Validates entity state conditions by testing flags at specific memory offsets, performing conditional branches based on flag values, and calling a subroutine with incremented counter values.
- `frag_move_movea_bsr_dbra_rts_3`: Short code fragment that copies 3 to d7, then copies the memory at a1 (advancing a1) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `copy_entity_parameters`: Repeatedly copies entity data between different memory locations using a helper routine, with varying source and destination addresses in a loop of eight iterations.
- `copy_entity_data`: Copies entity data from source structures to destination locations, performing different calculations based on a condition value and writing results with specific flags and offsets.
- `update_entity_state`: Calculates a value based on coordinates and a lookup table, compares it against thresholds, and updates state flags and counters in an entity structure accordingly.
- `iterate_entity_operations`: Iterates through multiple entity operation sequences by loading different memory tables into a6, setting up counters in d7, and calling another routine with each entry.
- `frag_move_lea_movea_bsr_dbra_rts_2`: Short code fragment that copies 3 to d7, then loads the address of a fixed memory address into a6, then copies the memory at a6 (advancing a6) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `process_multiple_entities`: Processes multiple entities by calling another routine five times with different memory addresses, effectively iterating through a set of data structures.
- `frag_move_movea_bsr_dbra_rts_4`: Short code fragment that copies 3 to d7, then copies the memory at a6 (advancing a6) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `frag_lea_bsr_rts_36`: Short code fragment that loads the address of a fixed memory address into a6, then calls another routine, then loads the address of a fixed memory address into a6, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_movea_bsr_rts_2`: Short code fragment that copies the memory at a6 to a0, then calls another routine, then returns.
- `frag_lea_move_movea_bsr_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies 3 to d7, then copies the memory at a6 (advancing a6) to a0, then calls another routine, then loops back while counting down d7, then returns.
- `manage_entity_buffer_entry`: Initializes buffer entries by clearing counters, finding available slots, storing position data and flags, and setting state flags in entity management structures.
- `manage_entity_buffer`: Initializes a buffer entry by clearing a counter, finding the next available slot, storing position data and a flag, then sets a flag in the parent structure.
- `update_entity_state_2`: Updates entity state based on position data and conditional logic, modifying a global variable and calling a function pointer from a table.
- `update_entity_positions_3`: Updates entity coordinates by adding velocity values to position data, copies attribute information between structures, and handles boundary conditions for entity movement.
- `update_entity_positions_2`: Updates entity coordinates by adding velocity values to position data and copies attribute information between structures.
- `update_entity_positions`: Updates entity coordinates by adding velocity values to position data and copies attribute information between structures.
- `update_entity_attributes_2`: Copies entity position and velocity data between structures, performs coordinate arithmetic, updates various attribute fields including flags, counters, and timers, and handles boundary conditions.
- `update_entity_attributes`: Updates entity attributes by copying position and velocity data from source structures, performing arithmetic operations, and setting various flags and parameters in destination memory locations.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (6 times in a row), then returns.
- `copy_sprite_data_blocks`: Repeatedly copies sprite data between different memory locations using a helper routine, with varying source and destination addresses in a loop of five iterations.
- `copy_sprite_data`: Copies sprite position and attribute data from a source structure to a destination, with conditional offset additions based on flags.
- `process_sprite_entry`: Processes sprite data entries by copying coordinates and applying offsets from a global table before storing results.
- `frag_lea_bsr_rts_37`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `copy_sprite_data_2`: Copies sprite position and attribute data from fixed memory locations to another set of locations, calling a handler routine for each pair.
- `handle_sprite_render`: Handles sprite rendering logic by copying position data and calculating attribute values with conditional checks.
- `update_sprite_states`: Updates sprite state information by copying position and attribute data with specific offsets, then calls a state update routine for each entry.
- `update_sprite_state`: Updates sprite state information including position offsets, attribute calculations, and frame counters based on various conditions.
- `apply_sprite_offsets`: Applies additional offset values to sprite coordinates before copying the complete sprite data structure.
- `transfer_sprite_info_2`: Transfers sprite coordinate and attribute information between memory locations using indexed addressing, calling a transfer handler for each pair of addresses.
- `transfer_sprite_info`: Transfers sprite information from source to destination with coordinate adjustments and attribute calculations.
- `copy_word_array`: Copies four 16-bit words from a source address to a destination address using a loop counter.
- `transfer_data_block`: Transfers four 16-bit values from one memory location to another with incrementing pointers.
- `update_shark_projectile`: Updates the state and position of a shark projectile based on its current mode, modifies global counters and flags, and handles projectile lifecycle transitions including spawning new projectiles or resetting states.
- `increment_decrement_counter`: Increments or decrements a counter based on its comparison with the value 7, returning immediately if the counter is zero or if it's between 0 and 6 inclusive.
- `update_shark_state_2`: Updates the state of a shark object based on its current condition, copying position and status data to a different memory location.
- `frag_lea_adda_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then adds a fixed memory address to a2, then copies the memory at a2 to the memory at an offset from a0, then returns.
- `update_sprite_attributes`: Updates sprite attribute data by copying values from a source buffer and applying an indexed offset calculation.
- `manage_game_event`: Manages game event timing by checking multiple conditions, decrementing a counter, and storing position data to a fixed address.
- `frag_cmpi_blt_subi_rts_2`: Short code fragment that compares the memory at an offset from a0 with 12, then branches if the comparison was less, then subtracts 6 from the memory at an offset from a0, then returns.
- `frag_cmpi_bgt_addi_rts_2`: Short code fragment that compares the memory at an offset from a0 with 186, then branches if the comparison was greater, then adds 6 to the memory at an offset from a0, then returns.
- `validate_projectiles`: Checks projectile validity flags in a global structure, decrements a counter if valid, and updates a global address pointer based on the result.
- `adjust_projectile_position`: Compares a projectile's position against a threshold value, increments it if below the limit, and updates a global counter when the condition is met.
- `frag_tst_bne_bsr_st_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then sets a fixed memory address to all ones, then returns.
- `execute_indirect_calls`: Loads a word from a global variable, shifts it left by two bits, uses it as an index into a table, loads a function pointer, and executes it with specific parameters.
- `execute_indirect_call`: Loads a word from a global variable, shifts it left by two bits, adds it to a table address, loads a function pointer from the table, and calls that function.
- `frag_lea_bsr_rts_38`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `update_projectile_position_2`: Processes up to four projectile structures, updating their positions and handling boundary conditions, with a loop counter decrementing until zero.
- `copy_projectile_data_3`: Copies projectile data structures between memory locations using a common copy routine, handling three separate projectile entries sequentially.
- `copy_projectile_data_2`: Copies projectile data from one structure to another, conditionally setting flags based on global state and a comparison result.
- `check_projectile_validity_2`: Validates projectile structures by checking their validity flags and calling a validation routine for each entry, updating global state accordingly.
- `check_projectile_validity`: Validates up to four projectile structures by checking if their validity flag is zero, returning early if any are invalid.
- `frag_tst_beq_move_bsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then calls another routine, then returns, then copies a fixed memory address to d0, then calls another routine, then returns.
- `process_shark_data`: Reads a global variable and processes its bits to control execution flow, updating multiple global variables based on bit test results.
- `update_sprite_attributes_2`: Processes sprite data by calculating memory addresses based on input values and storing results in designated memory locations.
- `perform_bitwise_operations_2`: Executes bitwise OR and AND operations on data from two memory locations, storing results in a third location with specific offset calculations.
- `copy_memory_blocks_2`: Copies data from one memory block to another using fixed offsets of 48 bytes between elements.
- `clear_sprite_attributes`: Clears a sequence of memory locations starting at a fixed address, writing zero values to multiple offsets in a structured pattern until reaching a termination condition.
- `frag_movea_jsr_move_clr_rts`: Short code fragment that copies a fixed memory address to a6, then calls another routine, then copies 49192 to a fixed memory address, then clears a fixed memory address, then returns.
- `call_enable_2`: Wrapper that calls the exec library function Enable and returns its result to the caller.
- `frag_bsr_2`: Short code fragment that calls another routine.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32 to the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then copies 65535 to the memory at an offset from a6, then copies 34760 to the memory at an offset from a6, then returns.
- `initialize_coordinates`: Initializes coordinate data by reading from a global location, extracting high and low words, and storing them with specific offsets.
- `frag_move_bra_8`: Short code fragment that copies 3 to d1, then copies 42 to d2, then jumps to another point in the code.
- `frag_move_bra_9`: Short code fragment that copies 4 to d1, then copies 40 to d2, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies 5 to d1, then copies 38 to d2, then jumps to another point in the code.
- `copy_sprite_data_3`: Copies sprite-related data from a source table to a destination buffer using indexed addressing and performs arithmetic operations on coordinates.
- `setup_blitter_parameters_3`: Configures multiple blitter registers with specific values based on input parameters and performs memory operations using the blitter.
- `setup_blitter_parameters_2`: Configures blitter registers for graphics operations using calculated memory addresses and various bit patterns.
