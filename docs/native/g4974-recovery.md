# Game 4974 (Shadow Dancer (1991)(U.S. Gold)[cr FLT]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04974). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (952224 top-level bytes in 71 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 106 raw-word lines |
| Functions named and described | pass, 407 of 407 named (0 author symbols), 407 of 407 described (219 by rule, 184 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3502 of 3502 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6656 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7184 of 7184 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 45463 |
| code | 49004 |
| data | 773277 |
| unused | 84480 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf:bootblock | 1 | 32 | 2 |
| logged disk load from Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf boot-block load | 1 | 99 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7053 | 400 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf bytes 1024-3584 (code never loaded by a reference run) | 1 | 0 | 0 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf bytes 10240-13824 (code never loaded by a reference run) | 1 | 0 | 0 |
| Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf bytes 28672-29184 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: custom-format (non-DOS) disk, 1593 non-empty blocks: matched against track-loaded segments
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: the boot block reads 16384 bytes from disk offset 833024 to an address (found statically); recovered as a unit
- runtime segment an address: 3502 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: bytes 1024-3584 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: bytes 10240-13824 look like code no run loaded: recovered position-independently (load address unknown)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: bytes 28672-29184 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: 4 logged loads cover 23040 bytes of the image
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: 83 track-loaded blocks found in recovered runtime segments and classified through them
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 32-33 (bytes 16384-17408) outside the filesystem hold data, not code (opcode density 0.041, entropy 4.71)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 38-41 (bytes 19456-21504) outside the filesystem hold data, not code (opcode density 0.048, entropy 3.18)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 71-71 (bytes 36352-36864) outside the filesystem hold data, not code (opcode density 0.031, entropy 4.52)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 73-73 (bytes 37376-37888) outside the filesystem hold data, not code (opcode density 0.047, entropy 5.20)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 93-93 (bytes 47616-48128) outside the filesystem hold data, not code (opcode density 0.035, entropy 5.31)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 102-102 (bytes 52224-52736) outside the filesystem hold data, not code (opcode density 0.059, entropy 4.05)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 113-114 (bytes 57856-58880) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.02)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 122-123 (bytes 62464-63488) outside the filesystem hold data, not code (opcode density 0.025, entropy 3.28)
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 126-1575 (bytes 64512-806912) hold 69 packed streams (BK: ByteKiller, C: Compact) found by scanning, 92% of the bytes
- Shadow Dancer (1991)(U.S. Gold)[cr FLT]/Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf: blocks 1659-1659 (bytes 849408-849920) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.48)
- 3 never-loaded region(s), 6656 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf:bootblock

- `allocate_and_execute`: Allocates memory using a system call, stores several values into a structure at a1, then executes a function pointer from the structure and returns its result.
- `frag_move_movea_jsr_rts`: Short code fragment that copies an address to the memory at an offset from a1, then copies 16384 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then copies 2560 to d0, then returns.

### logged disk load from Shadow Dancer (1991)(U.S. Gold)[cr FLT].adf boot-block load

- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `decompress_bitstream`: Reads compressed data from a packed stream using bit manipulation routines, decodes literal bytes or repeated values based on variable-length codes, and writes decompressed output to a destination buffer.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_blitter_config`: Configures blitter registers for graphic operations using parameters derived from input values, then performs multiple blitter operations with those settings.
- `setup_blitter_params`: Initializes several blitter-related parameters in a data structure and performs a loop that increments a counter while setting up blitter operations with specific addressing modes.
- `configure_blitter`: Sets up blitter registers for graphic operations using parameters derived from input values, then performs multiple blitter operations with varying configurations.
- `process_tile_data_2`: Processes tile data by reading pairs of bytes from a source buffer, using them as indices to lookup values in a table, and storing the results in a destination buffer with specific offset adjustments.
- `expand_tile_data`: Expands tile data by reading byte pairs from input, using them as table indices, and writing the lookup results to output with varying offset increments between operations.
- `transform_tile_data`: Transforms tile data by reading byte pairs, using them as table indices, and storing the results in a destination buffer with increasing offset adjustments throughout the processing loop.
- `expand_graphics_data`: Expands graphics data by reading byte pairs from input, using them as table indices, and writing lookup results to output with large offset increments between operations.
- `frag_move_bsr_movea_clr_rts`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then calls another routine (2 times in a row), then copies a location in the code to a2, then calls another routine, then clears a fixed memory address, then calls another routine, then copies a location in the code to a fixed memory address, then returns.
- `frag_move_bsr_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a fixed memory address, then calls another routine (2 times in a row), then copies a location in the code to a2, then calls another routine, then jumps to another point in the code.
- `frag_move_lea_add_dbra_movea_rts`: Short code fragment that copies a0 to the stack, then copies a location in the code to d0, then loads the address of the memory at an offset from a0 into a0, then copies a0 to d1, then adds d1 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then copies the top of the stack to a0, then returns.
- `copy_structure_data`: Copies data from a source structure to two destination locations, processing multiple fields including longwords, bytes, and words in a loop that repeats a specific number of times.
- `process_tile_data`: Processes tile rendering data by reading from a source buffer and writing transformed values to a destination, handling both masked and non-masked modes based on a flag bit.
- `copy_structure_data_2`: Copies data from a source buffer to multiple destination locations using indexed addressing, updating pointers and counters during the process.
- `initialize_memory_table_2`: Fills a memory table with sequential addresses and clears a secondary table with zero values, then sets up pointers for subsequent operations.
- `initialize_object_slot`: Initializes a new object slot by clearing its memory and linking it into a doubly-linked list structure.
- `release_object_slot`: Removes an object slot from a linked list and updates the neighboring entries to maintain list integrity.
- `initialize_memory_table`: Fills a memory table with sequential addresses and clears a secondary table with zero values.
- `setup_blitter_registers`: Configures blitter hardware registers with specific values for graphics operations, including control words and address masks.
- `update_sprite_data`: Updates sprite positioning parameters in a structure when both input coordinates are positive, storing modified values and pointer data.
- `process_graphics_operation_1`: Updates counter and index values, performs bit testing on global flags, and sets up blitter parameters for a graphics operation.
- `process_graphics_operation_2`: Decrements counter and index values, performs bit testing on global flags, and configures blitter registers for a graphics operation.
- `update_and_process_graphics_1`: Decrements a counter value, updates position data, and sets up blitter parameters for a graphics operation with specific addressing.
- `update_and_process_graphics_2`: Increments a counter value, updates position data, and configures blitter registers for a graphics operation with specific addressing.
- `setup_blitter_operation_1`: Configures blitter registers for a graphics operation with specific size, pattern, and address settings using data from memory locations.
- `setup_blitter_operation_2`: Configures blitter registers for a second graphics operation with different parameters and address calculations based on input values.
- `setup_blitter_operation_3`: Configures blitter registers for a third graphics operation with specific addressing and size parameters using shift operations.
- `setup_blitter_operation_4`: Configures blitter registers for a fourth graphics operation with different addressing and size parameters, including a final setup after loop completion.
- `update_animation_parameters`: Updates animation-related parameters by reading from memory tables, performing calculations, and storing results in various global variables.
- `clear_and_process_graphics`: Clears three word-sized variables, calculates a value using shift and multiply operations, then executes two separate loops that call another routine a fixed number of times each.
- `update_coordinates_and_process`: Clamps and updates coordinate values based on comparison checks, performs arithmetic operations on differences, and calls routines in loops while also modifying data structure elements through pointer traversal.
- `frag_lea_bsr_moveq_move_bra`: Short code fragment that loads the address of a location in the code into a7, then loads the address of a location in the code into a0, then calls another routine (2 times in a row), then loads 0 into d0, then calls another routine, then copies an address to a fixed memory address, then jumps to another point in the code.
- `setup_hardware_registers`: Initializes various hardware registers including interrupt and DMA control settings, then loads multiple long word values into custom register locations.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `copy_word_pairs`: Copies word pairs from a source table to a destination structure, advancing both pointers by 8 bytes per iteration.
- `load_and_store_words`: Loads long words from a source pointer and stores their high and low words into a destination structure, advancing both pointers by 8 bytes per iteration.
- `update_input_state`: Reads joystick input and updates movement direction flags in a global variable, then processes color data based on input state.
- `handle_keyboard_input`: Reads keyboard status from a hardware register, sets up serial communication parameters, and waits for a specific interrupt flag before returning.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies a location in the code to d1, then copies a location in the code to a fixed memory address, then copies d1 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_cmp_beq_bcc_clr_add_rts`: Short code fragment that copies a location in the code to d1, then compares d1 with a location in the code, then branches if the last result was zero, then compares d0 with a location in the code, then branches if the carry flag is clear, then clears a fixed memory address, then copies a location in the code to d1, then adds d1 to d1, then copies a location in the code to a fixed memory address, then returns.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a5, then copies 2304 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then copies a location in the code to the memory at an offset from a5, then copies 51224 to the memory at an offset from a5, then returns.
- `copy_color_data`: Copies data from a source location to three different color registers and a global variable, processing 8 iterations of 4-byte transfers.
- `frag_move_st_rts`: Short code fragment that copies a0 to a fixed memory address, then copies d0 to a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_table_pointers`: Writes a fixed value to a memory location and sets up multiple pointers in a table to point to various memory addresses.
- `frag_move_lea_moveq_dbra_rts`: Short code fragment that copies 32 to a fixed memory address, then loads the address of a location in the code into a0, then loads 5 into d7, then copies 93468 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `initialize_game_state`: Initializes global variables related to game state and object configuration, setting up flags, counters, and memory pointers.
- `configure_display_colors`: Configures display color registers based on conditional checks of global variables and sets specific color values in hardware registers when certain conditions are met.
- `process_object_list`: Iterates through an object list, calling functions at specific offsets from each object's address until all objects are processed.
- `update_object_state_2`: Processes object state changes based on velocity and collision detection, updating flags and coordinates while handling boundary conditions.
- `initialize_object_data_3`: Initializes object data fields to zero, sets specific flags and values based on conditional checks, and updates memory locations with calculated values before returning.
- `process_game_state`: Processes game state by clearing memory, calling multiple routines, updating global variables, and managing object flags.
- `frag_tst_bmi_bsr_movea_move_lea_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then calls another routine, then copies a fixed memory address to a0, then copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `validate_coordinates`: Checks if a coordinate value is within certain bounds and returns early if conditions are not met, otherwise does nothing.
- `frag_bchg_rts`: Short code fragment that flips bit 6 of the memory at a0, then returns.
- `frag_bsr_bne_move_rts_clr_btst`: Short code fragment that calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns, then clears the memory at an offset from a0, then tests bit 3 of the memory at a0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 3 of the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `update_object_state_4`: Updates object state flags and properties based on bit tests of a global variable, modifies coordinates and appearance attributes, and handles conditional behavior changes.
- `frag_move_add_bgt_bchg_lea_bra_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then branches if the comparison was greater, then copies 32 to the memory at an offset from a0, then flips bit 4 of the memory at a0, then loads the address of a location in the code into a1, then jumps to another point in the code, then returns.
- `update_object_state`: Updates an object's state based on its current configuration, modifying flags and coordinates while handling different conditional branches.
- `update_character_state`: Updates character properties based on global flags and conditions, modifying sprite attributes and movement parameters while managing state transitions.
- `update_object_state_5`: Processes object state flags and coordinates based on bit tests of a global variable, updates velocity and position values, and calls property transfer routines when specific conditions are met.
- `handle_object_movement`: Manages object movement by clearing velocity values, checking collision flags, updating position coordinates, and setting specific state bytes based on global variable bit conditions.
- `update_object_state_6`: Updates object state based on global flags and conditions, modifying properties like position, status bits, and animation frames while handling various game logic branches.
- `initialize_object_properties`: Sets initial object properties based on conditional checks and updates various flags and coordinates while handling different game states.
- `copy_and_modify_attributes`: Copies data from one location to another, performs a lookup operation using a table, and sets a flag in the destination based on the result.
- `transfer_object_properties`: Transfers properties from one object to another, updates coordinates and flags, and calls other routines to handle specific object behaviors.
- `validate_object_state`: Validates object state by checking bit flags, performing arithmetic operations on position coordinates, and calling other routines to update object properties when conditions are satisfied.
- `copy_object_position`: Copies object position data to another structure, scales velocity components, and updates position values with calculated results.
- `frag_btst_bne_beq_bsr_rts_bset`: Short code fragment that tests bit 0 of the memory at a0, then branches if the last result was not zero, then tests bit 3 of the memory at a0, then branches if the last result was zero, then calls another routine, then returns, then sets bit 0 of the memory at a0, then returns.
- `check_object_type`: Checks the value at offset 13 of a structure and branches to different sections based on its comparison with specific constants.
- `update_object_type`: Updates object type information by comparing values against specific constants, clearing bit flags, and calling routines to modify object properties based on conditional branches.
- `handle_object_movement_2`: Manages object movement calculations by checking distance thresholds, updating position coordinates, and calling positioning routines when conditions are met.
- `frag_movea_moveq_bsr_lea_exg_move_rts`: Short code fragment that copies a0 to a3, then loads 4 into d0, then calls another routine, then loads the address of a location in the code into a1, then calls another routine, then exchanges a3 and a0, then copies the memory at an offset from a0 to the memory at an offset from a3, then copies the memory at a0 to the memory at a3, then copies 98336 to the memory at an offset from a3, then returns.
- `frag_tst_beq_bsr_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `process_object_flags`: Processes object flags by clearing specific bits, checking global conditions, and calling other routines to handle object state changes based on bit test results.
- `calculate_distance`: Performs arithmetic operations on coordinate differences and compares results against thresholds to determine a boolean return value.
- `update_object_state_15`: Updates object state by modifying coordinate values, setting memory pointers, and adjusting flags based on comparison results and conditional logic.
- `frag_andi_rts`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_divs_ori_bsr_bra`: Short code fragment that divides d3 by the memory just below a0 (moving a0 down) (signed), then merges 224 into d1, then merges 122 into d1, then merges 126 into d1, then merges 182 into d1, then merges 198 into d1, then merges 142 into d1, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `compare_and_branch`: Compares bytes at two memory locations, tests a specific bit of their XOR result, and branches based on the bit value.
- `initialize_object`: Initializes object state variables including flags, coordinates, and movement parameters based on conditional checks against global and local data, then updates related structure pointers.
- `frag_move_bra`: Short code fragment that copies 65504 to the memory at an offset from a0, then copies 65440 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_tst_beq_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_move_tst_bne_movea_bra`: Short code fragment that copies 1 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a5 to a4, then jumps to another point in the code.
- `frag_movea_moveq_bsr_move_bne_bra`: Short code fragment that copies the memory at an offset from a5 to a4, then copies a0 to a3, then loads 4 into d0, then calls another routine, then copies the memory at an offset from a3 to the memory at an offset from a0 (2 times in a row), then branches if the last result was not zero, then copies 65472 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_movea_bsr_exg_rts`: Short code fragment that copies 64 to the memory at an offset from a0, then copies a4 to a1, then calls another routine, then copies the memory at a3 to the memory at a0, then exchanges a0 and a3, then copies 65408 to the memory at an offset from a3, then copies 98960 to the memory at an offset from a3, then returns.
- `frag_tst_bne_bsr_beq_move_lea_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (2 times in a row), then branches if the last result was zero, then copies 99030 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_ori`: Short code fragment that merges 166 into d4, then merges 167 into d4, then merges 168 into d4, then merges 169 into d0, then merges 166 into d4, then merges 167 into d4, then merges 168 into d4, then merges 169 into d0.
- `frag_tst_bne_addq_beq_movea_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 4 to the memory at an offset from a0, then branches if the last result was zero, then copies a fixed memory address to a1, then calls another routine, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `process_object_action`: Processes object actions by checking specific conditions, updating object properties, and calling function pointers based on object state.
- `frag_addq_bset_bra`: Short code fragment that adds 4 to a7, then sets bit 5 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_clr_movea_bra`: Short code fragment that adds 4 to a7, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_addq_bset_move_movea_bra`: Short code fragment that adds 4 to a7, then sets bit 5 of the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_addq_clr_tst_bne_lea_bra`: Short code fragment that adds 4 to a7, then clears the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies 24 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `compare_and_process`: Compares bytes from two memory locations, performs conditional operations based on the result, and updates object state flags accordingly.
- `frag_bsr_bmi_rts`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was negative, then returns.
- `frag_bsr_bclr_bra`: Short code fragment that calls another routine, then clears bit 3 of the memory at a0, then jumps to another point in the code.
- `update_object_flags`: Compares byte values between two locations, clears a flag if they match, and sets up pointers for further processing based on conditional logic.
- `update_object_state_10`: Processes object flags and state changes based on coordinate comparisons and threshold checks, updating counters and structure fields accordingly.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a5 to a1, then copies the memory at an offset from a0 to the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then jumps to another point in the code, then copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `update_object_state_13`: Processes object flags and state changes based on comparison results, updates movement coordinates, and manages object lifecycle through flag modifications and memory operations.
- `frag_bsr_bne_rts`: Short code fragment that calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then returns.
- `frag_clr_move_cmpi_bne_addi_movea_bra`: Short code fragment that clears the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 99280, then branches if the last result was not zero, then adds 13 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `handle_object_transition`: Handles object transitions by validating coordinates, updating object flags, and calling action routines based on object type and state.
- `advance_and_check`: Updates a signed 16-bit value at offset 8 of a structure by adding 18, clamps it to 112 maximum, and sets a bit in the structure's byte at offset 0 based on the updated value.
- `frag_move_movea_bra_2`: Short code fragment that copies 24 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `check_and_update_flags`: Compares bytes from two memory locations, tests a specific bit in their XOR result, and branches based on the bit value.
- `update_object_state_11`: Updates object state flags and position data based on comparison results and conditional checks, then sets specific bits in the object structure before returning.
- `process_collision_data`: Compares bytes from two memory locations, tests a specific bit in their XOR result, and branches based on the bit value.
- `update_object_state_14`: Compares bytes from two memory locations, tests a specific bit in their XOR result, and branches based on the bit value.
- `initialize_object_data_2`: Copies object properties from a source structure to a destination structure, updates movement coordinates based on a register value, and sets specific bits in the destination object's status byte.
- `frag_move_cmp_bcc_moveq_bra_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with 400, then branches if the carry flag is clear, then copies the memory at an offset from a0 to d0, then compares d0 with 192, then branches if the carry flag is clear, then loads 2 into d0, then jumps to another point in the code, then returns.
- `frag_movea_cmpi_beq_move_bra`: Short code fragment that copies the memory at an offset from a0 to a3, then compares the memory at an offset from a3 with 8, then branches if the last result was zero, then copies an address to the memory at an offset from a0, then jumps to another point in the code.
- `update_object_movement`: Validates object position against threshold values, modifies object orientation and state flags, and adjusts object parameters based on counter values while handling conditional movement reversals.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares the memory at an offset from a0 with 56, then branches if the last result was not zero, then copies 1 to the memory at an offset from a3, then jumps to another point in the code.
- `validate_object_movement`: Validates object movement by performing bitwise operations on object data, checking distance thresholds, and calling routines to update object positions when conditions are met.
- `check_object_position`: Checks object position by comparing coordinate values against thresholds, validating object state flags, and calling routines to handle object updates when movement conditions are satisfied.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `update_object_position`: Updates object position coordinates based on velocity, performs collision detection with terrain, and modifies object state flags according to collision results.
- `initialize_collision_data`: Sets a byte value at offset 13 of a structure to 20, then calls another routine with register d0 set to 7, followed by setting word values at offsets 6 and 8 of the structure.
- `process_object_collision`: Checks collision states between objects and updates movement flags accordingly.
- `adjust_object_movement`: Adjusts object movement state based on velocity calculations and collision flags, updating position coordinates and animation counters.
- `frag_bpl_move_bclr_bra`: Short code fragment that branches if the last result was not negative, then copies 65488 to the memory at an offset from a0, then clears bit 4 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bmi_move_bclr_bra`: Short code fragment that branches if the last result was negative, then copies 48 to the memory at an offset from a0, then clears bit 4 of the memory at an offset from a0, then jumps to another point in the code.
- `update_object_state_7`: Updates object state flags and position coordinates based on velocity and collision detection, while managing movement counters and animation states.
- `update_shadow_dancer_state_3`: Updates object state flags and position data based on collision checks and counter decrements, then sets bit 3 of the status byte at offset 34 of the structure in a6.
- `frag_move_add_bgt_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a0, then branches if the comparison was greater, then jumps to another point in the code (2 times in a row).
- `update_shadow_dancer_state_2`: Updates object state flags and position data based on collision checks and counter decrements, then sets bit 3 of the status byte at offset 34 of the structure in a0 before returning.
- `frag_movea_cmpi_bne_addq_bra`: Short code fragment that copies the memory at an offset from a0 to a1, then compares the memory at an offset from a1 with 24, then branches if the last result was not zero, then adds 4 to a7, then jumps to another point in the code.
- `frag_bsr_bne_rts_move_clr_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns, then copies 38 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears a fixed memory address, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_distance_threshold`: Calculates the difference between a value in a structure and a passed parameter, stores the absolute value in a global variable if certain conditions are met, and updates another global variable with the address of the passed parameter.
- `frag_bsr_tst_beq_subq_bra`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then subtracts 3 from the memory at an offset from a0, then calls another routine, then jumps to another point in the code.
- `frag_moveq_move_movea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `process_animation_frame`: Calls another routine, increments a byte at offset 46 of a structure, and based on that byte's value, sets specific flags in a global variable.
- `frag_bsr_bne_addq_move_andi_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then adds 8 to the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then masks d0 with 127, then branches if the last result was not zero, then copies 8 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_subq_bra`: Short code fragment that copies 12 to the memory at an offset from a0, then clears the memory at an offset from a0, then subtracts 8 from the memory at an offset from a0, then jumps to another point in the code.
- `setup_object_properties`: Initializes object properties by copying data from a source structure, updating position coordinates, setting flags, and configuring visual attributes based on input parameters.
- `frag_move_movea_bra_3`: Short code fragment that copies an address to the memory at an offset from a0, then copies a3 to a0, then jumps to another point in the code.
- `frag_bsr_bclr_bne_rts`: Short code fragment that calls another routine, then clears bit 7 of the memory at an offset from a0, then calls another routine, then branches if the last result was not zero, then returns.
- `frag_subq_move_addq_clr_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then copies 12 to the memory at an offset from a0, then adds 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads 255 into d0, then returns.
- `frag_lea_moveq_move_movea_btst_beq_bset`: Short code fragment that loads the address of a location in the code into a5, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies an indexed entry from a5 to a5, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then sets bit 6 of the memory at a5, then jumps to another point in the code.
- `frag_bclr_bra`: Short code fragment that clears bit 6 of the memory at a5, then jumps to another point in the code.
- `frag_ori_moveq_move_movea_jmp`: Short code fragment that merges an address into the memory at a6 (advancing a6), then merges an address into the top of the stack, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `frag_ori_lea_bsr_addi_bra`: Short code fragment that merges 194 into d1, then merges 216 into d1, then merges 6 into d1, then merges 38 into d1, then merges 242 into d1, then loads the address of a location in the code into a6, then calls another routine, then adds 160 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_addq_beq_subq_bra`: Short code fragment that adds 4 to the memory at an offset from a0, then branches if the last result was zero, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_beq_addq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then branches if the last result was zero, then adds 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 16 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_beq_bra`: Short code fragment that adds 16 to the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a0, then jumps to another point in the code.
- `execute_animation_loop`: Calls another routine in a loop until it returns zero, clears a byte at offset 46 of a structure, and then performs calculations on several fields in the structure before looping a number of times based on a value from the structure.
- `frag_addq_bne_move_bra`: Short code fragment that adds 2 to the memory at an offset from a0, then branches if the last result was not zero, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_cmpi_bne_bra`: Short code fragment that loads the address of a location in the code into a5, then compares the memory at an offset from a0 with 12, then branches if the last result was not zero, then loads the address of a location in the code into a5, then jumps to another point in the code.
- `frag_bsr_movea_moveq_beq_subq_bra`: Short code fragment that calls another routine, then copies a location in the code to a1, then loads 64 into d0, then calls another routine (2 times in a row), then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_moveq_move_movea_jmp_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `initialize_object_flags`: Sets specific byte values at offsets 13 and 46 of a structure pointed to by a1, then calls another routine in a loop that iterates twelve times before returning.
- `frag_move_rts`: Short code fragment that copies 8 to the memory at an offset from a1, then returns.
- `frag_move_add_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a0, then adds the memory at an offset from a1 to d0, then adds the memory at an offset from a0 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_move_tst_beq_sub_bgt_clr_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts d1 from d0, then branches if the comparison was greater, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_add_cmp_blt_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with 72, then branches if the comparison was less, then copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then returns.
- `copy_and_flag_object`: Copies specific data fields from one object structure to another, then sets bits 0 and 2 of the status byte in the destination object.
- `update_object_position_2`: Updates an object's position coordinates by adding calculated values from a source structure to its current position, then sets up object properties and flags.
- `update_object_flags_2`: Updates object state by modifying flags and counters, then processes object behavior based on conditions, including decrementing a counter and branching based on its value.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a0 to d0, then copies a location in the code to a6, then calls the routine whose address is in a6, then jumps to another point in the code.
- `frag_ori_addq_cmpi_bge_rts`: Short code fragment that merges 238 into d1, then merges 4 into d1, then merges 46 into d1, then merges 206 into d1, then merges 6 into d1, then merges 128 into d1, then adds 2 to the memory at an offset from a0, then compares the memory at an offset from a0 with 336, then branches if the comparison was greater or equal, then returns.
- `frag_move_rts_2`: Short code fragment that copies 4 to the memory at an offset from a0, then returns.
- `frag_cmpi_beq_blt_subq_bra`: Short code fragment that compares the memory at an offset from a0 with 336, then branches if the last result was zero, then branches if the comparison was less, then subtracts 2 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_subq_bmi_rts`: Short code fragment that adds 2 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then returns.
- `frag_move_lea_bra`: Short code fragment that copies 8 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_beq_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `configure_audio_parameters`: Sets up audio playback parameters including sample data pointers, volume levels, and period settings while managing DMA control registers for sound output.
- `frag_tst_beq_bsr_bne_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine (2 times in a row), then branches if the last result was not zero, then returns.
- `frag_bclr_move_not_beq_bra`: Short code fragment that clears bit 6 of the memory at a0, then copies 4 to the memory at an offset from a0, then inverts the memory at an offset from a0, then branches if the last result was zero, then copies 87 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_lea_bra_2`: Short code fragment that copies 39 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `update_object_state_12`: Updates object state by modifying flags and counters, then calls other routines to process object behavior based on conditions.
- `frag_moveq_bsr_move_lea_bra`: Short code fragment that loads 7 into d0, then calls another routine, then copies 16 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_bge_rts`: Short code fragment that calls another routine, then adds 4 to the memory at an offset from a0, then compares the memory at an offset from a0 with 250, then branches if the comparison was greater or equal, then returns.
- `frag_move_rts_3`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_bsr_movea_moveq_move_jmp`: Short code fragment that calls another routine, then copies a location in the code to a1, then loads 0 into d0, then copies the memory at an offset from a1 to d0, then copies a location in the code to a6, then jumps to the address in a6.
- `adjust_object_position`: Clears bit 0 of a byte at offset 0 of a structure, increments a byte at offset 44 of the structure by 2, sets the byte at offset 44 to 46 if it exceeds 45, calculates a word value using a global table and a word at offset 4 of another structure, calls multiple routines, copies data from one structure to another, updates a pointer at offset 14 of the second structure, then returns.
- `frag_move_addq_bpl_clr_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a0 to a fixed memory address, then adds 1 to a fixed memory address, then branches if the last result was not negative, then clears a fixed memory address, then calls another routine, then copies the top of the stack to a0, then returns.
- `update_position_and_velocity`: Performs arithmetic operations on values from a structure and updates multiple fields in that structure, including calculating differences between coordinates and updating velocity components.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d7, then returns.
- `frag_movea_move_bclr_beq_bra`: Short code fragment that copies the memory at a6 (advancing a6) to a1, then copies the memory at a5 (advancing a5) to d0, then clears bit 13 of d0, then branches if the last result was zero, then copies an address to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_bclr_beq_bset_bra`: Short code fragment that copies an address to the memory at an offset from a1, then clears bit 14 of d0, then branches if the last result was zero, then sets bit 0 of the memory at a1, then jumps to another point in the code.
- `frag_bclr_move_add_rts`: Short code fragment that clears bit 0 of the memory at a1, then copies d0 to the memory at an offset from a1, then copies the memory at a5 (advancing a5) to d0, then adds d5 to d0, then copies d0 to the memory at an offset from a1, then copies the memory at a5 (advancing a5) to d0, then adds d6 to d0, then copies d0 to the memory at an offset from a1, then returns.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_bsr_clr_beq_movea_bset_rts`: Short code fragment that calls another routine (2 times in a row), then clears the memory at an offset from a0, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to a4, then sets bit 7 of the memory at an offset from a4, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (nop, nop) and then falls through into the code that follows, with no return of its own.
- `frag_lea_bra_4`: Short code fragment that loads the address of a location in the code into a5, then jumps to another point in the code.
- `manage_object_cleanup`: Manages object cleanup by removing entries from linked lists, updating neighboring references, and setting up memory for reuse before returning.
- `frag_andi_rts_2`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_ori_bra`: Short code fragment that merges 24 into d1, then merges 160 into d1, then merges 216 into d1, then merges 126 into d1, then merges 0 into d1, then merges 10 into d1, then merges 42 into d1, then merges 218 into d1, then jumps to another point in the code.
- `frag_move_movea_bra_4`: Short code fragment that copies 65408 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `check_game_state_condition`: Compares a long value at offset 14 of a structure with an address, and if equal, sets a word at offset 8 to -232.
- `frag_subi_move_movea_bra`: Short code fragment that subtracts 16 from the memory at an offset from a0, then copies 8 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_move_tst_bne_bra`: Short code fragment that copies 65408 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 48 to the memory at an offset from a0, then jumps to another point in the code.
- `set_collision_flags`: Sets a word at offset 10 of a structure to -48, loads an address from a global variable into a1, and then performs several conditional checks on bytes in the structure before setting a flag.
- `frag_move_movea_bra_5`: Short code fragment that copies 12 to the memory at an offset from a0, then copies the memory at an offset from a5 to a1, then jumps to another point in the code.
- `frag_tst_beq_rts_3`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_movea_bsr_bra`: Short code fragment that copies a fixed memory address to a3, then calls another routine, then jumps to another point in the code.
- `set_object_flags`: Sets specific flags and values in a structure based on bit tests and comparisons, then updates related memory fields accordingly.
- `frag_bsr_bne_beq_subq_bra`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_rts`: Short code fragment that tests bit 3 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then subtracts 4 from the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_not_neg_rts`: Short code fragment that inverts the memory at an offset from a0, then negates the memory at an offset from a0, then returns.
- `frag_move_eor_btst_bne_bsr_tst_bra`: Short code fragment that copies the memory at a1 to d0, then copies the memory at a0 to d1, then exclusive-ors d1 into d0, then tests bit 4 of d0, then branches if the last result was not zero, then calls another routine, then tests the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bne_subq_beq_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then subtracts 2 from d7, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then returns.
- `check_and_modify_object_state`: Compares bytes from two memory locations, checks a specific bit condition, and modifies object state variables based on the comparison results and global flags.
- `frag_bsr_bne_subq_beq_move_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then calls another routine, then subtracts 2 from d7, then branches if the last result was zero, then calls another routine, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a0, then copies 24 to the memory at an offset from a0, then returns.
- `update_object_flags_and_position`: Processes object flag comparisons, updates object position and state variables, and sets specific memory values based on conditional checks and global configuration.
- `copy_and_scale_position`: Copies object position data from one structure to another, scales a velocity component by four, and adds it to the target position.
- `frag_tst_beq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `validate_and_process_coordinates`: Validates coordinate values against bounds, processes them through a lookup table, and executes conditional operations based on validation results.
- `frag_andi_rts_3`: Short code fragment that masks the memory at an offset from a0 with 32767, then returns.
- `frag_st_movea_not_neg_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then copies a fixed memory address to a1, then inverts the memory at an offset from a1, then negates the memory at an offset from a1, then returns.
- `frag_tst_bne_addi_move_lea_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then adds 16 to the memory at an offset from a0, then copies 12 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_move_lea_bra_3`: Short code fragment that copies 4 to the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_bne_move_addi_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 16 to the memory at an offset from a0, then copies 4 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then adds 16 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_subi_bra`: Short code fragment that subtracts 16 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `perform_collision_check`: Compares bytes from two memory locations, performs bitwise operations on them, and based on the result of a bit test, either branches to a different location or performs arithmetic operations on word values before returning.
- `frag_bsr_move_clr_lea_bra`: Short code fragment that calls another routine, then copies 8 to the memory at an offset from a0, then clears the memory at an offset from a0, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_beq_bsr_bne_subq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then calls another routine, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then subtracts 1 from d7, then branches if the last result was zero, then jumps to another point in the code.
- `frag_subi_bsr_addi_beq_movea_tst_bne_rt`: Short code fragment that subtracts 16 from the memory at an offset from a0, then calls another routine, then adds 16 to the memory at an offset from a0, then calls another routine, then branches if the last result was zero, then copies a fixed memory address to a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `process_game_input`: Compares bytes from global memory locations with 25, and based on those comparisons, calls another routine, clears a word in global memory, or performs bit operations on a byte before continuing.
- `initialize_object_flags_2`: Sets specific bits in multiple global variables and performs a series of operations including clearing memory, updating linked list pointers, and calling other routines.
- `update_graphics_config`: Loads a memory address from a global variable into a register, stores a word value from the stack to an offset in that memory area, branches to another routine if the word was zero, then stores a long value from the stack to another offset and calls a routine with a pointer to a global variable.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `update_byte_sequence`: Processes a sequence of bytes by checking specific conditions and updating memory locations with calculated values while maintaining state tracking.
- `frag_rol_ori`: Short code fragment that rotates d4 left by d5, then merges 170 into d1, then merges 59 into d1, then merges 238 into d1, then merges 61 into d1, then merges 122 into d1.
- `frag_lea_movea_bra`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_lea_movea_bra_2`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `process_data_block`: Processes data blocks by copying bytes between buffers, performing bitwise operations, and managing loop counters to handle sequential data processing.
- `process_data_segment`: Handles data segment processing by copying bytes between memory locations and executing conditional operations based on counter values.
- `clear_memory_blocks`: Clears multiple memory blocks by setting their contents to zero through a loop that iterates 16 times, clearing three separate data areas.
- `process_word_data`: Loads a word value from a global table using a scaled index, conditionally calls another routine based on the sign of the loaded value, and then processes data in a loop with a decrementing counter.
- `calculate_game_values`: Performs mathematical calculations on game data including multiplication, addition, and subtraction operations while managing loops and conditional branches.
- `update_flags_and_counters`: Updates multiple flags and counters in global variables by performing bitwise OR operations with specific constants, then continues execution into the next routine.
- `frag_ori_2`: Short code fragment that merges 218 into d1, then merges 24 into d0, then merges 222 into d1, then merges 24 into d0, then merges 62 into d1, then merges 24 into d0.
- `frag_lea_movea_bra_3`: Short code fragment that loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `initialize_and_process`: Initializes several global variables with specific byte values, performs conditional checks on memory locations, updates memory with a specific byte value, and then processes data in a loop with a decrementing counter.
- `frag_bsr_moveq_lea_movea_move_bra`: Short code fragment that calls another routine, then loads 0 into d0, then calls another routine, then loads the address of a location in the code into a5, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a6, then calls another routine, then copies 150 to d0, then jumps to another point in the code.
- `process_game_data`: Processes byte data through loops with decrementing counters, calls various routines, and handles conditional execution based on bit tests.
- `frag_move`: Short code fragment that copies 3 to a fixed memory address, then copies 0 to a fixed memory address (3 times in a row).
- `update_counters_and_execute`: Decrements multiple global counters by specific amounts, resets some to predefined values when conditions are met, updates memory locations with byte values, and then processes data in a loop with a decrementing counter.
- `configure_and_dispatch`: Calls another routine to process a global value, stores a constant byte value at a specific memory location, loads another global value, performs bitwise operations on it, and dispatches based on a condition.
- `frag_lea_bsr_moveq_bra`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_lea_bsr_moveq_bra_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then loads 8 into d0, then jumps to another point in the code.
- `update_object_state_8`: Updates object state by processing conditional checks, performing bitwise operations, and calling positioning routines with calculated offsets.
- `frag_moveq_move_addq_dbra_rts`: Short code fragment that loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 4 to a0, then loops back while counting down d7, then returns.
- `copy_and_or_bytes`: Copies bytes from a source buffer to a destination, performs bitwise OR operations between consecutive bytes, and stores the results at specific offsets in the destination.
- `apply_bitwise_operations`: Processes pairs of bytes from a source buffer, applies bitwise NOT and AND operations with a mask, then performs OR operations to update values in the destination buffer at multiple offsets.
- `initialize_and_copy_bytes`: Initializes a byte to zero, copies bytes from source to destination, and stores the first byte at three specific offsets while copying the second byte to another offset.
- `perform_bitwise_and_or_operations`: Processes pairs of bytes from source buffer, performs OR and NOT operations on them, then applies AND and OR operations with destination values at multiple offsets.
- `frag_move_asl_add_sub_lea_adda_moveq_ad`: Short code fragment that copies d0 to d1, then shifts d0 left by 4, then adds d1 to d1, then subtracts d1 from d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 6 into d7, then adds 2 to a1, then returns.
- `process_word_data_with_masking`: Reads word values from source buffer, computes a bitwise NOT of their OR result, then applies AND and OR operations to update destination values at specific offsets using the computed mask.
- `apply_bitwise_and_operations`: Processes pairs of words from source buffer, computes a bitwise NOT of their OR result, then applies AND operations with destination values at multiple offsets while performing OR operations on some.
- `combine_and_mask_word_data`: Reads word data from source, performs OR and NOT operations between pairs, then applies AND and OR operations to update destination values at specific offsets using the computed mask.
- `process_byte_data_with_shifts`: Processes byte data through a subroutine that rotates bits, combines results with OR operations, and applies bitwise AND and OR operations to update destination values at multiple offsets.
- `frag_move_asl_sub_lea_adda_moveq_addq_r`: Short code fragment that copies d0 to d1, then shifts d0 left by 6, then shifts d1 left by 2, then subtracts d1 from d0, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 14 into d7, then adds 2 to a1, then returns.
- `perform_bitwise_operations_on_bytes`: Reads bytes from source buffer, computes a bitwise NOT of their OR result, then applies AND and OR operations to update destination values at specific offsets using the computed mask.
- `frag_bsr_move_addq_dbra_rts`: Short code fragment that calls another routine, then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then copies the memory at a0 (advancing a0) to the memory at a1, then adds 4 to a1, then loops back while counting down d7, then returns.
- `apply_bitwise_operations_2`: Processes bytes from a source buffer through multiple routine calls, performs bitwise OR, NOT, and AND operations on word values, stores results at specific offsets in a destination buffer, and iterates through a loop using a decrementing counter.
- `frag_asl_lea_adda_moveq_addq_rts`: Short code fragment that shifts d0 left by 5, then loads the address of a location in the code into a0, then adds d0 to a0, then loads 15 into d7, then adds 2 to a1, then returns.
- `rotate_and_count_loop`: Sets up registers with initial values, performs a loop that decrements a counter while rotating bits in registers, then returns without modifying any data.
- `frag_moveq_roxr_dbra_rts`: Short code fragment that loads 7 into d5, then rotates d0 right through the extend flag by 2, then rotates d2 right through the extend flag by 1, then loops back while counting down d5, then returns.
- `rotate_and_merge_bits`: Rotates bit patterns from a table and merges them into bit planes using bitwise operations, then configures custom blitter registers and initiates multiple blitter operations with specific parameters.
- `initialize_structure_fields`: Sets multiple fields in a data structure including pointers and a word value, then advances pointers and loops through a counter.
- `frag_lea_move_jmp`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies an address to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_3`: Short code fragment that loads the address of a location in the code into a1, then copies 10000 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_4`: Short code fragment that loads the address of a location in the code into a1, then copies 1000 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_5`: Short code fragment that loads the address of a location in the code into a1, then copies 100 to d2, then jumps to the address in a2.
- `frag_lea_move_jmp_6`: Short code fragment that loads the address of a location in the code into a1, then copies 10 to d2, then jumps to the address in a2.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a0)+, then returns.
- `frag_moveq_sub_bmi_addq_bra_move_add_jm`: Short code fragment that loads 0 into d1, then subtracts d2 from d0, then branches if the last result was negative, then adds 1 to d1, then jumps to another point in the code, then copies d1 to the memory at a0 (advancing a0), then adds d2 to d0, then jumps to the address in a1.
- `compute_byte_value`: Performs subtraction between two values, increments a counter if the result is non-negative, stores the counter to memory, and handles conditional jumps based on the counter value.
- `process_byte_data`: Loads a byte from memory, processes it in a loop with a decrementing counter, and calls another routine while advancing pointers.
- `frag_moveq_move_bmi_jsr_movea_rts`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was negative, then copies a1 to the stack, then calls the routine whose address is in a6, then copies the top of the stack to a1, then returns.
- `frag_moveq_bsr_addq_cmp_ble_rts`: Short code fragment that loads 0 into d4, then calls another routine, then loads 0 into d0, then calls another routine, then adds 1 to d4, then compares d4 with 39, then branches if the comparison was less or equal, then returns.
- `frag_moveq_bsr_subq_bge_rts`: Short code fragment that loads 39 into d4, then calls another routine, then loads 0 into d0, then calls another routine, then subtracts 1 from d4, then branches if the comparison was greater or equal, then returns.
- `copy_memory_blocks`: Copies data between memory locations using word-sized operations, advances pointers by calculated amounts, and repeats the process for a fixed number of iterations.
- `process_data_loop`: Processes a sequence of data entries by loading bytes from memory, calling another routine with each entry, and advancing pointers through a loop that decrements a counter.
- `fill_memory_pattern`: Calculates an address offset, copies bytes from a source to destination with specific pattern filling, and advances the destination pointer through a loop.
- `transfer_word_data`: Transfers word values between memory locations in a structured pattern, advances pointers, and repeats the process for a fixed number of iterations.
- `frag_movea_lea_bra`: Short code fragment that copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `update_and_check_value`: Increments a value with an offset, clamps it to a maximum limit, checks sign and bit flags, and returns early if conditions are not met.
- `update_object_state_3`: Updates an object's state by clearing certain memory locations, checking flags, modifying linked list entries, and performing conditional operations based on comparisons with global values.
- `calculate_and_set_flags`: Computes differences between word values, sets flags based on comparison results, and configures memory fields with specific values depending on the calculated differences.
- `frag_movea_move_sub_bmi_st_bra_clr_rts`: Short code fragment that copies a fixed memory address to a1, then copies the memory at an offset from a1 to d0, then subtracts the memory at an offset from a0 from d0, then branches if the last result was negative, then sets the memory at an offset from a0 to all ones, then jumps to another point in the code, then clears the memory at an offset from a0, then returns.
- `copy_and_modify_object`: Copies object data from one location to another, updates object properties based on a lookup table value, and modifies flags and position coordinates depending on the value.
- `check_and_update_object`: Reads bytes from two memory locations, XORs them, and checks a specific bit.
- `compare_and_modify_flags`: Compares coordinate differences between two structures, modifies flags based on comparison results, and sets bits in structure fields according to conditional logic.
- `set_flag_and_decrement`: Reads a bit from memory, sets or clears a flag in a structure based on the bit value, and decrements a word field in another structure.
- `initialize_enemy_object`: Initializes a new enemy object by setting up its properties, linking it into lists, and configuring its state flags.
- `adjust_game_parameters`: Adjusts game parameters based on comparisons between values, performs arithmetic operations, and updates coordinate values with calculated results.
- `initialize_game_state_2`: Initializes game state variables, configures blitter settings through multiple routine calls, and manages a counter loop that updates global variables before branching based on a condition.
- `frag_lea_moveq_bsr_bra`: Short code fragment that loads the address of a location in the code into a7, then loads 25 into d7, then calls another routine (5 times in a row), then jumps to another point in the code.
- `initialize_game_loop`: Initializes game state variables and iterates through a sequence of operations, updating counters and calling other routines with specific parameters.
- `frag_moveq_bsr_dbra_rts`: Short code fragment that loads 0 into d0, then calls another routine, then loops back while counting down d7, then returns.
- `update_position_bounds`: Updates a position value based on bit flags and clamps it within specific bounds, then sets or clears a flag based on another bit state.
- `frag_clr_bra_2`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `frag_ori_3`: Short code fragment that merges 149 into d1, then merges 150 into d2, then merges 147 into d2, then merges 145 into d0.
- `handle_state_change`: Processes state changes by comparing a value with specific constants and updating memory locations accordingly, then sets a bit in the input structure.
- `frag_move_bra_4`: Short code fragment that copies 144 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bclr_subi_rts`: Short code fragment that copies 146 to the memory at an offset from a0, then clears bit 0 of the memory at a0, then copies the memory at an offset from a1 to d0, then subtracts 64 from d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_lea_moveq_movea_btst_bne_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a3, then loads 5 into d7, then copies the memory at a3 (advancing a3) to a2, then tests bit 0 of the memory at a2, then branches if the last result was not zero, then loops back while counting down d7, then loads 1 into d7, then returns.
- `copy_object_data`: Copies specific data fields from one memory location to another, clears a bit in the destination, and calls another routine to handle state changes.
- `frag_btst_bne_subq_bmi_bsr_bra`: Short code fragment that tests bit 0 of the memory at a0, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a0, then branches if the last result was negative, then calls another routine, then jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 0 of the memory at a0, then returns.
- `perform_collision_check_3`: Executes a collision check by calling another routine, performing bit tests on memory locations, and branching based on the results of those tests in a loop.
- `frag_addq_bset_move_addi_movea_moveq_bs`: Short code fragment that adds 2 to a7, then sets bit 0 of the memory at a1, then copies 24 to the memory at an offset from a0, then adds 150 to a fixed memory address, then copies the memory at an offset from a5 to a1, then loads 3 into d0, then calls another routine, then jumps to another point in the code.
- `initialize_object_slot_2`: Initializes an object slot by loading data from tables, copying values to memory locations, updating counters, and linking the slot into a doubly-linked list structure.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `calculate_interpolated_value`: Calculates an interpolated value using a lookup table and performs arithmetic operations to determine a final result stored in memory.
- `configure_blitter_loop`: Initializes blitter registers with specific values and executes a nested loop of operations, decrementing a global counter and updating blitter configuration before each iteration.
- `initialize_blitter`: Configures blitter registers with specific values for graphics operations, then performs multiple subroutine calls in nested loops.
- `initialize_object_data`: Copies register values to offsets in a structure, sets a word value at an offset, returns immediately, then performs multiple subroutine calls with various parameters and loop operations that process data through several memory locations.
- `transfer_and_process_data`: Transfers data between memory locations in a structured pattern, performs bitwise operations on byte pairs, and processes color data through multiple iterations of memory copying.
- `frag_lea_movea_bra_4`: Short code fragment that loads the address of a location in the code into a5, then loads the address of a location in the code into a6, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `frag_addq_bsr_move_or_lea_dbra_rts`: Short code fragment that adds 2 to a1, then calls another routine, then copies the memory at a0 (advancing a0) to d0, then merges d0 into the memory at a1, then merges d0 into the memory at an offset from a1 (3 times in a row), then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `frag_addq_bsr_move_lea_dbra_rts`: Short code fragment that adds 2 to a1, then calls another routine, then copies the memory at a0 to the memory at a1, then copies the memory at a0 to the memory at an offset from a1 (2 times in a row), then copies the memory at a0 (advancing a0) to the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `copy_and_modify_pattern_data`: Copies data from one memory location to another in a structured pattern, then modifies the copied data by rotating bits and applying bitwise operations.
- `frag_lea_mulu_adda_moveq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then multiplies d0 by 12 (unsigned), then adds d0 to a0, then loads 11 into d7, then returns.
- `copy_and_shift_pattern_data`: Copies data between memory locations with offset calculations, performs bit shifting operations on source data, and stores the results in destination locations.
- `initialize_rendering`: Initializes rendering parameters by setting up memory locations with specific values, performing loop operations to process data, and updating global variables based on comparisons.
- `execute_loop_with_conditions`: Executes nested loops with conditional checks that call other routines, decrementing counters until reaching zero or encountering a specific bit condition.
- `frag_lea_moveq_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 1 into d0, then calls another routine (2 times in a row), then returns.
- `copy_and_process_tile_data`: Copies tile data from one memory location to another, then processes bit flags and updates global variables based on conditional checks, looping until a specific condition is met.
- `initialize_rendering_loop`: Sets up a loop for rendering operations by loading addresses from memory, copying data to a specific location, and then processing that data through another routine.
- `frag_movea_lea_moveq_addq_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a2, then loads the address of the memory at an offset from a2 into a2, then loads 15 into d7, then adds 4 to a2, then clears the memory at a2 (advancing a2), then loops back while counting down d7, then returns.
- `frag_tst_bmi_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then jumps to another point in the code, then returns.
- `frag_jsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then returns.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `decrement_and_reload`: Decrements a counter at offset 40 of a structure, and if the counter reaches zero, reloads it with data from a buffer and updates a pointer.
- `frag_move_bset_rts`: Short code fragment that copies a1 to the memory at an offset from a0 (2 times in a row), then copies the memory at an offset from a1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then sets bit 3 of the memory at a0, then returns.
- `validate_and_process_input`: Checks if certain conditions are met using comparison operations, returns early with a negative value if they are not satisfied, otherwise continues to process input data and performs calculations before jumping to an indirect address.
- `process_bit_flags_and_calculate`: Processes bit flags in a loop structure, performs bitwise operations on memory values, and calculates results based on comparison conditions.
- `evaluate_collision_conditions`: Evaluates collision conditions by checking bit states and performing arithmetic operations, returning specific values based on the outcome of these checks.
- `update_position_and_collision`: Updates position coordinates based on velocity and performs collision detection with terrain, modifying object state flags according to collision results.
- `calculate_height_offset`: Reads a word from memory at offset 6 of the input structure, masks it with 511, uses the result as an index to access a table, reads three bytes from that table location, and calculates a height value based on the third byte and the first byte of the table entry.
- `perform_collision_check_2`: Compares two bytes using XOR operation, checks bit 4 of the result, and if it's not set, performs a series of calculations involving table lookups and comparisons to determine if a collision occurs.
- `calculate_object_position`: Calculates object position values by performing bitwise operations on input data, loads a table address using shifted index values, and then performs conditional checks based on the calculated results.
- `validate_object_properties`: Validates object properties by comparing memory values, performing bit operations on flags, and conditionally setting bits in a structure.
- `setup_object_properties_2`: Initializes object properties by setting various fields in memory, performs conditional bit operations based on input flags, and then jumps to an address determined by a table lookup.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_cmpi_bge_bra`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bge_bra`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was less, then compares a fixed memory address with 512, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bra`: Short code fragment that compares a fixed memory address with 512, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmpi_bge_bra_2`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bge_bra_2`: Short code fragment that compares a fixed memory address with 224, then branches if the comparison was less, then compares a fixed memory address with 512, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_blt_bra_2`: Short code fragment that compares a fixed memory address with 416, then branches if the comparison was less, then jumps to another point in the code.
- `frag_cmpi_blt_move_bra`: Short code fragment that compares a fixed memory address with 912, then branches if the comparison was less, then copies 316 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bge_bra_3`: Short code fragment that compares a fixed memory address with 240, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_cmpi_ble_bra`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmpi_bgt_bra`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_cmpi_ble_bra_2`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was less or equal, then jumps to another point in the code.
- `frag_cmpi_bgt_bne_clr_bra`: Short code fragment that compares a fixed memory address with 128, then branches if the comparison was greater, then compares a fixed memory address with 4, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_4`: Short code fragment that copies 1 to the memory at an offset from a0, then returns.
- `frag_move_rts_5`: Short code fragment that copies 3 to the memory at an offset from a0, then returns.
- `frag_move_rts_6`: Short code fragment that copies 127 to the memory at an offset from a0, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a0 (2 times in a row), then copies 8224 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `frag_move_rts_8`: Short code fragment that copies 2 to the memory at an offset from a0, then copies 8224 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then returns.
- `frag_btst_beq_move_st_bra`: Short code fragment that tests bit 4 of the memory at a6, then branches if the last result was zero, then copies 65344 to the memory at an offset from a0, then copies 87 to the memory at an offset from a0, then copies 16 to the memory at an offset from a0, then sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_bclr_jmp`: Short code fragment that clears bit 7 of the memory at an offset from a4, then jumps to another point in the code.
- `frag_st_bra`: Short code fragment that sets the memory at an offset from a0 to all ones, then jumps to another point in the code.
- `frag_lea_jsr_jmp`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a4, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 199 to d7, then jumps to another point in the code.
- `frag_move_lea_asl_movea_jmp`: Short code fragment that copies a location in the code to d0, then loads the address of a location in the code into a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `initialize_object_slot_3`: Clears a global variable, reads from a table using a register value as index, processes entries in the table, and initializes object properties based on the table data.
- `update_object_state_9`: Processes conditional checks based on bitwise operations between structure fields, updates counters and flags, and calls routines to handle object state changes including position adjustments and collision detection.
- `frag_bclr_tst_beq_subq_bra`: Short code fragment that clears bit 6 of the memory at a0, then tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_addi_jmp`: Short code fragment that adds 1000 to a fixed memory address, then jumps to another point in the code.
- `configure_multiple_objects`: Configures multiple object instances by calling an initialization routine several times with different parameters, setting specific values in each object's memory structure including width, height, and animation data pointers.
- `frag_move_moveq_lea_bra`: Short code fragment that copies 1632 to a fixed memory address, then loads 9 into d7, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_moveq_jsr_move_dbra_rts`: Short code fragment that loads 4 into d0, then calls another routine, then copies the memory at a6 (advancing a6) to the memory at an offset from a0 (2 times in a row), then copies 92258 to the memory at an offset from a0, then loops back while counting down d7, then returns.
- `frag_lea_bsr_move_rts`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then returns.
- `frag_move_jsr_bsr_bne_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine (2 times in a row), then branches if the last result was not zero, then copies the top of the stack to a0, then returns.
- `frag_bra_4`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then copies a fixed memory address to the memory at an offset from a0, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_andi_beq_bsr`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_audio_parameters`: Sets up audio parameters by copying data from multiple locations into a structure, initializes several fields including volume and frequency settings, and configures DMA control registers for audio output.
- `frag_move_clr_rts`: Short code fragment that copies 15 to a fixed memory address, then clears a fixed memory address (4 times in a row), then returns.
- `update_shadow_dancer_state`: Updates animation state by reading from a table using index values, storing results in object memory, and performing conditional operations.
- `update_animation_state`: Updates animation state by reading from a table using index values, storing results in object memory, and performing conditional operations on hardware registers based on specific input conditions.
- `update_animation_frame`: Updates animation frame data by reading from a table using an index, storing the result in a structure, and copying specific fields to another memory location while updating pointers and flags.
- `play_audio_channels`: Configures and plays audio channels by setting up length and address registers for multiple audio channels based on bit flags in a global variable, then enables DMA channels and waits for completion.
