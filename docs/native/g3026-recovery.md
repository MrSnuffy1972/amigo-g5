# Game 3026 (Carcharodon - White Sharks): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03026). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (921776 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 22 raw-word lines |
| Functions named and described | pass, 183 of 183 named (0 author symbols), 183 of 183 described (87 by rule, 91 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1521 of 1521 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5936 of 5937 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5851 |
| code | 20892 |
| data | 799601 |
| padding | 200 |
| unused | 95232 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Carcharodon - White Sharks.adf:bootblock | 1 | 62 | 6 |
| logged disk load from Carcharodon - White Sharks.adf boot-block load | 1 | 249 | 8 |
| logged disk load from Carcharodon - White Sharks.adf boot-block load | 1 | 163 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5463 | 167 |

## Cases handled

- Carcharodon - White Sharks/Carcharodon - White Sharks.adf: custom-format (non-DOS) disk, 1571 non-empty blocks: matched against track-loaded segments
- Carcharodon - White Sharks/Carcharodon - White Sharks.adf: the boot block reads 1024 bytes from disk offset 366592 to an address (found statically); recovered as a unit
- Carcharodon - White Sharks/Carcharodon - White Sharks.adf: the boot block reads 5632 bytes from disk offset 800256 to an address (found statically); recovered as a unit
- runtime segment an address: 1521 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 6 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 displacement, 1 branch displacement, 1 immediate+address, 1 immediate
- Carcharodon - White Sharks/Carcharodon - White Sharks.adf: 2 logged loads cover 6656 bytes of the image
- Carcharodon - White Sharks/Carcharodon - White Sharks.adf: blocks 2-715 (bytes 1024-366592) hold a BK: ByteKiller stream (365568 -> 72040 bytes)
- Carcharodon - White Sharks/Carcharodon - White Sharks.adf: blocks 718-1562 (bytes 367616-800256) hold a BK: ByteKiller stream (432640 -> 32430 bytes)
- 1 executed PCs start inside another executed instruction (overlapping-instruction idiom): decoded and counted as instruction starts

## Cracktros (kept, not protection)

- none

## Copy protection found

- `frag_clr_lea_cmpa_bne_jmp` (bootblock): Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory just below a0 (moving a0 down), then compares a1 with a0, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code. Kind: disk hardware check. Pass path: lea an address,a0; cmpa an address,a1; bne an address; jmp an address.
- `update_input_state` (Carcharodon - White Sharks.adf boot-block load +an address to an address (1024 bytes)): Updates input state by manipulating bits in hardware registers related to joystick/mouse input. Kind: disk hardware check. Pass path: The routine reads from CIAB_PRB and manipulates bits to check for specific hardware state, likely a track or sector validation check. When the check passes (i.e., the expected bit pattern is read), the code continues normally; otherwise, it.

## Functions


### Carcharodon - White Sharks.adf:bootblock

- `initialize_dma_structure_2`: Sets specific values in a structure pointed to by a1, including a word at offset 28 and multiple longwords at offsets 36, 40, and 44.
- `frag_move_lea_moveq_dbra_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then loads 127 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_memory_blocks`: Clears a memory block starting at address 8192 and copies data from a fixed address to 8192, repeating this process 255 times using a loop with dbra instruction.
- `frag_move_bra`: Short code fragment that copies 32767 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_lea_cmpa_bne_jmp`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then clears the memory just below a0 (moving a0 down), then compares a1 with a0, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `initialize_dma_structure`: Sets specific values in a structure pointed to by a1, including a word at offset 28 and multiple longwords at offsets 36, 40, and 44.

### logged disk load from Carcharodon - White Sharks.adf boot-block load

- `process_data_blocks`: Processes data blocks by performing bitwise operations on longword values from two memory locations, shifting and combining them with masks.
- `combine_masked_shifted_values`: loads two longwords from a buffer, masks both with d7, shifts the first left by one bit, and returns the bitwise OR of the results.
- `update_input_state`: Updates input state by manipulating bits in hardware registers related to joystick/mouse input.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `set_bits_and_loop`: Clears bits 1 and 0 of a byte at the address in a1, sets bit 0 of that same byte, and executes a loop that decrements d0 from 3584 to zero.
- `decode_shark_data`: Reads compressed data from a buffer, decompresses it using a bit reader, and writes decoded bytes to a destination buffer while updating a checksum.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Carcharodon - White Sharks.adf boot-block load

- `rotate_and_store`: Performs a bitwise right rotation on a longword value and stores specific parts of the result into memory locations, with operations that involve shifting and masking of data.
- `process_data_blocks_2`: Processes data blocks by performing bitwise operations on longword values from two memory locations, shifting and combining them with masks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_shark_states`: Processes bit flags from a global variable to update shark behavior states and timers, setting specific values in multiple memory locations based on which bits are active.
- `compute_and_store_flags`: Calculates shifted and combined bit patterns from a global variable, stores the results in two memory locations, and updates another global variable with inverted bitwise AND operation.
- `update_shark_data`: Updates shark-related data structures based on global state flags, writing coordinates, dimensions, and status values to memory locations offset from a6.
- `initialize_structure_pointers`: Sets up multiple pointers in a data structure to reference different offsets of the same base address, then jumps to a calculated location.
- `update_shark_flags`: Updates shark-related flags and state variables based on global conditions, including bit manipulation and conditional increments.
- `fill_and_or_data`: Fills arrays with computed values based on input parameters and performs bitwise OR operations on data from another array.
- `initialize_shark_data_6`: Initializes multiple global variables with specific values, clears memory regions, and performs iterative operations on data tables before setting up rendering parameters.
- `manage_game_loop`: Contains nested loops that repeatedly call other routines while checking a global variable's bit 7 status, with the outer loop continuing while the bit is set and the inner loop continuing while the bit is clear.
- `frag_lea_move_moveq_andi_addi_lsr_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then loads 6 into d1, then copies d0 to d2, then masks d2 with 15, then adds 38 to d2, then copies d2 to the memory just below a0 (moving a0 down), then shifts d0 right by 4, then loops back while counting down d1, then returns.
- `update_game_state_variables`: Updates various game state variables based on conditional checks involving input values and bit testing, with multiple branching paths.
- `update_shark_position`: Updates shark rendering data by calculating coordinates and storing them in a table, while managing counters and flags based on position checks.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `set_graphics_parameters`: Writes a series of predefined 16-bit values to specific offsets in a graphics data structure.
- `copy_animation_data`: Copies animation data from a source table to a destination buffer based on a global variable condition, with a loop that processes 32 words.
- `setup_rendering_data`: Calculates rendering coordinates and sets up memory locations with computed values, performing multiple conditional checks on bit flags.
- `frag_move_addi_btst_bne_rts`: Short code fragment that copies 7682 to the memory at an offset from a6, then adds 78848 to d1, then tests bit 6 of the memory at an offset from a6, then branches if the last result was not zero, then copies d1 to the memory at an offset from a6, then copies 7682 to the memory at an offset from a6, then returns.
- `frag_lea_clr_move_eor_dbra_bra_rts`: Short code fragment that loads the address of a location in the code into a0, then clears d0, then copies an address to d1, then loads the address of the memory at an offset from a0 into a0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies 17559 to d0, then jumps to another point in the code, then returns.
- `compute_and_store_coordinates`: Computes coordinate values based on input parameters and stores them in a data structure at specific memory offsets.
- `process_input_and_update_state`: Processes input values, performs calculations, and updates state variables in a graphics or rendering data structure.
- `update_game_state`: Loads a word value from memory location 520, performs XOR and subtraction operations on it, stores the result back, and updates multiple global variables based on conditional checks and counter decrements.
- `manage_timers_and_states`: Manages multiple timers and game states by decrementing counters and updating various flags based on conditions.
- `process_shark_entries`: Processes shark data entries by checking coordinate boundaries and calling a routine to compute and store coordinates, then advances to the next entry in a table.
- `update_bcd_counters`: Performs BCD subtraction on two global variables and updates a counter based on the result, clearing the counter if certain conditions are met.
- `update_shark_positions_3`: Processes shark object data including position coordinates, movement parameters, and collision detection with boundaries.
- `frag_lea_move_tst_bmi_dbra_rts_2`: Loads the address of a fixed memory address into a3, then copies 29 to d7, tests the memory at an offset from a3, and performs loop iterations with dbra.
- `process_counters`: Loads a word value from memory location 610 into a register, iterates through a data structure by incrementing a pointer, decrements values at specific offsets, and calls other routines when counters reach zero.
- `frag_lea_moveq_add_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 23 into d1, then loads 0 into d0, then adds the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `update_object_data`: Updates object data in a structure with input values, performs loop iterations to copy data, and modifies specific byte values.
- `update_shark_data_3`: Updates shark object data with position coordinates and calculates movement parameters based on global variables and input values, then stores the results in a structured memory block.
- `initialize_render_data`: Clears multiple global variables to zero, sets specific variables to 65535, writes zeros to a memory block, loads addresses from a table, and performs an indirect jump through a calculated address.
- `frag_lea_move_tst_bmi_movem_bsr_dbra_rt`: Short code fragment that loads the address of a fixed memory address into a0, then copies 29 to d5, then tests the memory at a0, then branches if the last result was negative, then copies several registers to or from memory, then calls another routine, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d5, then returns.
- `update_shark_state`: Increments a global counter and updates a status variable based on conditions, then returns.
- `frag_move_tst_bmi_dbra_rts`: Loads the address of a fixed memory location into a4, tests a bit in a global variable, sets specific word values in the global structure, and compares addresses with a5.
- `check_shark_status`: Tests multiple global variables and object states to determine if shark-related actions should be performed, updating timers and calling object update routines based on conditions.
- `dispatch_shark_action`: Tests several global variables for specific conditions, performs bit tests on memory locations, and executes an indirect jump to a function pointer based on a value loaded from memory location 342.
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
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `update_shark_collision`: Checks collision status of shark objects against a global variable, updates a counter in a structure if collision is detected, and modifies a byte value in another structure based on a condition.
- `frag_tst_bne_move_subi_bpl_clr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then subtracts 105 from d2, then subtracts 57 from d3, then tests d3, then branches if the last result was not negative, then clears d3, then jumps to another point in the code.
- `frag_cmpi_blt_move_movea_bra`: Short code fragment that compares d3 with 143, then branches if the comparison was less, then copies 143 to d3, then copies the memory at an offset from a0 to a2, then copies a fixed memory address to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Returns to the caller immediately without doing anything.
- `update_shark_state_3`: Reads coordinates from a structure, adjusts them with fixed values, calls a routine to update object data, stores the value 5 at offset 13 of a structure, and sets a global variable to 7 before returning.
- `update_object_positions`: Loads coordinates from memory, performs arithmetic operations on them, calls another routine with calculated values, and stores specific word values at offsets in a structure before setting a counter to 27.
- `update_shark_positions_2`: Updates shark object positions by calculating offsets from coordinates, calling a position update routine with these values, and storing specific word values in the object data structure.
- `check_and_update_flag`: Tests a word value at offset 122 in a global structure and branches to an earlier instruction if the value is non-zero.
- `find_and_modify_object`: Searches through an array of objects to find one matching criteria, then either decrements a counter or increments a value in the found object.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32768 to d0, then copies 1279 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then loads the address of a fixed memory address into a0, then copies 767 to d1, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (subi.b, subi.b, subi.b) and then falls through into the code that follows, with no return of its own.
- `initialize_shark_data_7`: Initializes shark-related data structures by copying word values from a source buffer to destination arrays, calculating array indices based on input parameters, and updating multiple data tables.
- `initialize_structure_data`: Copies word values from a source buffer to a destination structure, calculates array indices based on input parameters, and updates multiple memory locations with computed values from lookup tables.
- `initialize_graphics_data`: Writes fixed 16-bit values to specific offsets in a structure pointed to by a6, initializing graphics-related parameters.
- `update_animation_state`: Updates an animation counter based on comparison results and performs arithmetic operations to calculate array indices for data storage.
- `frag_tst_bne_movea_move_add_lea_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to a0, then copies a0 to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then adds d0 to d0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_move_bsr`: Short code fragment that jumps to another point in the code, then copies the memory at a0 (advancing a0) to a fixed memory address, then calls another routine, then jumps to another point in the code, then calls another routine, then jumps to another point in the code.
- `frag_move_cmpi_ble_subi_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then compares d0 with 1000, then branches if the comparison was less or equal, then subtracts 2000 from d0, then copies 65535 to a fixed memory address, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_clr_bra_moveq`: Short code fragment that copies d0 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at a0 (advancing a0) to a fixed memory address, then jumps to another point in the code.
- `frag_move_beq_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies d0 to a fixed memory address, then branches if the last result was zero, then copies 63000 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_rts`: Short code fragment that copies 62090 to the memory at an offset from a6, then jumps to another point in the code, then copies a0 to a fixed memory address, then returns.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `update_random_sequence_2`: Reads a 16-bit value from a memory location, tests if it's negative, and if so calls another routine before returning.
- `update_random_sequence`: Updates a pseudo-random number sequence by calculating differences between global variables and table values, increments counters in a table, and copies data from input structures to output buffers.
- `frag_move_btst_bne_rte`: Short code fragment that copies 8 to the memory at an offset from a6, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then returns from the exception.
- `process_keyboard_input`: Reads from hardware keyboard registers, modifies control bits, and stores processed bit patterns to specific memory locations.
- `process_input_byte`: Reads a byte from a global variable, clears the variable, and based on its value, either sets a specific flag or dispatches to different routines using a jump table.
- `decrement_counter_and_dispatch`: Loads two bytes from a memory location, decrements the second byte, and if it's still positive stores it back.
- `decrement_counter_and_dispatch_2`: Loads two bytes from a memory location, decrements the second byte, and if it's still positive stores it back.
- `decrement_shark_count`: Loads a byte value from a table, decrements it, and stores the result back to the same location.
- `dispatch_render_operation`: Loads byte values from a memory location, decrements a counter, updates a global variable with a fixed value, and performs a jump through an indexed table to execute different code paths.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 7 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 9 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_tst_beq_addi_clr_rts`: Short code fragment that copies 10 to a fixed memory address, then copies 700 to a fixed memory address, then copies 12 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then adds 6 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 8 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies 4 to a fixed memory address, then copies 140 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 5 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 11 to a fixed memory address, then copies 600 to a fixed memory address, then returns.
- `frag_move_rts_9`: Short code fragment that copies 6 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_10`: Short code fragment that copies 2 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `frag_move_rts_11`: Short code fragment that copies 12 to a fixed memory address, then copies 700 to a fixed memory address, then returns.
- `validate_and_update_counter`: Performs conditional checks on a value, updates a counter, and executes a loop that modifies memory based on test results.
- `frag_lea_ext_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then sign-extends d0, then copies 40 to an indexed entry from a1, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then copies 50 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 65488 to a fixed memory address, then copies 3 to a fixed memory address, then calls another routine, then returns.
- `check_shark_conditions`: Tests multiple global variables and bits to determine if specific shark behaviors should be activated, updating counters and coordinates based on conditional logic.
- `check_shark_conditions_2`: Tests multiple global variables and bits to determine if specific shark behaviors should be activated, updating counters and coordinates based on the results.
- `frag_lea_move_tst_bmi_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 21 to d5, then tests the memory at an offset from a0, then branches if the last result was negative, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d5, then returns.
- `copy_and_process_data_block`: Validates input values, sets a flag, copies data from one location to another using a loop, and stores additional processed values in a structure.
- `copy_pattern_data_loop`: Processes data in a loop by calling a copy routine multiple times with different parameters, handles conditional logic based on global variables, and performs byte copying operations from lookup tables to memory locations.
- `copy_pattern_data`: Uses an index to access a lookup table, calculates memory addresses, and performs a loop to copy byte data from one location to another.
- `update_shark_state_2`: Updates shark state variables based on input conditions and memory values, managing counters and flags related to shark behavior and rendering context.
- `setup_render_parameters`: Calculates various values based on input parameters, updates a structure with computed coordinates, dimensions, and memory pointers for rendering.
- `configure_render_settings`: Processes input values to calculate coordinates and dimensions, then updates a structure with calculated values for rendering configuration.
- `initialize_render_context`: Calculates render parameters from input data, updates memory locations with computed values, and sets up rendering context variables in a structure.
- `initialize_shark_data`: Processes shark position and size data from a source table, writes transformed coordinates and flags to multiple destination tables, and updates global pointers during initialization.
- `initialize_shark_data_3`: Processes shark position and size data from a source table, writes transformed coordinates and flags to multiple destination tables, and updates rendering configuration parameters.
- `initialize_shark_data_4`: Initializes multiple memory locations with specific values and then iterates through a table of function pointers, calling each function in sequence three times.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_clr_move_addq_rts`: Short code fragment that clears d0, then copies the memory at a0 (advancing a0) to d0, then adds 2 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_beq_cmpi_bne_rts`: Short code fragment that copies 10 to a fixed memory address, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was not zero, then copies 10 to a fixed memory address, then returns.
- `frag_move_rts_12`: Short code fragment that copies 6 to a fixed memory address, then returns.
- `frag_move_tst_beq_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then tests d0, then branches if the last result was zero, then copies 65535 to a fixed memory address, then returns.
- `frag_move_beq_cmpi_bne_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 1, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then returns.
- `frag_move_rts_13`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `frag_move_ext_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then sign-extends d0, then copies d0 to a fixed memory address, then returns.
- `load_shark_data`: Reads a byte from the buffer in a0, extends it to a word, and stores it in a global variable at offset 460.
- `frag_moveq_dbra_rts`: Short code fragment that loads 255 into d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `update_shark_positions`: Updates shark position data by copying graphical information between memory regions, performing byte-by-byte comparisons, and modifying structured data based on comparison results.
- `initialize_shark_data_2`: Initializes shark-related data structures by copying and processing tile information, then performs bit manipulation on compressed data before returning.
- `initialize_game_state`: Sets multiple fixed memory locations to specific word values including graphics and display parameters, then returns.
- `update_shark_data_2`: Processes shark-related graphics data by calculating positions, updating memory locations with graphical addresses and values, and managing a counter through multiple iterations.
- `process_graphics_data`: Processes graphics-related data by performing bit tests, clearing memory locations, setting various hardware registers, and executing complex arithmetic operations on data buffers.
- `initialize_shark_data_5`: Initializes shark-related data structures by clearing memory, processing input bytes, and setting up bit patterns based on input coordinates.
- `frag_bsr_beq`: Short code fragment that calls another routine, then branches if the last result was zero.
- `update_collision_map`: Calculates a memory address based on input coordinates, performs bit manipulation operations on several offsets from that address, and updates a collision map with bitwise OR operations.
- `frag_move_lsl_moveq_sub_bclr_bne_addq_b`: Short code fragment that copies d3 to d1, then shifts d1 left by 1, then loads 15 into d2, then subtracts d0 from d2, then clears bit 3 of d2, then branches if the last result was not zero, then adds 1 to d1, then tests bit d2 of an indexed entry from a0, then returns.
- `generate_pseudo_random`: Updates a global variable with a pseudo-random number using multiplication, addition, and division operations, then returns the result.
- `update_shark_animation`: Processes shark animation data by updating frame pointers, performing bit manipulation on display buffers, and calculating rendering parameters based on input coordinates.
- `setup_render_parameters_2`: Calculates memory addresses based on input coordinates, performs bit rotation and manipulation operations, updates various display parameters in a structure, and returns.
- `update_keyboard_buffer`: Reads a byte from the keyboard serial register, processes it with bit rotation and negation, writes the result to a buffer, updates a counter, and sets a global variable to 8.
- `update_shark_position_2`: Updates shark position coordinates based on input flags and boundary checks, then stores the resulting position data in a memory structure.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (btst.l, btst.l) and then falls through into the code that follows, with no return of its own.
- `initialize_shark_data_8`: Initializes shark-related data by copying values from a table to memory locations, updating counters and flags, and performing bitwise operations on status bytes before returning.
- `process_shark_targeting`: Calculates distances between entities by performing arithmetic operations on coordinates, updates state variables based on comparison results, and manages shark behavior flags and data structures through multiple conditional branches and iterative loops.
- `update_shark_behavior`: Processes shark entity data including position updates, target selection, and state transitions based on environmental conditions and proximity checks.
- `update_shark_data_4`: Updates shark entity data including position coordinates, state flags, and target selection based on proximity to other entities.
- `clear_render_buffers`: Clears multiple memory locations in a render buffer structure, initializes array elements with zero values, and sets several global variables to zero or specific values.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a6 (4 times in a row), then copies 15 to the memory at an offset from a6, then copies 64 to a fixed memory address, then clears a fixed memory address, then returns.
- `update_shark_animation_2`: Increments a global counter and manages shark animation states based on the counter value, updating position coordinates and handling conditional logic for different animation frames.
- `update_shark_position_3`: Processes shark object data based on type to update position coordinates and writes the result to a global buffer.
- `process_shark_data`: Reads shark object data from a table, updates position and state variables based on object type, and modifies global variables related to game status.
- `copy_byte_to_word`: Copies a byte value from a memory location to a word-sized storage location in another memory area, using a register as intermediate storage for the data transfer.
