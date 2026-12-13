# Game 3143 (cj in the usa (1992)(codemasters)[cr csl]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03143). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901872 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 270 of 270 named (0 author symbols), 270 of 270 described (114 by rule, 146 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 222 of 222 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 23500 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4594 of 4594 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2910 |
| code | 1160 |
| data | 252754 |
| padding | 1464 |
| unused | 643584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| CJ in the USA (1992)(Codemasters)[cr CSL].adf:VC | 1 | 185 | 3 |
| CJ in the USA (1992)(Codemasters)[cr CSL].adf:USA.DAT#unpacked | 1 | 4137 | 249 |
| CJ in the USA (1992)(Codemasters)[cr CSL].adf:bootblock | 1 | 9 | 1 |
| logged disk load from CJ in the USA (1992)(Codemasters)[cr CSL].adf boot-block load | 1 | 96 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| CJ in the USA (1992)(Codemasters)[cr CSL].adf:VC#unpacked | 1 | 39 | 1 |

## Cases handled

- cj in the usa (1992)(codemasters)[cr csl]/CJ in the USA (1992)(Codemasters)[cr CSL].adf:USA.DAT: Imploder Data (xfd)-packed, unpacked with ancient (222422 -> 406072 bytes)
- cj in the usa (1992)(codemasters)[cr csl]/CJ in the USA (1992)(Codemasters)[cr CSL].adf: the boot block reads 4096 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 11 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- cj in the usa (1992)(codemasters)[cr csl]/CJ in the USA (1992)(Codemasters)[cr CSL].adf:VC: crunched executable unpacked with ancient scan (IMP: File Imploder, 7890 -> 23500 bytes), 7 of 7 windows confirmed in reference RAM, loaded at an address: recovered as u14
- self-modifying code at an address (62 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (58 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-lgpwide) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (12 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (21 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500-unpk01)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (11 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (2 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (1 bytes change between runtime segment an address (play-rs-m1500-unpk01) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-lgpwide)): both forms recovered; writer: not identified statically (indirect store)
- cj in the usa (1992)(codemasters)[cr csl]/CJ in the USA (1992)(Codemasters)[cr CSL].adf: 1 logged loads cover 4096 bytes of the image
- cj in the usa (1992)(codemasters)[cr csl]/CJ in the USA (1992)(Codemasters)[cr CSL].adf:VC: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 23500 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 4608 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### CJ in the USA (1992)(Codemasters)[cr CSL].adf:VC

- `setup_stack_and_jump`: Initializes the stack pointer to a fixed offset from the start of memory, sets a global variable to point to the next routine, and triggers a system trap.
- `initialize_graphics_system`: Initializes graphics hardware registers including DMA control, interrupt settings, and color registers, then performs data decompression and jumps to a decoded address.
- `decode_compressed_data`: Decompresses compressed data from a source buffer to a destination buffer using a bit-based decoding algorithm with lookup tables.

### CJ in the USA (1992)(Codemasters)[cr CSL].adf:USA.DAT#unpacked

- `initialize_system`: Sets up hardware registers including DMA control and interrupt enable, clears multiple memory blocks, initializes global variables with specific values, and enters an infinite loop that processes game state transitions.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `initialize_graphics_subsystem`: Clears a memory block of 16 bytes starting at a fixed address, sets multiple global variables to specific values, configures blitter registers for graphics operations, and initializes DMA transfer parameters using a loop that processes four iterations.
- `copy_sprite_data_blocks`: Copies sprite data between multiple memory locations using specific offsets, configures blitter registers for graphics operations, and manages sprite animation states through global variables.
- `frag_move_add_lea_cmpi_beq_bsr_bra_rts`: Short code fragment that copies 15848 to a fixed memory address, then adds d0 to a fixed memory address, then copies d1 to a fixed memory address, then loads the address of a fixed memory address into a6, then copies 0 to a fixed memory address, then compares the memory at a0 with 255, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then returns.
- `update_tile_graphics`: Processes input bytes to update tile graphics in a bitmap buffer, handling different control characters and performing bit operations on multiple memory locations.
- `frag_move_clr_rts`: Short code fragment that copies 136 to a fixed memory address, then copies 1 to a fixed memory address, then clears a fixed memory address (3 times in a row), then copies 90216 to a fixed memory address, then returns.
- `handle_keyboard_input`: Reads keyboard serial data from CIA registers, processes the input through bit manipulation, and updates a global variable with the result while managing interrupt flags.
- `frag_cmpi_bne_move_addq_bsr_btst_beq_rt`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the last result was not zero, then copies a fixed memory address to d7, then adds 6 to d7, then calls another routine, then tests bit d7 of a fixed memory address, then branches if the last result was zero, then returns.
- `check_input_conditions`: Checks joystick input conditions by reading hardware registers, performs conditional jumps based on button states, and sets a global variable to either 1 or 0 depending on the input state.
- `frag_bsr_move_addq_btst_bne_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d7, then adds 6 to d7, then tests bit d7 of a fixed memory address, then branches if the last result was not zero, then returns, then copies 2 to a fixed memory address, then returns.
- `process_joystick_state`: Reads joystick data from hardware registers, evaluates button states using bitwise operations, and sets global variables to 0, 1, or 1 based on the joystick input conditions.
- `update_sprite_attributes`: Updates sprite attribute values based on conditional checks of global variables, then copies structured sprite data to multiple memory locations using calculated offsets.
- `frag_move_bra_2`: Short code fragment that copies 20057 to a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 22359 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 22339 to a fixed memory address, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `clear_screen_buffers`: Initializes screen buffer memory regions by setting multiple word values to zero and then iterates through a data structure until encountering a termination marker.
- `copy_sprite_data`: Copies structured sprite data from one memory location to another, processing multiple data elements with specific offsets and maintaining a loop counter for the operation.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `check_collision_state`: Evaluates collision detection states by checking byte values against a lookup table and updating flags based on comparison results and conditional branches.
- `frag_cmp_bne_move_rts`: Short code fragment that compares d1 with d0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 91140 to a fixed memory address, then returns.
- `frag_move_moveq_jmp`: Short code fragment that copies 1 to a fixed memory address, then loads 6 into d0, then jumps to another point in the code.
- `frag_cmpi_beq_clr_addq_rts`: Short code fragment that compares an indexed entry from a1 with 255, then branches if the last result was zero, then clears a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `initialize_dma_transfer`: Configures DMA and blitter registers for graphics transfer operations, sets up coprocessor pointers, and waits for vertical blanking intervals before completing initialization.
- `frag_cmpi_bne_dbra_rts`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the last result was not zero, then loops back while counting down d7, then returns.
- `update_score_display`: Copies a fixed memory address to a register, reads another memory location into a register, performs division and arithmetic operations on the register value, stores two bytes at specific memory locations with character values, and waits for vertical blanking before returning.
- `frag_move_bsr_lea_moveq_jsr_bra`: Short code fragment that copies 90118 to a fixed memory address, then calls another routine, then loads the address of a fixed memory address into a0, then loads 0 into d0, then loads 255 into d1, then calls another routine, then loads 4 into d0, then calls another routine, then jumps to another point in the code.
- `handle_game_state_transition`: Copies a fixed memory address to a register, compares a memory value with 12, branches if equal to execute one code path, otherwise executes another code path that waits for vertical blanking and calls multiple routines before returning.
- `initialize_game_state_2`: Sets up various game system registers and memory locations including DMA control, graphics parameters, and hardware interrupt configurations, then performs conditional state transitions based on input values.
- `initialize_game_objects`: Writes predefined values including words, long integers, and bytes to specific memory locations using indexed addressing with register d0, d1, or d2.
- `frag_lea_tst_beq_subq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then tests an indexed entry from a0, then branches if the last result was zero, then subtracts 1 from an indexed entry from a0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `validate_and_process_collision`: Loads a word value from a table using an index, compares it to a fixed value, and branches if the table value is greater or equal.
- `update_collision_flags`: Updates collision-related flags based on byte values from a table, then sets specific blitter registers for graphic operations.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then returns.
- `initialize_game_objects_2`: Writes predefined values to multiple global memory locations using offsets and registers, then calls another routine to perform additional setup operations.
- `initialize_coordinates`: Initializes coordinate data by loading values from a table into global variables, then branches to another routine for further processing.
- `initialize_graphics_system_2`: Initializes graphics hardware by setting up DMA control registers, configuring color registers, copying tile data to memory locations, and performing various game state initialization operations.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `copy_tile_data`: Copies tile data from a source table into multiple destination buffers, using a lookup index to determine which data to copy.
- `initialize_game_state`: Sets multiple global variables to specific values based on a lookup table indexed by a byte from memory, then clears certain memory locations if conditions are met.
- `clear_memory_blocks`: Writes zero bytes to a 1088-byte memory block starting at a specific address, then writes 10 bytes with ff values, followed by 64 bytes with zero values, and finally 16 bytes with ff values.
- `process_object_data`: Iterates through object data, reads values from memory locations, performs arithmetic operations on registers, and writes results to multiple global tables using indexed addressing with d3, d5, d6, and d7.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 9 into d5, then loads 0 into d6, then copies the memory at a1 (advancing a1) to d6, then compares d6 with d0, then branches if the last result was zero, then loops back while counting down d5, then loads 0 into d7, then returns, then loads 255 into d7, then returns.
- `validate_coordinates`: Checks if two coordinate values are within specified bounds after adjustments, returning zero if valid or negative one if invalid.
- `frag_moveq_lea_tst_beq_addq_dbra_rts`: Short code fragment that loads 0 into d7, then loads the address of a fixed memory address into a1, then loads 9 into d6, then tests the memory at a1 (advancing a1), then branches if the last result was zero, then adds 1 to d7, then loops back while counting down d6, then loads 255 into d7, then returns.
- `process_joystick_input`: Reads joystick data from hardware registers, stores it in global variables, then processes a series of memory locations using a loop with decrementing counters and conditional execution.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_moveq_move_btst_beq_rts`: Short code fragment that loads 0 into d7, then copies a fixed memory address to d7, then tests bit d7 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_move_addi_cmp_blt_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies an indexed entry from a6 to d6, then adds 10 to d6, then compares d6 with 18, then branches if the comparison was less, then returns.
- `frag_lea_move_subq_tst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies d2 to d3, then subtracts 8 from d3, then tests an indexed entry from a6, then branches if the last result was zero, then returns.
- `update_collision_data`: Writes specific values to memory locations based on register contents, copies a byte from one location to another, and sets a global variable to seven.
- `frag_move_subq_lea_tst_beq_rts`: Short code fragment that copies d2 to d5, then subtracts 4 from d5, then loads the address of a fixed memory address into a5, then tests an indexed entry from a5, then branches if the last result was zero, then returns.
- `validate_collision_data`: Processes bit manipulation operations on a global variable, performs conditional checks against memory addresses, and updates multiple global variables with specific values based on the bit test results.
- `update_game_parameters`: Decrements a byte value at an indexed memory location, writes specific long integers and words to various global memory locations using indexed addressing with register d5.
- `modify_game_parameters`: Updates several global variables with arithmetic operations, writes specific values to memory locations, modifies bytes in memory based on conditional logic, and adjusts counters in a global array.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `initialize_graphics`: Initializes blitter parameters and prepares graphic data for rendering by loading coordinate values and setting up memory addresses.
- `update_game_state_2`: Updates a global variable with a fixed value, writes bytes to multiple memory locations, and performs conditional operations based on a global counter.
- `initialize_object_state_2`: Sets a global flag to 1, initializes several data fields in tables based on index values from registers, and performs conditional updates to.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_cmpi_beq_bsr_bra`: Short code fragment that copies an indexed entry from a0 to d3, then copies an indexed entry from a1 to d4, then compares an indexed entry from a2 with 1, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `update_collision_state_3`: Loads a global variable, performs bitwise operations on its value, and conditionally updates multiple memory locations based on comparison results.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies 1 to an indexed entry from a2, then loads the address of a fixed memory address into a2, then copies 0 to an indexed entry from a2, then loads the address of a fixed memory address into a2, then copies 0 to an indexed entry from a2, then jumps to another point in the code.
- `initialize_object_state`: Sets a global flag to 1, initializes several data fields in tables based on index values from registers, and performs conditional updates to object properties before branching to another routine.
- `update_collision_state_4`: Loads values from tables based on index registers, performs arithmetic operations on word-sized data, and updates memory locations with computed results.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 1 to a fixed memory address, then jumps to another point in the code.
- `check_and_update_flag`: Compares a byte value at an indexed memory location with 1, and if not equal, updates another memory location with the value 3.
- `frag_cmp_beq_cmpi_tst_bne_move_lea_rts`: Short code fragment that compares d0 with 15, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `frag_subq_bra`: Short code fragment that subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_tst_bne_move_lea_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `frag_subq_bra_2`: Short code fragment that subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `update_collision_data_4`: Updates collision-related data in global structures based on input parameters and performs conditional modifications to object properties.
- `check_collision_bounds_2`: Tests object coordinates against boundary limits and updates collision data based on comparison results.
- `frag_cmpi_beq_addq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then adds 1 to a fixed memory address, then copies 3 to a fixed memory address, then returns.
- `update_stage_flags`: Updates stage-related flags and values based on comparisons with specific thresholds, then modifies global variables and table entries accordingly.
- `update_global_values_2`: Updates several global variables with specific 16-bit and 32-bit values based on indices from registers d1 and d2, then branches to another routine.
- `update_input_flag`: Updates a flag value in a global table based on input coordinates and performs a conditional branch based on another global variable's content.
- `clear_input_flag`: Clears a flag byte in a table and sets up blitter coordinates for screen rendering based on input values.
- `update_global_vars`: Writes specific 32-bit and 16-bit values to global variables at offsets calculated from register values, then branches to another routine.
- `reset_object_state`: Resets a global flag and initializes several data fields in tables based on index values from registers, then updates collision-related values and performs conditional state modifications depending on memory conditions.
- `update_collision_state_5`: Updates a collision-related value in a table based on conditions, then performs additional state updates and table modifications depending on the result.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_lea_move_cmpi_beq_bsr_cmp_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies an indexed entry from a0 to d3, then copies an indexed entry from a1 to d4, then compares an indexed entry from a2 with 1, then branches if the last result was zero, then calls another routine, then compares d7 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_lea_cmpi_bne_move_bra`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a2, then compares an indexed entry from a2 with 255, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies 96304 to an indexed entry from a0, then jumps to another point in the code.
- `update_collision_flags_4`: Updates collision-related flags and values based on global state and input parameters, then performs conditional operations on game object properties before returning.
- `initialize_game_state_4`: Initializes several game state variables and table entries based on conditions, then branches to another routine.
- `handle_collision_response_2`: Compares memory values at specific offsets, performs arithmetic operations on word values from different memory locations, and updates a global variable table with calculated results.
- `handle_collision_data`: Tests a bit in a global memory location and branches if clear.
- `frag_lea_cmpi_beq_move_rts`: Short code fragment that loads the address of a fixed memory address into a5, then compares an indexed entry from a5 with an address, then branches if the last result was zero, then loads the address of a fixed memory address into a3, then copies 1 to an indexed entry from a3, then loads the address of a fixed memory address into a3, then copies 1 to an indexed entry from a3, then returns.
- `update_collision_state`: Updates a collision state value based on comparisons with specific thresholds and increments it.
- `update_collision_data_3`: Loads a word value from memory location a2 plus d1 offset into d3, adds d3 to another memory location a1 plus d1 offset, tests the value in d3 for negative sign, and if negative branches to a specific address.
- `process_collision_result`: Calls another routine to validate tile collision data, performs arithmetic calculations on word values from memory locations, and updates multiple global variables with specific values based on the collision validation.
- `update_collision_flags_5`: Checks multiple conditions based on global variables and table lookups, updates coordinate values in memory, decrements a counter, and clears a global flag when certain criteria are met.
- `process_collision_validation`: Saves all general-purpose and address registers to stack, loads a memory address into a2 register, tests a byte value at a2 plus d0 offset for zero, and if zero branches to another routine before continuing with additional operations.
- `finalize_collision_processing`: Calls a routine to validate tile collision data, performs arithmetic calculations on word values from memory locations, and updates global variables with specific values based on the collision validation results.
- `frag_move_bsr_cmp_beq_lea_bra`: Short code fragment that copies an indexed entry from a0 to d3, then copies an indexed entry from a1 to d4, then calls another routine, then compares d7 with an address, then branches if the last result was zero, then loads the address of a fixed memory address into a2, then copies 1 to an indexed entry from a2, then jumps to another point in the code.
- `check_collision_tile`: Calculates coordinates using lookup tables, performs bit shifts and additions to form an address, then checks if the byte at that address equals one and returns accordingly.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `validate_collision_tile`: Calculates coordinates using lookup tables, performs bit shifts and additions to form an address, then checks if the byte at that address equals one or five and returns accordingly.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `check_collision_flag`: Reads a byte from a calculated address and checks if it equals one, returning early if true; otherwise it loads zero into a register and returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `load_and_compare`: Loads values from tables using index from register d1, performs arithmetic operations on the results, calculates an address in a5, and compares bytes at that address with values 1 and 5.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `validate_position_data`: Calculates new memory addresses by adding values from global tables to a base address, then compares byte values at those locations with specific constants.
- `tiny_moveq_rts_5`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `update_position_data`: Calculates a new position value using multiple table lookups and arithmetic operations, then stores the result back to a global table at an indexed offset.
- `frag_lea_subi_bra`: Short code fragment that loads the address of a fixed memory address into a5, then subtracts 8 from an indexed entry from a5, then jumps to another point in the code.
- `validate_tile_collision`: Checks specific byte values at offsets derived from table lookups and global variables, and updates a global variable table based on arithmetic operations with table entries.
- `tiny_moveq_rts_6`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `calculate_offset_value`: Performs arithmetic calculations with table values and shifts to compute an offset, then stores the result in a global variable table at an indexed location.
- `frag_lea_addi_bra`: Short code fragment that loads the address of a fixed memory address into a5, then adds 8 to an indexed entry from a5, then jumps to another point in the code.
- `frag_ori`: Short code fragment that merges 1 into d1, then merges 2 into d2, then merges 3 into d3, then merges 4 into d4, then merges 5 into d5, then merges 6 into d6, then merges 7 into d7.
- `check_collision_bounds`: Computes address offsets based on table values and performs boundary checks against specific memory locations, returning early if collision conditions are met.
- `tiny_moveq_rts_7`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `validate_movement_position`: Calculates memory addresses using table lookups and bit shifts, then validates that the target memory locations do not contain a specific byte value before returning.
- `tiny_moveq_rts_8`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `verify_object_state`: Computes memory addresses from table values and performs multiple comparisons against specific byte values at those locations, returning early if any match is found.
- `tiny_moveq_rts_9`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `prepare_memory_access`: Sets up memory access parameters using bit shifts and table lookups, then calls another routine to validate the accessed memory locations before continuing.
- `frag_tst_bne_ori_rts`: Short code fragment that tests the memory at a5, then branches if the last result was not zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then tests the memory at an offset from a5, then branches if the last result was not zero, then merges 0 into d7, then returns.
- `frag_ori_rts`: Short code fragment that merges an address into d7, then returns.
- `frag_moveq_move_addq_lea_cmpi_beq_rts`: Short code fragment that loads 0 into d7, then copies d0 to d7, then adds 2 to d7, then loads the address of a fixed memory address into a6, then compares an indexed entry from a6 with 1, then branches if the last result was zero, then returns.
- `frag_lsl_lea_cmpi_beq_move_rts`: Short code fragment that shifts d7 left by 2, then loads the address of a fixed memory address into a6, then compares an indexed entry from a6 with an address, then branches if the last result was zero, then loads the address of a fixed memory address into a6, then copies 0 to an indexed entry from a6, then returns.
- `initialize_object_parameters`: Writes multiple predefined values to global memory locations including function pointers, byte values, and word values based on calculated offsets.
- `frag_addi_move_rts`: Short code fragment that adds 22 to d6, then copies d6 to an indexed entry from a4, then copies 10 to an indexed entry from a6, then returns.
- `update_position_and_clear_flag`: Updates a position value in a table using values from another table, then clears a flag in a global variable if a condition is met.
- `frag_move_sub_add_addi_tst_bmi_cmp_bge`: Short code fragment that copies an indexed entry from a0 to d7, then subtracts a fixed memory address from d7, then adds a fixed memory address to d7, then adds 24 to d7, then tests d7, then branches if the last result was negative, then compares d7 with 352, then branches if the comparison was greater or equal, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 0 to an indexed entry from a1, then returns.
- `update_object_state`: Updates an object's state by modifying counters and coordinates based on table lookups, then performs boundary checks and blitter setup before branching to a collision detection routine.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a4, then copies an address to an indexed entry from a4, then jumps to another point in the code.
- `check_tile_collision`: Loads word values from two tables using index registers, tests a byte value at an address with the index register, and branches to another routine if the byte is zero.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `setup_game_object_data`: Writes a series of predefined values to various global memory locations including long integers, bytes, and words, then returns immediately.
- `initialize_object_data_a`: Writes predefined values to multiple locations in memory tables including word and long integer values, then branches to another initialization routine.
- `initialize_object_data_b`: Writes predefined values to multiple locations in memory tables including word and long integer values, then branches to another initialization routine.
- `initialize_game_data`: Writes predefined values including words, bytes, and a long integer to global memory locations using offsets indexed by register contents, then branches to another routine.
- `write_game_data`: Writes predefined values including words, bytes, and long integers to global memory locations using offsets derived from register contents, then branches to another routine.
- `initialize_object_data_e`: Writes predefined values to multiple locations in memory tables including word and long integer values, then calls another initialization routine, followed by additional memory writes and returns.
- `update_collision_flags_2`: Tests a byte value at a specific offset, updates collision-related flags based on the result, and performs conditional operations including setting values in global variables and modifying memory locations.
- `frag_bsr_bra_6`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_tst_beq_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bsr_tst_beq_rts_2`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `configure_object_attributes`: Writes multiple predefined values to global memory locations including long integers, bytes, and words, then returns immediately.
- `update_timer_and_state`: Loads a value from a table into a global variable, increments another global variable, and updates a counter at a specific offset based on a conditional check.
- `update_game_state_3`: Updates internal game state variables based on conditional checks and increments counters.
- `update_position_flag`: Loads coordinate data from tables based on index values, processes byte offsets, and prepares blitter settings for graphic operations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `write_game_data_2`: Writes predefined values including words, bytes, and long integers to global memory locations at offsets derived from register contents, then calls another routine and writes additional data to more global memory locations.
- `write_global_values`: Writes predefined 16-bit and 32-bit values to multiple global memory locations using indexed addressing, then calls another routine before writing additional values and returning.
- `frag_clr_lea_tst_beq_move_subq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a6, then tests an indexed entry from a6, then branches if the last result was zero, then copies 1 to a fixed memory address, then subtracts 1 from an indexed entry from a6, then returns.
- `frag_bsr_tst_beq_rts_3`: Short code fragment that calls another routine (2 times in a row), then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bsr_tst_beq_rts_4`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_moveq_lea_tst_beq_subq_bra`: Short code fragment that loads 0 into d3, then loads 0 into d4, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then tests an indexed entry from a1, then branches if the last result was zero, then subtracts 1 from an indexed entry from a1, then jumps to another point in the code.
- `update_position_and_validate`: Updates position coordinates based on stored values and performs validation checks on tile positions.
- `process_coordinate_validation`: Performs several arithmetic operations on values from memory locations, compares them with thresholds, and resets a counter if conditions are met.
- `load_and_process_coordinates`: Loads coordinate data from tables based on index values, processes byte offsets, and prepares blitter settings for graphic operations.
- `process_input_and_update`: Initializes various data fields with specific values, performs a loop operation using a counter, manipulates a register value through bitwise operations, and updates memory locations based on the result of a conditional test.
- `frag_eori_bra`: Short code fragment that exclusive-ors 1 into d6, then jumps to another point in the code.
- `frag_bsr_tst_beq_rts_5`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_bsr_tst_beq_rts_6`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `reset_flag_and_update`: Resets a flag in a table and updates a word value in another table based on conditions.
- `update_graphics_data`: Loads coordinate values from tables based on index values, processes byte offsets, and prepares blitter settings for graphic operations.
- `initialize_graphics_settings`: Sets up blitter parameters and graphic coordinates based on input values, then performs conditional updates to global state variables before branching to another code section.
- `frag_move_bra_6`: Short code fragment that copies 65533 to an indexed entry from a3, then jumps to another point in the code.
- `update_position_and_velocity`: Updates position data based on velocity values from a table and increments a counter, then checks conditions to modify global variables and perform bitblit operations.
- `frag_bsr_bra_7`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_position_and_status`: Updates position data based on table lookups and increments a counter, then checks conditions to modify global variables and perform bitblitting operations.
- `frag_bsr_cmp_beq_bra`: Short code fragment that calls another routine, then compares d7 with an address, then branches if the last result was zero, then jumps to another point in the code.
- `clear_and_update_coordinates`: Clears two word values in tables and updates a coordinate value based on table lookups, then performs blitter setup operations using the updated coordinate.
- `initialize_object_data`: Writes predefined values to multiple memory locations using indexed addressing modes, then calls another routine for additional initialization.
- `update_global_variables`: Writes multiple values including words and longs to global memory locations using indexed addressing, then performs a bitwise operation on a counter before storing the result back to another global variable.
- `frag_eori_bra_2`: Short code fragment that exclusive-ors 1 into d6, then jumps to another point in the code.
- `frag_bsr_tst_beq_rts_7`: Short code fragment that calls another routine (4 times in a row), then tests a fixed memory address, then branches if the last result was zero, then returns.
- `increment_and_wrap`: Increments a byte value at a calculated offset, wraps it to seven bits, and stores it back.
- `decrement_and_process`: Decrements a value at a calculated offset in memory, then processes coordinate data using table lookups and arithmetic operations before storing results.
- `adjust_and_store_value`: Processes a coordinate difference by applying arithmetic operations and bit shifts, then stores the result at an indexed memory location.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `update_sprite_data`: Updates sprite position and state data based on input coordinates and performs bit manipulation on movement values.
- `initialize_blitter_parameters`: Sets up blitter parameters for graphic operations using values from global tables and coordinate data, then initiates multiple blitter operations with calculated addresses and sizes.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then returns.
- `update_collision_flags_3`: Toggles a byte value in a table based on a dynamic index, then decrements a word value in another table before performing several conditional updates to global variables and table entries.
- `frag_tst_beq_moveq_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then loads 60 into d6, then calls another routine, then jumps to another point in the code.
- `load_and_process_coordinates_2`: Loads coordinate data from tables using an index, processes byte offsets, and prepares blitter settings for graphic operations.
- `frag_bsr_bra_8`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_game_state`: Writes various values to memory locations calculated using register contents as offsets, and then returns.
- `update_collision_state_2`: Updates a collision state value in a table based on index, then performs coordinate calculations and blitter setup for graphic operations.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `initialize_table_entries`: Writes various constant values to memory locations indexed by register d1, and writes zero bytes to locations indexed by register d0, then returns.
- `process_data_with_loop`: Performs a loop that doubles a value and applies a bitwise XOR operation when certain conditions are met, then stores the result in a global variable.
- `frag_mulu_clr_swap_move_movem_rts`: Short code fragment that multiplies d6 by d5 (unsigned), then clears d6, then swaps the halves of d6, then copies d6 to a fixed memory address, then restores saved registers from the stack, then returns.
- `initialize_game_state_3`: Initializes game state variables and performs conditional checks based on global flags.
- `check_and_update_flags`: Tests multiple global variables and updates flags based on their values, then stores a zero byte at a specific memory location before returning.
- `copy_and_compare`: Copies a word value from one table to another, subtracts a constant from the difference, and conditionally stores a zero byte based on the comparison result.
- `frag_move_bra_7`: Short code fragment that copies 1 to an indexed entry from a1, then jumps to another point in the code.
- `add_two_values_to_positions`: Adds corresponding values from two memory locations to positions in two other memory locations, then returns.
- `accumulate_halved_values`: Halves a value from one memory location and adds it to corresponding positions in two other memory locations, then returns.
- `frag_lea_subq_beq_rts`: Short code fragment that loads the address of a fixed memory address into a6, then subtracts 1 from an indexed entry from a6, then branches if the last result was zero, then returns.
- `update_memory_with_shifted_value_2`: Loads a byte value from a table using an index, shifts the value left by two bits, and stores the result in another table.
- `update_memory_with_shifted_value`: Increments a byte value, uses it as an index to fetch a long word from a table, shifts it left by two bits, and stores the result in another memory location.
- `validate_and_reset_counter`: Performs several arithmetic operations on values from memory locations, compares them with thresholds, and resets a counter if conditions are met.
- `frag_lea_addq_moveq_move_cmp_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds 1 to an indexed entry from a0, then loads 0 into d7, then loads 0 into d6, then copies an indexed entry from a0 to d7, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to d6, then compares d7 with d6, then branches if the last result was zero, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 0 to an indexed entry from a0, then loads the address of a fixed memory address into a0, then copies 255 to an indexed entry from a0, then returns.
- `update_global_variables_with_constants`: Loads constant values into global variables, calls another routine to process these values, and stores the result in another global variable.
- `frag_move_lea_cmpi_beq_moveq_rts`: Short code fragment that copies a6 to d7, then loads the address of a fixed memory address into a5, then compares an indexed entry from a5 with an address, then branches if the last result was zero, then loads 0 into d7, then returns.
- `validate_and_copy_data`: Validates arithmetic operations on memory values against thresholds, and if conditions are met, copies data between memory locations and updates counters.
- `tiny_moveq_rts_10`: Small routine of 2 instructions that loads 0 into d7, then returns.
- `update_position_data_2`: Loads word values from two global variables, passes them to another routine, stores a value from a register to two global variables, then repeats the process with different global variable offsets.
- `frag_move_lea_cmpi_beq_moveq_rts_2`: Short code fragment that copies a6 to d7, then loads the address of a fixed memory address into a5, then compares an indexed entry from a5 with an address, then branches if the last result was zero, then loads 0 into d7, then returns.
- `update_collision_data_2`: Calculates collision boundaries using multiple memory offsets and compares them against threshold values, then stores a specific value in a global table and copies byte data between memory locations.
- `tiny_moveq_rts_11`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `frag_move_lea_tst_bmi_bne_add_bra`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a6, then tests d6, then branches if the last result was negative, then tests d6, then branches if the last result was not zero, then copies an indexed entry from a6 to d7, then adds d7 to a fixed memory address, then jumps to another point in the code.
- `update_collision_data_5`: Loads a value from a table using an index, stores it in another table, and updates collision-related parameters based on the stored value.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a fixed memory address into a2, then copies an address to an indexed entry from a2, then jumps to another point in the code.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_move_bsr_tst_bne_bra`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then calls another routine, then copies d6 to a fixed memory address, then copies d7 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then calls another routine, then copies d6 to a fixed memory address, then copies d7 to a fixed memory address, then returns.
- `handle_collision_response`: Performs boundary checks with adjusted thresholds and updates a counter in a global table when conditions are met, then decrements another counter and returns.
- `tiny_moveq_moveq_rts`: Small routine of 3 instructions that loads 0 into d6, then loads 0 into d7, then returns.
- `initialize_graphics_data`: Initializes multiple data fields in global tables using shift operations on input values, sets specific byte values at calculated offsets, and updates a word value based on comparison results.
- `update_graphics_settings`: Updates graphic-related parameters in multiple tables based on index values from registers, then performs conditional operations including decrementing a counter and calling another routine.
- `reset_memory_slot`: Clears a memory location in a global table, checks a condition in another table, and if the condition is not met, copies data from one table to another based on a byte value.
- `validate_tile_position`: Calculates coordinates using memory offsets and shift operations, then checks a specific memory location for a particular value and returns immediately if the condition is not met.
- `tiny_moveq_rts_12`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `validate_tile_position_v2`: Performs similar coordinate calculations as routine R5 but with different memory offsets, then checks a specific memory location for a particular value and returns immediately if the condition is not met.
- `tiny_moveq_rts_13`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `adjust_scroll_parameters`: Updates scroll position values in global variables by performing arithmetic operations on memory values, with bounds checking and clamping to prevent overflow or underflow.
- `frag_cmpi_ble_move_tst_bpl_bra`: Short code fragment that compares a fixed memory address with 1728, then branches if the comparison was less or equal, then copies 1728 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not negative, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmp_bgt_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater, then copies d0 to a fixed memory address, then returns.
- `update_animation_values_2`: Processes animation parameters by calculating a new value based on memory addresses, performs arithmetic operations including bit shifts and subtractions, and updates global variables related to animation timing and state.
- `frag_bsr_tst_beq_subq_bpl_clr_addq_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then subtracts 3 from a fixed memory address, then tests a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then adds 3 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_ble_move_bra`: Short code fragment that calls another routine, then adds 3 to a fixed memory address, then compares a fixed memory address with 1728, then branches if the comparison was less or equal, then copies 1728 to a fixed memory address, then adds 3 to a fixed memory address, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `update_frame_counters`: Loads a value from a global variable, compares it with values at multiple memory locations, updates some of those locations based on the comparisons, and then calls another routine to process animation values.
- `frag_cmp_ble_cmpi_beq_addq_rts`: Short code fragment that compares d0 with a fixed memory address, then branches if the comparison was less or equal, then compares a fixed memory address with 1, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `update_animation_values`: Loads animation parameters from global memory locations, calls another routine to process these values, then stores the results back to global memory locations based on conditional checks.
- `frag_move_sub_tst_bmi_rts`: Short code fragment that copies a fixed memory address to d1, then subtracts d0 from d1, then tests d1, then branches if the last result was negative, then copies a fixed memory address to d0, then returns.
- `setup_blitter_parameters`: Configures blitter hardware registers with specific values, calculates memory addresses for source and destination data, and sets up multiple blitter operations with different parameters.
- `swap_and_update_pointers`: Swaps pointer values between global variables, copies data from one memory location to multiple destinations, and updates coordinate values with incremental offsets.
- `configure_blitter_coordinates`: Sets up blitter coordinates and memory offsets based on input values, configures multiple blitter registers with specific modulo and address values, and performs graphics operation setup for display rendering.
- `configure_blitter_operations`: Sets up multiple blitter registers with specific values based on input parameters and performs memory address calculations for graphics operations.
- `setup_blitter_operations`: Configures multiple blitter registers with specific values based on input parameters and performs memory address calculations for graphics operations.
- `update_global_values`: Loads a constant into a register, calls another routine, applies bitwise and with seven, decrements the value, adds the result to two global variables at different offsets, then repeats the same operations twice.
- `initialize_sprite_data`: Initializes sprite data by writing predefined byte patterns to memory locations, then conditionally copies data from one buffer to another based on a global variable value.

### CJ in the USA (1992)(Codemasters)[cr CSL].adf:bootblock

- `frag_move_jsr_clr_jmp`: Short code fragment that copies 4096 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 5632 to the memory at an offset from a1, then calls another routine, then clears the memory at an offset from a1, then copies 9 to the memory at an offset from a1, then calls another routine (2 times in a row), then jumps to another point in the code.

### logged disk load from CJ in the USA (1992)(Codemasters)[cr CSL].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `frag_move_bra_8`: Short code fragment that copies a fixed memory address to a fixed memory address, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_eor_pea_move_lea`: Short code fragment that exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0.
- `frag_move_subq_bne`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d0, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `xor_memory_blocks`: XORs data in two memory blocks with a counter value and stores the result back to the blocks, updates a global variable pointer, and checks if the result matches a specific value before calling another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `memmove_and_rte`: Copies memory from one location to another with potential backward or forward direction based on address comparison, zero-fills additional memory, restores a value from a register to an exception frame, and returns using the rte instruction.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_encryption_state`: Updates two values in a data structure using XOR operations with a calculated sum, then checks if the updated value matches a specific constant and calls another routine if so.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_addq_andi_rte`: Short code fragment that restores saved registers from the stack, then adds 4 to a7, then masks the top of the stack with 32767, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_jsr_movem_rte`: Short code fragment that branches if the last result was not zero, then calls the routine whose address is in a2, then restores saved registers from the stack, then returns from the exception.
- `update_obfuscated_value_2`: Performs XOR operations on two longwords in a structure using a data register, calculates a value using multiple registers and stack values, and adds the result to a longword at an offset in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_addq_andi_rte`: Short code fragment that restores saved registers from the stack, then adds 4 to a7, then masks the top of the stack with 32767, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_jsr_movem_rte_2`: Short code fragment that branches if the last result was not zero, then calls the routine whose address is in a2, then restores saved registers from the stack, then returns from the exception.
- `update_obfuscated_value`: Performs XOR operations on two longwords in a structure using a data register, calculates a value using multiple registers and stack values, and adds the result to a longword at an offset in the structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_eor_rte`: Short code fragment that adds d6 to d0, then adds d6 to d1, then exclusive-ors d1 into d6, then exclusive-ors d2 into d6, then exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then adds d6 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_eor_add_rte`: Short code fragment that exclusive-ors d1 into d6, then exclusive-ors d2 into d6, then exclusive-ors d6 into the memory at a6, then exclusive-ors d6 into the memory at an offset from a6, then adds d6 to a fixed memory address, then returns from the exception.

### CJ in the USA (1992)(Codemasters)[cr CSL].adf:VC#unpacked

- `frag_lea_move_rts_4`: Short code fragment that loads the address of a location in the code into a0, then copies d0 to the memory at an offset from a0, then returns.
