# Game 672 (Toki): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00672). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (968624 top-level bytes in 11 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 473 raw-word lines |
| Functions named and described | pass, 507 of 507 named (0 author symbols), 507 of 507 described (132 by rule, 305 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5677 of 5677 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 130388 bytes, 20 functions |
| Independent decoder cross-check (Ghidra against capstone) | 14043 of 14047 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 15794 |
| code | 52852 |
| data | 841034 |
| padding | 64 |
| unused | 58880 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Toki.adf:bootblock | 1 | 18 | 1 |
| logged disk load from Toki.adf boot-block load | 1 | 163 | 2 |
| logged disk load from Toki.adf boot-block load | 1 | 73 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 174 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 345 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 189 | 13 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5109 | 179 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4990 | 217 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2297 | 52 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 1 |
| Toki.adf:blocks 22-133 (bytes 11264-68608)#unpacked (raw code file, load address unknown) | 1 | 654 | 20 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |

## Cases handled

- Toki/Toki.adf: custom-format (non-DOS) disk, 1643 non-empty blocks: matched against track-loaded segments
- Toki/Toki.adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- Toki/Toki.adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 139 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 330 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 164 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2223 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 658 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k3r1s1): 7 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 20 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate, 1 displacement, 1 operand, 1 branch displacement
- Toki/Toki.adf: 2 logged loads cover 6656 bytes of the image
- Toki/Toki.adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- Toki/Toki.adf: blocks 4-10 (bytes 2048-5632) outside the filesystem hold data, not code (opcode density 0.017, entropy 5.83)
- Toki/Toki.adf: blocks 22-133 (bytes 11264-68608) hold a Ice: Pack-Ice v2.0 - v2.20 stream (57344 -> 130388 bytes)
- Toki/Toki.adf:blocks 22-133 (bytes 11264-68608)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- Toki/Toki.adf: blocks 136-179 (bytes 69632-92160) outside the filesystem hold data, not code (opcode density 0.017, entropy 4.42)
- Toki/Toki.adf: blocks 1742-1759 (bytes 891904-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.87)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 32 bytes, added as run-time units
- 1 never-loaded region(s), 130388 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 740352 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `render_frame_data` (runtime segment an address): Processes frame rendering data by calculating screen positions, setting color registers, and managing display buffer updates through multiple hardware register operations. Kind: disk hardware check. Pass path: The check passes when `iVar2 + iVar1 <= extraout_A0` is true, and the routine continues to execute `u5__sub_00FE()` and loops back to `u5__l0_0044`. If the condition fails, it returns early via `u5__sub_007E()`..

## Functions


### Toki.adf:bootblock

- `load_segments_and_patch_code`: Reads two disk segments into memory with device I/O and copies a block of data to a second buffer.

### logged disk load from Toki.adf boot-block load

- `emit_word_and_shift_bitstream`: Reads a longword from the stream behind the input pointer, stores a 16-bit word combining its low byte with the high byte of a register, and returns the longword shifted right with its top bit set.
- `shift_bit_buffer_by_count`: Shifts a bit buffer right one bit per loop iteration for the count held in a register.

### logged disk load from Toki.adf boot-block load

- `frag_moveq_move_dbra_jmp`: Short code fragment that loads 64 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `frag_jsr_move_jmp`: Short code fragment that calls another routine, then copies an address to a fixed memory address, then copies 14336 to a fixed memory address, then jumps to another point in the code.
- `frag_move_cmpi_beq_lea_bra`: Short code fragment that copies 17733 to a fixed memory address, then compares a fixed memory address with 17733, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_cmpi_bne_lea_bra`: Short code fragment that copies 17733 to a fixed memory address, then compares a fixed memory address with 17733, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_cmpi_bne_lea_bra_2`: Short code fragment that copies 17733 to a fixed memory address, then compares a fixed memory address with 17733, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 24580 to a fixed memory address, then copies a0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_hardware_status`: Decrements two counters in a loop and checks bits 6 and 7 of a hardware register, potentially writing to a global variable and branching based on a comparison with a global word.
- `poll_cia_disable_dma_then_wait`: Polls CIAA_PRA with d3 and d4 delays, disables interrupts and DMA, waits on VPOSR fifty-one times, then restores DMA.
- `update_timer_logic`: Calls another routine and then modifies a global variable and a 16-bit counter based on conditional checks and comparisons.
- `populate_address_table`: Calculates four 32-bit values by adding a constant to a value retrieved from a global variable and stores each 32-bit value into a global variable as two separate 16-bit words.
- `update_circular_buffer`: Decrements a 16-bit counter in a global variable and, if it reaches zero, performs a series of word transfers between global variables and a table, then updates a pointer with a mask.
- `check_two_counters`: Tests a word at a global address and calls another routine if it is zero, then tests a second word at a different global address and calls another routine if it is zero.
- `copy_string_table`: Decrements a global variable and, if it reaches zero, copies fifteen words from a source pointed to by a register to a destination at a fixed address, then calls another routine.
- `decrement_and_set_register`: Decrements a 16-bit global variable and, if it reaches zero, sets register d5 to one.
- `process_bitmask_table`: Iterates through a table of 32 words using nested loops to perform conditional subtractions or bitwise masking based on values in d5, then increments a global 16-bit counter and resets it along with two other global variables when the counter reaches 16.
- `initialize_data_structures`: Sets several global status bytes and updates structure members via pointers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_row_load_slot_timers`: When a flag byte holds a space character, it advances a row index modulo 24, loads three slot pointers and timer values from a 14-byte table entry and sets their active flags.
- `decode_control_record_fields`: When the first byte of a record is nonzero it stores values derived from a lookup table into the state block.
- `interpret_sequence_command_stream`: Reads opcodes from a byte stream: one opcode loads fields from a lookup table and sets flags, another sets a value from its parameter, and a terminating opcode ends processing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_frame_data`: Processes frame rendering data by calculating screen positions, setting color registers, and managing display buffer updates through multiple hardware register operations.
- `frag_move_bra`: Short code fragment that copies 5632 to d1, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies 12288 to d1, then loops back while counting down d1, then returns.
- `poll_disk_status`: Waits for a specific disk status bit to clear by polling a memory location, then sets multiple registers with specific values before returning zero or minus one based on a timeout condition.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at an offset from a4, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra_clr_rts`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then sets bit 1 of the memory at a4, then calls another routine (2 times in a row), then jumps to another point in the code, then clears the memory at a2, then returns.
- `frag_addq_move_btst_bne_bclr_bsr_bchg_r`: Short code fragment that adds 1 to the memory at a2, then copies the memory at a2 to d1, then tests bit 0 of d1, then branches if the last result was not zero, then clears bit 1 of the memory at a4, then calls another routine (2 times in a row), then flips bit 2 of the memory at a4, then calls another routine, then returns.
- `frag_bclr_nop_bset_bsr_bra`: Short code fragment that clears bit 0 of the memory at a4, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a4, then calls another routine, then jumps to another point in the code.
- `step_position_toward_target`: Reads a target byte and sets control bits according to whether the current value is above or below it, then repeats a helper call for the number of steps between the two values and stores the last returned byte.
- `decode_data_stream`: Processes a data stream by performing bitwise operations and comparisons, returning a success or failure indicator based on the results of these operations.
- `find_sync_word`: Scans forward through data for a sync word, reads the following word, and returns its high byte scaled by 512.
- `merge_odd_even_bit_streams`: Combines two longwords by taking the bits at even positions from the second and the bits at odd positions from the first, shifted into place.
- `frag_move_or_rts`: Short code fragment that copies the memory at a5 to the memory at an offset from a1, then merges d1 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `shift_and_copy_data`: Shifts data from one memory location to another using a loop with decrementing counter, then copies the shifted data back to a third location while rotating bytes backward three times.
- `copy_and_shift_data`: Copies data from a table through a pointer while shifting values, then stores the result in another location.
- `rotate_bytes_backward`: Rotates bytes from a memory location backward by eight bits and repeats this operation three times before returning.
- `check_conditional_bits`: Returns immediately if the 31st bit of a 32-bit value is set or if the 0th bit of a 16-bit value is clear; otherwise it returns.
- `shift_32bit_value_left`: Shifts a 32-bit value in d7 left by one bit for each iteration of a loop counted by d0, accumulating the carry-out bits into d1 via addx, and returns with the final shifted value in d7 and the accumulated carry bits in d1.
- `initialize_dma_and_interrupts`: Initializes DMA and interrupt settings by configuring hardware registers including DMACON, INTENA, and custom chip registers, then clears multiple global variables and sets specific values in memory locations.
- `initialize_game_loop`: Initializes game loop parameters including DMA settings, interrupt configuration, and global state variables.
- `execute_game_loop_iteration`: Executes a game loop iteration by calling multiple subroutines and decrementing counters until both a general counter and a loop counter reach zero.
- `check_collision_bounds_2`: Performs boundary collision checks between two structures by comparing coordinates and dimensions, setting flags and updating position data when collisions are detected.
- `frag_btst_beq_subi_move_clr_rts`: Short code fragment that tests bit 3 of d0, then branches if the last result was zero, then subtracts 24 from the memory at an offset from a5, then copies 65530 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d6, then masks d1 with d6, then adds d1 to d1, then merges d1 into d0, then returns.
- `update_position_and_velocity`: Updates position and velocity values for an object by adding calculated deltas to current coordinates and storing the results back to memory locations.
- `frag_lea_move_subq_add_movea_bmi_jmp`: Short code fragment that loads the address of a fixed memory address into a6, then copies a fixed memory address to d4, then subtracts 1 from d4, then adds d4 to d4 (2 times in a row), then copies an indexed entry from a6 to a6, then copies the memory at a6 (advancing a6) to d4, then branches if the last result was negative, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `validate_collision_bounds`: Checks if certain coordinate values fall within specified bounds and updates global variables based on the comparison results, then calls another routine indirectly.
- `accumulate_coordinates`: Accumulates coordinate values from memory locations and returns the sum of these values plus an input parameter.
- `update_collision_flags`: Updates collision-related flags and counters based on coordinate comparisons, then calls another routine using an index from the stack.
- `handle_collision_response_b`: Processes collision detection results by comparing coordinate values against thresholds, clearing a flag, setting bit 3 of a control byte, and updating counter and position data.
- `handle_collision_response_c`: Processes collision detection results by comparing coordinate values against thresholds, clearing a flag, setting bit 2 of a control byte, and updating counter and position data.
- `update_game_state`: Updates internal game state variables based on coordinate comparisons, clears and sets a flag bit, and modifies a counter before calling another routine.
- `process_collision_detection`: Performs comprehensive collision detection by comparing multiple coordinate ranges, updates flags and position data based on collision results, and handles different response paths depending on conditions.
- `check_conditions_and_call`: Tests multiple comparison conditions between register values and table entries, sets global variables to specific values when conditions are met, and calls another routine through an indirect jump if a table entry is non-negative.
- `calculate_and_update_flags`: Performs arithmetic operations on register values, compares results with table entries, updates multiple global variables based on comparison outcomes, and calls another routine through an indirect jump if a table entry is non-negative.
- `frag_movem_move_bsr_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d2, then copies a fixed memory address to d0, then calls another routine (2 times in a row), then jumps to another point in the code.
- `calculate_position_offsets`: Calculates position offsets using coordinates from a structure, performs arithmetic operations on these values, and clears a global variable before calling another routine.
- `tiny_eor_rts_rts`: Small routine of 3 instructions that exclusive-ors d1 into d0, then returns, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies (a0)+ to d1, then returns.
- `load_address_and_jump`: Loads a table address into a6, reads a word from a global variable, decrements it, uses it as an index to load another address into a6, reads a word from that location, and jumps to an address calculated from the word value.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `perform_collision_check`: Performs collision detection by comparing coordinate ranges and dimensions, updating global variables when conditions are met, and calling indirect routines based on table lookups.
- `check_collision_condition_a`: Compares coordinate values against bounds and sets a global variable to one if the conditions are met, then calls another routine indirectly.
- `check_collision_condition_b`: Compares coordinate values against bounds and sets a global variable to two if the conditions are met, then calls another routine indirectly.
- `check_collision_condition_c`: Compares coordinate values against bounds and sets a global variable to three if the conditions are met, then calls another routine indirectly.
- `check_collision_condition_d`: Compares coordinate values against bounds and sets a global variable to 255 if the conditions are met, then calls another routine indirectly.
- `validate_movement_constraints`: Validates movement constraints by comparing coordinates with various thresholds, updates global variables based on these comparisons, and calls another routine indirectly.
- `check_boundary_conditions`: Checks boundary conditions against coordinate values and sets specific flags in a global variable before calling another routine indirectly.
- `validate_collision_2`: Checks if certain conditions are met involving coordinates and dimensions, and updates a global variable to 1 if the conditions are satisfied.
- `jump_to_collision_handler`: Loads a table address and performs an indirect jump to a collision handler routine using a calculated offset from a global variable.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `process_collision_operations`: Performs a series of collision detection routines through function pointers, then performs conditional operations based on global flags before returning.
- `process_game_objects`: Processes game objects by calling multiple routines through a function pointer table, with conditional execution based on a global variable's value and bit status.
- `execute_sequence`: Executes a series of function calls based on a global variable's state, with conditional branches determining which functions to call.
- `execute_routine_table`: Reads a global variable and if zero, executes a series of function calls through a table pointed to by a1 register.
- `copy_and_process`: Copies data from a table to another location while checking a condition, then performs multiple calls and modifies hardware registers based on loop iterations.
- `frag_move_pea_jmp`: Short code fragment that copies 127 to the memory at a4, then pushes the address of a location in the code onto the stack, then jumps to the address in a5.
- `execute_table_calls`: Loads addresses from multiple tables and executes routines through a function pointer, with conditional execution based on a global variable's value and bit state, then returns.
- `frag_bset_jsr_bclr_movea_rts`: Short code fragment that sets bit 7 of the memory at a4, then sets bit 3 of the memory at a4, then calls the routine whose address is in a5, then clears bit 3 of the memory at a4, then calls the routine whose address is in a5, then sets bit 3 of the memory at a4, then copies the top of the stack to a6, then returns.
- `call_collision_routines`: Calls multiple collision-related routines sequentially by loading different memory addresses and executing function pointers stored in a table.
- `perform_collision_operations`: Calls a series of collision detection routines through function pointers, then performs conditional operations based on global flags before returning.
- `execute_collision_checks`: Executes multiple collision detection routines using different data structures and then returns.
- `check_collision`: Performs collision detection between two rectangular areas using coordinates and dimensions from a structure, updating global variables and status bits based on the result.
- `validate_collision_data`: Processes a series of 1006 longwords from memory, performs bitwise AND operations with a global value, sums the results, and compares the sum with a value returned by another routine.
- `initialize_collision`: Initializes collision detection state by setting a global variable to -1, clearing a byte at offset 10 of a structure, and writing specific values to several memory locations.
- `check_collision_a`: Performs collision detection by comparing coordinates from a structure against boundary values and sets a global flag when conditions are met.
- `frag_tst_beq`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero.
- `check_collision_b`: Executes collision detection logic using coordinate comparisons from a structure and updates a global flag based on the results of multiple boundary checks.
- `check_collision_c`: Conducts collision detection by comparing structure coordinates against boundaries and sets a global flag when specific conditions are satisfied.
- `check_collision_parameters`: Validates collision detection parameters by examining byte flags and coordinate values from a structure, performing multiple comparisons against global table values, and sets a global flag to 255 if all conditions are met.
- `validate_collision`: Validates collision parameters by comparing byte values and coordinate ranges, then sets a global flag if all conditions pass.
- `frag_moveq_move_add_jmp`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `manage_object_flags`: Sets and clears global flags, calls multiple routines with different addresses, and toggles a memory flag before returning to the caller.
- `process_object_updates`: Initializes a global variable to 255, executes a series of routine calls with a fixed address, and then toggles another global variable before returning.
- `handle_collision_sequence`: Sets a global variable to 255, performs multiple routine calls with different addresses, checks a condition on another global variable, and then toggles the second global variable before returning.
- `initialize_dma_parameters`: Initializes DMA parameter data by processing a buffer, calculating offsets, copying memory locations, and setting various fields in a structure.
- `update_dma_channels`: Manages DMA channel configuration and updates video display parameters by processing animation data and modifying hardware registers, including enabling DMA channels and setting bit 15 of DMACON.
- `frag_beq_subq_movea_move_sub_bra`: Short code fragment that branches if the last result was zero, then subtracts 1 from the memory at a6 (advancing a6), then copies the memory at a6 to a1, then copies the memory at a1 (advancing a1) to d0, then copies a1 to the memory at a6 (advancing a6), then subtracts d0 from the memory at a6, then jumps to another point in the code.
- `update_dma_control`: Updates DMA control registers based on video position tracking and global state flags, writing specific values to hardware registers and managing a global byte variable.
- `process_dma_parameters`: Processes DMA parameter data by reading from a buffer, calculating offsets, copying memory locations, and setting various fields in a structure based on conditional logic.
- `process_animation_data`: Reads animation command bytes from a buffer, updates position and state variables based on command types, and manages frame counters and bit flags in global memory.
- `conditional_object_processing`: Initializes a global variable to 255, conditionally skips a series of routine calls based on another global variable's value, and then performs additional routine calls before toggling the second global variable and returning.
- `frag_bsr_btst_bne_sf_rts`: Short code fragment that calls another routine, then tests bit 4 of the memory at an offset from a4, then branches if the last result was not zero, then clears the memory at an offset from a5, then returns.
- `manage_flag_operations`: Sets a global variable to 255, executes multiple routine calls, checks a bit in memory, and conditionally modifies the global variable before performing more routine calls and toggling the second global variable.
- `initialize_and_process`: Clears a global variable, executes routine calls with specific addresses, sets the global variable to 255, and then toggles another global variable before returning.
- `update_object_flags`: Sets a global variable to 255, executes routine calls with specific addresses, clears and sets the global variable, and then toggles another global variable before returning.
- `frag_lea_btst_beq_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then tests bit 5 of the memory at an offset from a0, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then jumps to another point in the code.
- `check_collision_2`: Tests for collisions between an object and elements in a table, updating flags and counters based on collision results, then returns.
- `initialize_game_state`: Initializes game state variables for a structure pointed to by a6, setting flags and counters, then returns.
- `update_game_state_3`: Reads multiple global variables and updates a structure pointed to by a0 based on conditional checks involving bit tests and comparisons.
- `rotate_and_branch`: Performs a bit rotation on a value and conditionally decrements a counter based on bit tests, with unconditional branches to different code paths.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_move_addi_addq_subq_st_rts`: Short code fragment that copies 57 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then adds 19 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then sets a fixed memory address to all ones, then returns.
- `frag_move_addq_subq_st_rts`: Short code fragment that copies 58 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then adds 1 to the memory at an offset from a0 (2 times in a row), then subtracts 1 from the memory at an offset from a0, then sets a fixed memory address to all ones, then returns.
- `frag_move_clr_tst_beq_st_rts`: Short code fragment that copies a fixed memory address to the memory at an offset from a0, then clears a fixed memory address, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then tests a fixed memory address, then branches if the last result was zero, then copies 7 to the memory at an offset from a0, then sets a fixed memory address to all ones, then returns.
- `frag_move_addq_subq_rts`: Short code fragment that copies 58 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then returns.
- `frag_move_addi_addq_subq_rts`: Short code fragment that copies 57 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then adds 19 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then returns.
- `initialize_game_object`: Clears a global variable, updates structure coordinates and flags, and returns without performing any conditional operations or additional calls.
- `update_game_objects`: Iterates through a table of object structures, updating their coordinates and state flags based on conditional logic involving a global variable and frame counters.
- `update_sprite_data`: Updates sprite position and state data in a structure pointed to by a2, with conditional adjustments based on a global flag.
- `initialize_object`: Initializes object properties including position, status flags, and velocity components.
- `handle_sprite_state`: Clears multiple global variables, loads data from memory locations into registers, performs conditional operations based on bit tests, and updates various global flags and coordinates before returning.
- `handle_sprite_flags`: Manages sprite-related flags and state variables by modifying memory locations through a series of move and logical operations, with conditional branching based on a test result.
- `frag_lea_move_sf_bra`: Short code fragment that loads the address of a location in the code into a1, then copies 3 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_sf_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies 2 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_st_bra`: Short code fragment that loads the address of a location in the code into a1, then copies 7 to a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `frag_lea_move_st_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies 4 to a fixed memory address, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `update_sprite_state`: Updates sprite state and properties based on input conditions, including movement calculations, bit testing, and conditional value assignments to memory locations.
- `update_string_index`: Updates a string processing index and copies characters from a buffer to a destination location, advancing the index after each copy.
- `update_enemy_position`: Updates enemy position and state based on game variables and movement tables, then sets multiple properties including velocity, acceleration, and status flags.
- `initialize_color_palette`: Initializes a color palette by setting up a loop that decrements a counter and writes values to a hardware register until the counter reaches zero.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `tiny_move_clr_rts`: Small routine of 3 instructions that copies 7 to d2, then clears d3, then returns.
- `tiny_move_clr_rts_2`: Small routine of 3 instructions that copies 249 to d2, then clears d3, then returns.
- `tiny_move_clr_rts_3`: Small routine of 3 instructions that copies 249 to d3, then clears d2, then returns.
- `tiny_move_clr_rts_4`: Small routine of 3 instructions that copies 249 to d3, then clears d2, then returns.
- `tiny_move_clr_rts_5`: Small routine of 3 instructions that copies 7 to d3, then clears d2, then returns.
- `tiny_move_clr_rts_6`: Small routine of 3 instructions that copies 7 to d3, then clears d2, then returns.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies 7 to d2, then copies 249 to d3, then returns.
- `tiny_move_move_rts_2`: Small routine of 3 instructions that copies 249 to d2, then copies 249 to d3, then returns.
- `tiny_move_move_rts_3`: Small routine of 3 instructions that copies 7 to d2, then copies 7 to d3, then returns.
- `process_input_sequence`: Reads input bytes from a buffer, processes them through table lookups, updates flags and memory locations based on comparisons, and handles specific byte values to control execution flow.
- `update_game_state_2`: Updates game state variables based on conditional comparisons with global flags and memory values, setting specific byte values in a structure and calling another routine when conditions are met.
- `set_collision_flags`: Sets collision detection flags and clears specific structure fields based on comparison results with global variables, then calls another routine to process the collision data.
- `frag_clr_lea_move_bsr_rts`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a1, then copies 2 to a fixed memory address, then copies a fixed memory address to the memory at an offset from a0, then calls another routine, then returns.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a location in the code into a1, then copies 65534 to a fixed memory address, then copies a fixed memory address to the memory at an offset from a0, then calls another routine, then returns.
- `frag_sf_lea_move_bsr_rts`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a1, then copies 2 to a fixed memory address, then copies a fixed memory address to the memory at an offset from a0, then calls another routine, then returns.
- `frag_st_lea_move_bsr_rts`: Short code fragment that sets a fixed memory address to all ones, then loads the address of a location in the code into a1, then copies 65534 to a fixed memory address, then copies a fixed memory address to the memory at an offset from a0, then calls another routine, then returns.
- `load_word_from_memory`: Loads words from memory locations using indexed addressing modes and decrements a pointer after each load operation.
- `store_word_with_offset`: Stores words to memory locations with offset calculations and decrements a pointer after each store operation.
- `set_byte_conditionally`: Sets a byte value in memory based on conditional checks involving register values and memory comparisons, then updates a global variable.
- `clear_and_set_byte`: Clears a global variable, sets a byte value in memory based on conditional checks involving register values and memory comparisons, then updates another global variable.
- `select_and_store_byte`: Selects different byte values to store in memory based on multiple conditional checks involving register values and memory comparisons.
- `initialize_and_update_flags`: Initializes several global variables, sets flags, updates memory locations with specific values, and conditionally changes a byte value based on a flag check.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then copies 1 to d2, then copies 0 to the memory at an offset from a0, then returns.
- `process_input_byte`: Processes an input byte value using table lookups with indexed addressing, clears certain flags, and updates memory locations based on comparison results.
- `process_byte_with_table_lookup`: Processes a byte value using table lookups with indexed addressing, clears certain flags, and updates memory locations based on comparison results.
- `frag_bset_subq_bclr_move_dbra_rts`: Short code fragment that sets bit 1 of the memory at a4, then subtracts 1 from the memory at an offset from a5, then clears bit 0 of the memory at a4, then sets bit 0 of the memory at a4, then copies d7 to the stack, then copies 6000 to d7, then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `initialize_structure_fields_2`: Initializes multiple fields in a data structure with specific values, performs arithmetic operations on coordinates, and calls other routines to update structure contents based on global state.
- `process_movement_data`: Processes movement-related data by loading coordinate offsets from tables, performing arithmetic operations on structure fields, and calling helper routines to update position values.
- `frag_lea_cmpi_bne`: Short code fragment that loads the address of a location in the code into a2, then compares a fixed memory address with 2, then branches if the last result was not zero, then loads the address of a location in the code into a2.
- `handle_position_update`: Handles position updates by loading coordinate data from memory tables, performing arithmetic operations on structure coordinates, and calling helper routines to process movement calculations.
- `initialize_structure_fields`: Initializes various fields in a data structure with specific values, copies word values to multiple offsets, and sets a byte value based on a global variable comparison.
- `frag_move_movea_cmpa_blt_lea_rts`: Short code fragment that copies a0 to the stack, then copies a fixed memory address to a0, then copies the memory at a0 (advancing a0) to d1, then compares a0 with an address, then branches if the comparison was less, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `update_object_positions`: Updates object coordinates based on position offsets and global state, modifies object properties including movement direction and status flags, and handles conditional updates for multiple objects in a structured data set.
- `update_object_positions_2`: Updates object coordinates by adding velocity values to position fields, toggles collision flags, and calls coordinate update routines for each of four objects in a loop.
- `process_object_movement`: Handles object movement logic by updating coordinates based on velocity, managing state flags, and calling coordinate update routines while iterating through multiple objects.
- `frag_moveq_move_add_jmp_2`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `update_object_states`: Processes object state updates including coordinates, animation frames, and entity counters while managing global flags and conditional logic based on variable values.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_object_state_and_sub_objects`: Checks a flag at offset 9 of a structure and, if not set, performs a range check against a table to initialize a sequence of five sub-objects with specific values.
- `advance_sequence_index`: Checks a bit in a structure, and depending on the result, either increments an index and retrieves a byte from a table or clears specific bytes in the structure.
- `process_complex_structure`: Checks flags in a structure, updates a global word, performs multiple word-based arithmetic and memory copies between structures using several calls, and performs multiple calls to another routine with various offsets.
- `check_collision_bounds`: Tests a bit in a structure and, if not set, iterates through a list of bounds to check if a coordinate range overlaps with any entry, potentially setting a bit and clearing bytes if a match is found.
- `verify_coordinate_overlap`: Checks a bit in a structure and, if not set, performs a loop to compare a coordinate range against a list of entries, updating the structure if an overlap is detected.
- `update_counter_values`: Compares a byte at offset 14 of a structure to a constant; if it is not less than 24, it negates a byte at offset 12, increments it, and updates offset 14 and 13 accordingly.
- `fetch_table_byte`: Retrieves a byte from a table using an index from a structure, updates the structure's index and value, and sets two global variables based on the retrieved byte.
- `update_object_state`: Checks a byte at offset 15 of a structure; if it is not zero, it increments that byte and copies a value from a table into offset 8 of the structure.
- `process_object_data`: Increments a byte at offset 15 of a structure and copies a value from a table into offset 8.
- `manipulate_and_stack_data`: Pushes three bytes from a source pointer into a destination stack, performs a series of redundant byte moves to a register, applies a bitwise OR with 19 to a byte, and then moves several bytes between various pointers and registers including a stack operation.
- `subtract_and_increment`: Subtracts a word from a global variable into d3, moves 90 into d4, subtracts the same global variable from d3 again, and increments a byte at offset 0 of a structure.
- `update_structure_values`: Checks a byte at offset 24 of a structure and, depending on bit 0 of offset 28, either copies two words from a table into offset 16 of the structure or updates offset 12 and 16 using values from a table and offset 10; otherwise, it uses a byte from offset 10 to index a table, adds the resulting value to offset 18, increments offset 10, and sets offset 8 to either 5 or 6.
- `increment_table_index`: Sets bit 0 of a byte at offset 28 in a0, reads a byte from a table using an index at offset 10 of a0, and if the table byte is non-zero, adds it to a 16-bit value at offset 18, increments the index, and sets a byte at offset 8 to 6 or 5.
- `update_entity_state_and_counters_2`: Updates various counters and state flags within a structure based on its current values, including incrementing an index into a table, modifying a timer, and setting a status byte at offset 8 based on specific values at offset 11.
- `update_status_flags_2`: Checks a byte at offset 24 of a structure in a0; if the byte is negative and bit 7 of the byte at offset 28 is set, it clears bit 7 of the byte at offset 24 and returns, otherwise it returns.
- `update_position_and_direction`: Checks bit 0 of a byte at offset 28 of a structure, and if certain conditions are met, modifies offsets 14 and 15 and calls another routine.
- `update_animation_frame_index`: Checks several status bits and a byte at offset 11 of a structure in a0; if conditions are met, it either sets bit 3 of offset 25 and clears offset 10, or it increments a value at offset 14, performs bitwise rotations and arithmetic on values at offsets 16 and 18, and calls another routine.
- `update_fixed_point_coordinates`: Checks two flags at offsets 11 and 28 of a structure in a0; if both are zero, it performs fixed-point arithmetic by updating a 16-bit value at offset 12 using a table lookup and bitwise rotations, then updates values at offsets 12 and 14 based on the result.
- `branch_to_animation_update_3`: Loads a byte from offset 9 of a structure in a0, multiplies it by 4, and performs an indirect jump to an offset calculated from that value.
- `branch_to_animation_update`: Branches to an offset within another routine.
- `jump_to_frame_update`: The routine is a single unconditional word-displacement branch that transfers control to a shared block elsewhere in the segment, so it performs no work of its own.
- `branch_to_animation_update_2`: Performs a short branch to a location within the update_animation_frame routine.
- `branch_to_another_routine`: Performs a short relative branch to an instruction located at a different address.
- `update_state_from_table_2`: Loads a byte from offset 10 of a structure, uses it to index into a table, and if the result is non-zero, updates offset 8 and increments offset 10, otherwise it returns.
- `branch_to_middle_of_routine_3`: Performs a short branch to a location inside another routine.
- `jump_to_shared_tail_2`: The routine consists solely of a single unconditional word-displacement branch (bra.w) into the middle of another routine, so it does no work of its own and simply transfers control there.
- `branch_to_internal_offset`: Performs a short branch to a specific location within another routine.
- `branch_to_offset_2`: Performs a short relative branch to a specific location within another routine.
- `branch_to_sequence_update`: Performs a short branch into another routine to continue the execution of a sequence and state update.
- `update_animation_frame`: Checks a flag at offset 28 of the structure; if set, it clears a byte at offset 24 and otherwise increments an index at offset 10 and fetches a new byte from a table to store at offset 8 of the structure.
- `update_state_from_table`: Loads a byte from offset 10 of a structure, uses it to index into a table, and if the result is non-zero, updates offset 8 and increments offset 10.
- `clear_structure_byte`: Loads a byte from offset 10 of a structure in a0, uses it as an index into a table via a1, and if the resulting byte is non-zero, clears a byte at offset 24 of the structure in a0 before returning.
- `update_object_state_2`: Updates a byte at offset 8 and increments a byte at offset 10 of a structure, or performs complex conditional updates to offsets 18, 24, 25, and 26 based on values in offset 12 and a table, and calls another routine.
- `update_sequence_and_state`: Iterates through a sequence of bytes from a table using an index at offset 10 of a structure, updating offset 8 with the retrieved value and incrementing the index.
- `increment_counter_conditionally`: Compares a byte at offset 10 of a structure with 20; if it is less than 20, it clears offset 18, otherwise it increments offset 12 by 6 and offset 10 by 1.
- `modify_registers_and_bits`: Subtracts 4 from d4, performs bit tests on d2 and d5, performs an OR operation on d4, subtracts 5 from d5, and performs a bit test on d2 and d0.
- `modify_registers_and_bits_2`: Adds 6 to d6, performs bit tests on d3 and d7, performs an OR operation on d1, and performs an AND operation on d2.
- `fetch_table_index`: Sets bit 7 and bit 6 of a byte at offset 29 of a structure, then uses a byte at offset 11 as an index into a table to copy a value into offset 9 of the structure and increments the index.
- `fetch_table_value`: Loads a word from a structure in a0, masks the upper bits, and if the result is non-zero, uses a byte from offset 10 of a0 as an index into a table to load a byte into d0; otherwise, it clears a byte at offset 24 of a0 and returns.
- `store_and_increment`: Stores the byte in d0 into offset 8 of a structure and increments the byte at offset 10 of the same structure.
- `validate_and_fetch_data`: Checks if a byte at offset 17 is non-zero and performs a distance calculation between a global variable and a word at offset 16 of a structure.
- `fetch_table_value_alt`: Loads a byte from offset 10 of a0, uses it as an index into a table to load a byte into d0, and if the result is zero, clears a byte at offset 24 of a0 and returns.
- `increment_structure_field`: Stores a byte from register d0 into a structure at offset 8 of a0, then increments the byte at offset 10 of the same structure before returning.
- `frag_btst_addi_ori_andi`: Short code fragment that tests bit d2 of d5 (2 times in a row), then adds 6 to d6, then merges 1 into d1, then tests bit d0 of d2, then masks d2 with 0.
- `update_index_from_table`: Sets a bit in a structure in a0 based on a value in d0, and if a byte at offset 1a is non-zero, reads a value from a table using an index at offset 9, increments that index, and clears a global variable.
- `frag_move_addq_clr_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then clears a fixed memory address, then returns.
- `select_direction_frame_or_clear`: Tests bit 7 at offset 28, selects a table from offset 27, fetches a frame using offset 10, or clears offsets 10 and 26.
- `store_frame_advance_and_spawn`: Stores d0 at offset 8, increments offset 10, and calls the next stage when that byte reaches 5.
- `initialize_directional_object`: Initializes an object through a1, copies direction and coordinates from a0, then adjusts movement and position for the nonzero direction case.
- `offset_object_right_and_up`: Adds 34 to the word at a1 offset 16, subtracts 4 from offset 18, and returns.
- `test_motion_vector_and_deactivate`: Loads signed movement bytes into d0 and d1, calls a collision calculation, then clears activity and sets bit 0 when d3 is nonzero.
- `advance_object_animation_and_facing`: Adds d0 and d1 to coordinates, advances animation counters, updates coordinates, toggles offset 26, and selects frame 2 or 4.
- `select_zero_direction_frame`: Writes frame 1 at a0 offset 8, changing it to frame 3 when offset 26 is nonzero.
- `finish_sequence_and_mark_six_objects`: Reads a frame table using offset 10; on its terminator clears offset 24 and sets bit 0 in six records spaced 30 bytes apart.
- `store_sequence_frame_and_advance`: Writes d0 to a0 offset 8, increments the byte at offset 10, and returns from the first sequence caller.
- `advance_multiphase_animation_state`: Checks activity and flag bits, fetches a frame through offset 10, advances a 32-step counter, and enables the next phase when it wraps.
- `finish_direction_table_and_cycle_index`: When bit 7 is set, reads a frame table; on its terminator clears offset 26 and cycles offset 27 through eight entries.
- `store_four_step_frame_and_trigger`: Stores d0 at offset 8, advances offset 10, and calls the following stage when the index becomes 4.
- `spawn_three_related_objects`: Initializes three 30-byte records with shared graphics and coordinates, distinct words, adjusted source coordinates, and toggles byte 15 in a0.
- `restart_frame_table_and_update_coords`: Reads a frame using offset 10, restarts at the first entry on zero, sets offset 29 to 8, clears flag bit 0, and updates coordinates.
- `choose_signed_motion_frame_table`: Selects one of two frame tables from the sign of offset 12, restarts on zero, stores the frame at offset 8, and advances offset 10.
- `decrement_phase_byte`: Subtracts 1 from the byte at a0 offset 26 and returns.
- `store_secondary_frame_and_advance`: Stores d0 at offset 8 and increments offset 10 for the secondary animation entry before returning.
- `store_frame_and_create_projectile`: Stores d0 and advances offset 10; at index 40 it initializes an a1 record from a0 coordinates with specific velocity bytes.
- `frag_move_ext_add_eori_bne_addq_rts`: Short code fragment that copies 120 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then sign-extends d0, then adds d0 to the memory at an offset from a0, then exclusive-ors 1 into the memory at an offset from a0, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then returns.
- `integrate_bouncing_object_motion`: When offset 24 is active, adds signed velocities to coordinates, clamps vertical position at 1200, changes velocity, toggles offset 13, and updates coordinates.
- `toggle_velocity_then_update_coordinates`: Toggles byte 13, increments byte 11 when the result is zero, calls update_object_coordinates, and returns.
- `dispatch_complex_enemy_animation`: Tests several object flags, distance and animation states, fetches table frames, adjusts coordinates and counters, and branches to phase-specific entries.
- `advance_32_tick_attack_phase`: Increments offset 26 modulo 32; when it wraps, sets offset 25 to 255 and clears the frame index at offset 10.
- `read_completion_table_or_disable`: Indexes a table with offset 10 and clears offset 24 when the selected byte is zero.
- `store_attack_frame_and_advance`: Writes d0 at offset 8 and increments offset 10 for either attack animation caller.
- `read_attack_table_and_clear_flags`: Indexes a table using offset 10; on zero it clears offsets 10 and 25, otherwise control continues to the frame writer.
- `store_frame_and_spawn_three_shots`: Stores d0 and advances offset 10; at index 10 it initializes three a1 records with copied coordinates and distinct velocity bytes.
- `start_falling_animation_table`: Sets offset 24 to 3, reads a frame table with offset 10, and on its terminator resets the index and sets offset 11 to 255.
- `store_falling_frame_and_advance`: Stores d0 at offset 8 and increments offset 10 for the falling animation before returning.
- `return_unless_activity_set`: Tests byte 24 at a0 and returns immediately when it is zero; otherwise execution branches to the next entry.
- `read_active_frame_or_disable`: Indexes a frame table by offset 10 and clears offset 24 when the selected byte is zero.
- `store_active_frame_and_advance`: Stores d0 at offset 8 and increments offset 10 for the active-state frame sequence.
- `update_wave_height_and_companion`: Initializes a wave state, derives vertical position from a table and offset 14, advances its index, updates the companion frame, then calls two update entries.
- `test_platform_overlap_and_scroll`: Compares a0 bounds against a2 coordinates, adjusts a2 horizontal position by a global scroll word on overlap, and branches onward.
- `resolve_reverse_platform_overlap`: Tests horizontal overlap, subtracts the scroll word from a2 offset 16, then checks a 38-wide range and sets a global flag.
- `store_frame_advance_and_update_first`: Writes d0 at offset 8, increments offset 10, calls update_object_coordinates, and returns for the first matching animation.
- `decrement_word_timer`: Subtracts 1 from the word at a0 offset 12 and returns.
- `store_frame_advance_and_update_second`: Writes d0 at offset 8, increments offset 10, calls update_object_coordinates, and returns for the second matching animation.
- `move_eight_objects_and_test_collision`: Processes up to eight 30-byte objects, moves each active object left by 4, calls a calculation, tests player overlap, updates animation, and may deactivate it.
- `test_player_box_and_animate_object`: Checks horizontal and vertical overlap against the player, sets a collision flag, cycles offset 8, updates coordinates, and advances to the next 30-byte record.
- `test_flagged_object_player_overlap`: When bit 7 is set and a global byte is clear, compares a narrowed object box with the player, sets a global flag, and updates coordinates.
- `accelerate_object_toward_target_y`: When enabled and below target offset 26, advances counters, raises speed up to 8, and adds that byte to vertical position.
- `copy_target_y_then_continue`: Copies the word at offset 26 to offset 18 and branches into the shared bounds and overlap logic.
- `verify_bounds_and_range_overlap`: Clears offset 9 when globally requested, calls coordinate bounds and range overlap checks, tests vertical spacing, and clears offset 9 on failure.
- `land_object_and_reset_scroll_state`: If the collision flag is clear, aligns a5 vertical position to the object bottom, sets activity values, clears scroll globals, and updates an accumulated delta.
- `handle_coordinate_update`: Checks a global variable and a byte at offset 9 of a0; if certain conditions involving a global variable and a range comparison are met, it updates several fields in the structure in a0 and a5, modifies global variables, and calls another routine.
- `process_range_event`: Calls another routine, checks a global variable and a byte at offset 9 of a0, and if a range comparison succeeds, updates a5, modifies global variables, and stores a signed byte from offset 25 of a0 into a global variable.
- `handle_range_event`: Checks a byte at offset 24 of a structure and a global variable, then calls two different routines.
- `update_offset_by_index`: Increments offset 11 of a structure, then based on its value, either adds the negative of offset 27 to offset 18, or adds a byte from offset 12 to offset 18 and increments offset 12, or clears offset 24.
- `populate_object_list`: If a bit is set in a byte at offset 28 of a structure, it copies a value from a table into offset 8 and increments the index at offset 10.
- `manage_structure_state`: Compares values in a structure against a global variable and a table to set offset 8 and 9, or if offset 9 is non-zero, it uses offset 10 to index a table to update offset 18 and offset 10, or modifies several global variables and offsets 8 and 12.
- `update_entity_state_and_counters`: Checks a byte at offset 9 of a structure to determine a state transition; if conditions involving range checks against global values and structure offsets are met, it updates bytes at offsets 8 and 9 and clears a byte at offset 10 of a second structure.
- `update_complex_state`: Clears bytes at offsets 25 and 26 of a0, modifies bytes at offsets 8 and 25 of a0 and a2 based on bit tests, and if a range comparison succeeds, updates several global variables and offsets in a0 and a5.
- `process_object_state_flags`: Checks bits 0, 1, and 2 of a status byte at offset 38 of a structure in a0 to determine which logic branch to execute.
- `update_status_and_flags`: If a byte at a global address is zero, it subtracts a word at offset 6 of a structure in a0 from a word at offset 18 of a0, stores the result at offset 18 of a structure in a5, sets a byte at offset 9 of a0 to 1, clears two global variables, and if a byte at offset 29 of a0 is negative, sets bit 2 of a byte at offset 26 of a0 before returning.
- `update_structure_field`: Adds a byte from offset 25 of a structure in a0 to offset 18 of the same structure, conditionally increments offset 25, and performs several writes to global variables and a structure in a0.
- `frag_bchg_beq_subq_rts`: Short code fragment that flips bit 0 of the memory at an offset from a0, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a0, then returns.
- `initialize_structure_data`: Calculates a value by subtracting 8 from a word at offset 12 of a structure in a0, stores it at offset 12 of a structure in a1, sets offset 10 of a1 to the value at offset 10 of a0 plus 8, and then performs multiple word and byte writes to various offsets in the structure in a1.
- `clear_structure_fields_2`: Clears offset 18 of a structure in a0, moves a longword from offset 12 of a0 to offset 16 of a0, and sets several byte values at offsets 1d, 19, 18, and 9 of a structure in a0.
- `update_object_loop`: Decrements a byte at offset 14 of a structure in a1, then enters a loop that masks a byte at offset 8 of a structure in a0, increments it, updates coordinates by adding signed bytes from offsets 10 and 11 to offsets 16 and 18 of a0, and calls another routine.
- `update_object_logic`: If a byte at offset 12 of a structure in a1 is at least 20, it sets bit 1 of offset 26 in a0 and enters a loop that updates several fields in a structure in a1 using values from a table.
- `update_object_with_logic`: Enters a loop that sets a byte at offset 24 of a structure in a0 to 11, sets a longword at offset 20 to a constant, updates coordinates by adding signed bytes from offsets 10 and 12 to offsets 16 and 18 of a0, and conditionally increments a byte at offset 12 of a0 after flipping a bit at offset 13 before calling another routine.
- `check_range_bounds`: If a byte at a global address is zero, it checks if a word at offset 16 of a structure in a0 is within a range defined by a word at offset 4 of a structure in a0 and a word at a global address, returning 1 if the condition is met and 0 otherwise.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `check_range_overlap`: Compares a value from a global variable against a range derived from a0 to return 1 if the value falls within the calculated bounds, otherwise it returns 0.
- `verify_coordinate_bounds`: Compares values from a0 and a global variable against a range defined by a5 to return 1 if the conditions are met, otherwise it returns 0.
- `process_bit_manipulation`: Uses a value from offset 14 of a0 and a table at a6 to perform bitwise operations and updates offsets 12, 16, 18, 25, and 26 of a0.
- `update_object_coordinates`: Checks a flag at offset 24 of a structure; if set, it calculates new coordinate values by indexing into a table using a value at offset 8, performs arithmetic with two global variables, and updates offsets 4, 5, 7, 16, and 18 of the structure.
- `subtract_offset_value`: Subtracts a 16-bit word from offset 6 of a0 from the 16-bit word at offset 2 of a0.
- `configure_blt_graphics_parameters`: Validates a structure in a0 and, if valid, calculates Blitter parameters including area dimensions and offsets to update a hardware-related structure and Blitter registers.
- `branch_to_update_routine`: Performs a short branch to another routine.
- `branch_to_update_table_entries`: Performs a short branch to the update_table_entries routine.
- `branch_to_update_structure_entries`: Performs a short branch into another routine.
- `branch_to_update_structure_entries_2`: Branches to another routine that updates a structure pointed to by a5 by writing a pointer, an offset, and two other values at offsets 72, 88, 64, and 48.
- `branch_to_update_structure_entries_3`: Performs a short branch to the middle of another routine.
- `store_structured_pointers_2`: Branches to another routine, otherwise it performs multiple writes of pointers and word values to a structure at a5, including bitwise OR operations on d2 and d3, and clears bit 6 of a byte at offset 24 of a0 before returning.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `jump_to_update_table_entries`: Jump stub: passes control straight on to update_table_entries.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `update_structure_entries_batch`: Performs multiple writes to a structure in a5, setting various 32-bit and 16-bit values at offsets 48, 4c, 50, 54, and 58 using values derived from a1, a2, a3, and d2, before clearing bit 6 of a byte at offset 24 of a0.
- `update_table_entries`: Performs multiple updates to a table at a5 by applying bitwise OR operations to values in d2 and d3 and storing them at offset 64, while also updating various pointer offsets in a5.
- `update_structure_entries`: Repeatedly updates a structure pointed to by a5 by writing a pointer, an offset, and two other values at offsets 72, 88, 64, and 48, using various combinations of arithmetic on a1, a2, a3, and d0.
- `update_structure_entries_complex`: A large routine that performs multiple sequences of updating a structure in a5 by adding offsets to a2 and writing to offsets 40 and 64 using bitwise OR operations on d2 or d3, while also moving registers and updating a1.
- `store_structured_pointers`: Stores several pointers from a1, a3, and a4 into a structure at a5 and performs bitwise OR operations on d2 and d3 to update offset 64.
- `update_structure_entries_with_pointers`: Updates a structure in a5 by writing 32-bit values to offsets 48, 4c, 50, and 54 using a1, a2, and a3, and writing 16-bit values to offset 40 using bitwise OR operations on d2 or d3.
- `update_structure_entries_subset`: Updates a structure in a5 by writing 32-bit values to offsets 48, 4c, 50, and 54 using a1, a2, and a3, and writing a 16-bit value to offset 64 using a bitwise OR operation on d2.
- `update_structure_entries_mixed`: Updates a structure in a5 by writing 32-bit values to offsets 48, 4c, 50, and 54 using a1, a2, and a3, and writing 16-bit values to offset 40 using bitwise OR operations on d2 or d3 with different constants.
- `configure_blitter_parameters_2`: Modifies values in a structure using data from a table, updates several global words, and calls another routine multiple times based on a byte value retrieved from a table.
- `configure_blitter_parameters`: Uses a global byte to index into a table, calculates an offset, and writes several bytes to a hardware-related structure at offset 23c80.
- `update_global_table_offsets`: Swaps two global pointers, checks a global word and a hardware register, then updates a series of 16-bit words at various offsets of a table at a1 using an incremented value.
- `handle_interrupt_request`: Checks bit 5 of the interrupt request register, increments a global word, calls a routine at a pointer, calls another routine with a pointer in a1, and returns from interrupt.
- `update_cia_interrupts`: Sets bit 6 of the CIAA control register, clears a byte at a specific offset from a pointer, and uses a loop to perform bitwise operations on a value before writing it to a global variable and returning via an interrupt return.
- `search_table_for_bounds`: Clears three words in a global variable, searches a table for an entry where a value is within a range defined by a structure in a6, and if found, updates several words and a longword in the global variable before calling another routine.
- `branch_to_next_instruction`: Performs a short relative branch to the instruction immediately following this routine.
- `branch_to_middle_of_routine`: Performs a short branch into the middle of another routine.
- `update_status_bits_via_comparison`: Calculates the difference between a 16-bit value at offset 16 of a structure in a6 and a value at offset 160 of a global variable, then sets bit 1, 2, or 3 of that global variable based on comparisons between the difference, a value in a0, and a value at offset 12 of a table in a0.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `jump_to_update_status_flags`: Jump stub: passes control straight on to update_status_flags.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `set_status_flags`: Compares values from a0 and a6 against ranges derived from global pointers to set specific bits in a global variable at offset 0.
- `update_status_flags`: Compares values from a structure in a6 and a table in a0 against global variables to set bits 1, 2, 4, or 8 of a global variable.
- `check_status_conditions`: Sets bits 2, 4, or 8 of a global variable based on comparisons between values in a6, a0, and global variables, then returns a calculated 16-bit value in d0.
- `frag_bsr_move_cmp_bge_ori_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d3, then copies the memory at an offset from a0 to d2, then compares d3 with d2, then branches if the comparison was greater or equal, then merges 2 into a fixed memory address, then returns.
- `frag_bsr_move_cmp_ble_ori_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d3, then copies the memory at an offset from a0 to d2, then compares d3 with d2, then branches if the comparison was less or equal, then merges 8 into a fixed memory address, then returns.
- `compare_and_modify_data`: Loads two 16-bit values from a structure in a6, performs arithmetic on the second value, and conditionally modifies a global variable based on comparisons with a value in a0.
- `frag_move_addi_sub_bmi_cmp_beq_ori_rts`: Short code fragment that copies the memory at an offset from a6 to d1, then copies a fixed memory address to d3, then adds 16 to d1, then subtracts d3 from d1, then branches if the last result was negative, then compares d3 with the memory at an offset from a0, then branches if the last result was zero, then merges 4 into a fixed memory address, then returns.
- `frag_move_subi_sub_cmpi_bpl_ori_bra`: Short code fragment that copies the memory at an offset from a6 to d1, then copies a fixed memory address to d3, then subtracts 176 from d3, then subtracts d3 from d1, then compares d1 with 64, then branches if the last result was not negative, then merges 1 into a fixed memory address, then jumps to another point in the code.
- `check_threshold_conditions`: Subtracts a value from a structure in a6 from a global variable and checks if the result is negative, then performs a second comparison with a value in a0 to conditionally set a bit in a global variable.
- `evaluate_multiple_bounds_2`: Loads words from a structure in a6 and two global variables, performs arithmetic, and conditionally sets bit 0 of a global variable.
- `evaluate_multiple_bounds`: Performs several comparisons using values from a structure in a6 and a pointer in a0 to conditionally set bits in a global variable.
- `update_status_flags_3`: Sets a value at offset 68 of the custom chip registers to negative one, then performs several conditional checks on a global word and a bitmask to call various routines and update offsets 8, 12, 16, or 18 of a structure in a0.
- `process_structure_list_2`: Compares a 16-bit value from a global variable against another, then enters a loop that updates a pointer in a global variable and calls two different routines with specific parameters based on the pointer's value.
- `decrement_structure_pointers`: Compares a 16-bit value from a global variable against another, then enters a loop that decrements values in two global variables and calls two different routines with specific parameters.
- `perform_blt_transfers_2`: Compares a 16-bit value plus 176 against another, then enters a loop that conditionally updates a pointer in a global variable and calls two different routines to perform memory transfers.
- `process_global_tables`: Compares values from two global variables and branches if they are equal, otherwise it increments a global variable, updates a pointer in a table, and performs several conditional blocks involving calls to other routines and arithmetic on global variables.
- `update_object_attribute_table`: Checks a global byte and, depending on its value, performs a series of multi-word memory writes to a structure pointed to by a6.
- `update_structure_elements`: Calculates a base address using several global pointers and an offset in d0, then enters a loop that performs 12 iterations to write three sets of values to a structure in a5 based on a byte retrieved from a table.
- `update_structure_and_copy`: Performs 15 iterations of writing three sets of values to a structure in a5 using a table-derived offset, then writes a zero to an offset in a5 and performs two additional sets of writes to a structure using values derived from global pointers and d1.
- `update_structure_multiple_times`: Enters a loop that runs 12 times, calculating a table-based offset to write five different sets of values to a structure in a5, then increments a global variable and returns.
- `update_structure_extended_loop`: Enters a loop that runs 15 times, calculating a table-based offset to write four different sets of values to a structure in a5, then increments a global variable and returns.
- `perform_blt_transfers`: Sets up the Amiga Blitter registers via a5, then enters a loop that runs 5 times to perform area transfers between two memory locations derived from a global pointer and a constant offset.
- `perform_blt_transfers_swapped`: Sets up the Amiga Blitter registers via a5, then enters a loop that runs 5 times to perform area transfers where the source and destination addresses are swapped compared to the previous routine.
- `perform_blt_transfers_short`: Sets up the Amiga Blitter registers via a5, then enters a loop that runs 3 times to perform area transfers between a memory location derived from a global pointer and another derived from a constant offset.
- `perform_blt_area_fills`: Configures the Blitter to perform multiple area fills by setting the color mode, mask, and destination parameters, then executes a loop that updates the source and destination pointers for each operation.
- `update_structure_elements_2`: Sets a value at offset 104 of a structure pointed to by a5, then performs two loops of 14 iterations that call another routine to update structure elements using values from global pointers and tables.
- `execute_indirect_jump`: Checks a byte at a global address; if it is non-zero, it calculates a jump target using a value from another global variable and performs an indirect jump.
- `branch_to_next_routine`: Performs a relative branch to another location.
- `update_data_tables`: Copies words from one of two source tables to a destination table and a structure in a1 based on a value in a2, and if certain conditions are met, decrements a global variable and calls another routine.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `toggle_and_swap_data_2`: Copies eight 16-bit words from one structure to another, conditionally toggles a global bit, and calls update_structure_and_copy after performing arithmetic on a global variable.
- `copy_table_with_condition_2`: Checks a value at offset 22 of a global variable to determine a source table, then enters a loop that runs 32 times to copy words from a source table to a destination table and a third location.
- `copy_table_with_condition`: Enters a loop that runs 32 times, copying a word from a source table to a destination table and also to a location pointed to by a3, but only if a specific global variable is non-zero.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 13 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then copies 15 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `update_indexed_table`: Calculates an index based on a global variable, performs multiplication, and copies three 16-bit values from a table into a structure at a specific offset.
- `copy_data_block_2`: Copies eight 16-bit words from a source table into a destination structure at specific offsets.
- `rotate_and_update_buffers`: Increments two counters at specific memory locations and, if they wrap, rotates four 16-bit words within a table and copies them to a destination structure.
- `update_audio_and_table_data`: Updates a sequence of 16-bit values by rotating them through a global buffer, or if a counter reaches its limit, initializes the two audio channels with specific period, length, and volume values and performs a loop of 100 iterations.
- `shift_and_copy_large_block`: Rotates three 16-bit words within a table and, if a global variable is non-zero, copies sixteen 16-bit words from a second table into a destination structure.
- `copy_short_table`: Copies eight 16-bit words from a source table into a destination structure at fixed offsets.
- `toggle_and_swap_data`: Toggles a bit in a global variable and, if the result is zero, swaps three 16-bit words within a table and copies them to a destination structure.
- `process_bcd_and_bitmask`: Calls another routine, performs BCD adjustments on values from two global variables, manipulates a longword using bitwise AND, XOR, LSR, and ASL, and stores the results into a table starting at a specific address before calling another routine.
- `merge_table_entries`: Loops through a source buffer to read pairs of bytes, uses them as offsets into two different tables to fetch bytes, performs a bitwise OR on the results, and stores the result into a structure pointed to by a6 at specific intervals.
- `merge_table_entries_2`: Updates a global variable if it is greater than or equal to another global variable, then performs bitwise operations on it to store two derived 32-bit values into a table at offset 27e84.
- `process_table_and_call`: Checks three global bytes, and if they meet specific conditions, modifies a structure at offset 2616c, updates a table at offset 27e84, and calls another routine.
- `update_pointer_tables`: Reads a value from a global variable to determine an offset, then uses that offset to fetch five bytes from one table and five bytes from another table, scaling the values by powers of two before storing them into a destination table at offset 504 or 517.
- `check_and_call_routines`: Checks two global words and calls two different routines if the words are non-zero.
- `decrement_and_copy_table`: Decrements a global variable and, if it reaches zero, copies 32 words from a source table pointed to by a1 to a destination table at offset 238a6.
- `decrement_global_counter`: Decrements a word in a global variable and, if the result is not zero, branches back to the start of the routine; otherwise, it sets a global word to two and sets d5 to one.
- `process_bitmask_array`: Iterates through a table of 32 words, performing bitwise operations to either subtract a value or mask bits based on a comparison with a value in d5, then increments a global counter and resets it along with two other globals when it reaches 16.
- `update_structure_list`: Loops three times to check a byte at offset 9 of a structure pointed to by a register; if it is zero, it updates several fields in that structure and a global variable, then returns.
- `check_object_status`: Checks if a byte at offset 24 of a structure pointed to by a0 is non-zero and if a byte at offset 9 is non-zero, then checks bit 0 of a byte at offset 28 of the same structure; if bit 0 is set, it calls another routine and returns.
- `update_object_properties`: Decrements a byte at offset 12 of a structure, and if it reaches zero, clears bytes at offset 9 and 18.
- `dispatch_boss_animation_command`: Checks a global bit, decrements a delay, reads a command table by offset 9, resets its index on zero, and jumps through a scaled command table.
- `disable_object_after_counter_limit`: Compares a1 offset 10 with 120; at or above the limit it clears a0 offset 24 and sets a global byte.
- `reset_eight_objects_and_toggle_effect`: Sets frame 3 and vertical word 144, clears offset 24 in eight records, increments a1 offset 10, and conditionally calls an effect entry.
- `select_animation_table_and_tail_branch`: Loads a2 with the local frame table and tail-branches to the common table reader.
- `move_left_with_gravity_and_clamp`: Initializes frame 5 and signed velocity, adds velocity to vertical position, moves left by 4, clamps at 144, and advances offset 9.
- `move_right_with_gravity_and_clamp`: Initializes frame 16 and signed velocity, adds velocity to vertical position, moves right by 4, clamps at 144, and advances offset 9.
- `countdown_then_move_left`: Initializes flag 13, frame 3 and timer 22, decrements the timer, advances offset 9 on expiry, and subtracts 6 from horizontal position.
- `countdown_then_move_right`: Initializes flag 13, frame 3 and timer 22, decrements the timer, advances offset 9 on expiry, and adds 6 to horizontal position.
- `read_table_or_advance_phase`: Reads a2 using offset 10 into d1; on zero it clears offset 10 and increments phase byte 9.
- `store_d1_frame_and_index`: Stores d1 at offset 8, increments d0, writes the new index to offset 10, and returns.
- `build_multisprite_blt_sequence`: Transforms coordinates, selects a 13-byte command record, configures several graphics blocks and repeatedly calls configure_blt_graphics_parameters for optional sprites.
- `copy_memory_block`: Calculates a value based on three consecutive memory locations and, if the result matches a constant, copies 44 words from one memory location to another using a loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_structure_fields`: Clears specific 16-bit words at offsets 8, 28, 56, 84, and 112 within a structure pointed to by a6.
- `check_collision_and_update`: Checks a global byte and performs a series of boundary comparisons using values from a structure in a0 and a table in a1; if the conditions are met, it clears bytes in the structure, increments several global counters, and calls another routine.
- `iterate_object_list`: Loops through a list of structures starting at a global address, calls two routines and another routine if a byte at offset 9 of the current structure is non-zero, and increments the pointer by 30 bytes each iteration.
- `initialize_table_entry`: Searches through a table for an entry where a byte at offset 9 is zero; if found, it initializes several bytes and words at specific offsets within that entry and copies a 32-bit word from a structure in a0 to the entry.
- `update_object_kinematics_2`: Updates an object structure by reading values from a table, calling another routine, and modifying several fields including offsets 8, 10, 12, 13, 14, 16, 18, and 24 based on the results.
- `update_object_kinematics`: Checks if an object's position is within a specific range defined by a table, and if so, resets several bytes in a structure and clears a series of bytes at fixed intervals in a global array.
- `iterate_and_update_entity_state`: Iterates through a list of structures in a table, checking if a specific byte is non-zero and if a coordinate value falls within a defined range.
- `branch_to_intermediate_offset`: Performs a short branch to an instruction located within another routine.
- `branch_to_offset_142a`: Performs a short relative branch to a location within the same segment.
- `update_entity_state_counter_2`: Increments a byte at offset 12 of a structure in a0 and masks it with 3; if the result is 0, it modifies a byte at offset 11 by adding 5 and updates bytes at offsets 8 and 24 with the new value from offset 11 and the constant 3 respectively, then performs a branch.
- `branch_to_offset_147a`: Performs a short branch to a specific instruction offset.
- `branch_to_mid_routine`: Performs a short relative branch into the middle of another routine.
- `increment_state_and_dispatch_subroutine`: Increments a byte at offset 12 of a structure in a0 and masks it with 3; if the result is 0, it updates offset 11 by adding 13, copies the value from offset 11 to offset 8, and sets offset 24 to 3.
- `update_state_byte`: Increments a byte at offset 12 of a structure in a0 and masks it with 3; if the result is 0, it updates offset 11 by adding 13, otherwise it performs further bitwise masking and updates offset 11 before jumping to another location.
- `update_entity_state_counter`: Increments a byte at offset 12 of a structure in a0 and masks it with 3; if the result is 0, it modifies a byte at offset 11 by adding 5, copies that value to offset 8, and writes 3 to offset 24.
- `increment_and_update_state_structure`: Increments a byte at offset 12 of a structure in a0 and masks it with 3; if the result is 0, it updates offset 11 by adding 13, copies the new value from offset 11 to offset 8, and sets a byte at offset 24 to 3.
- `update_global_counters`: If a byte in a global variable is non-negative, it calls another routine, then checks bit 4 of another global variable; if that bit is set, it clears a global word, sets two other global words, and performs several stores and a final word move before returning.
- `frag_lea_movea_adda_moveq_bsr_move_dbra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a1, then adds 2527 to a1, then loads 12 into d0, then calls another routine, then copies 100 to d0, then copies 32000 to d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `apply_four_entry_mask_table`: Loads a fixed table into a0, derives a1 from a base plus 2532, sets d0 to 3, and calls apply_bitmask_to_table.
- `apply_bitmask_to_table`: Uses a byte from a table to perform bitwise AND and OR operations on various offsets of a structure in a1, repeating this process through nested loops.
- `execute_jump_table_3`: Calculates a jump target by subtracting 1 from a word at a global address, multiplying the result by 4, and performs an indirect jump to that location.
- `branch_to_offset_1866`: Performs a short branch to a location within another routine.
- `process_pointer_tables`: Loads a pointer from a global variable into a1 and performs twenty-two calls to another routine, passing various addresses in a0 and counts in d0.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `update_multiple_pointer_tables_2`: Performs a branch to another routine and then calls another routine multiple times with varying addresses in a0 and counts in d0 to update several pointer tables.
- `update_pointer_tables_2`: Loads a pointer from a global variable into a1 and performs several calls to another routine, passing various addresses in a0 and counts in d0.
- `update_multiple_pointer_tables`: Calls update_pointer_table_2 multiple times with different addresses in a0 and different counts in d0.
- `update_pointer_tables_subset`: Calls update_pointer_table_2 seventeen times using a specific set of addresses in a0 and counts in d0.
- `update_pointer_tables_alternate`: Calls update_pointer_table_2 seventeen times using a different set of addresses in a0 and counts in d0.
- `update_pointer_tables_short`: Calls update_pointer_table_2 nine times with various addresses in a0 and counts in d0.
- `update_pointer_tables_extended`: Calls update_pointer_table_2 thirteen times with various addresses in a0 and counts in d0.
- `update_pointer_table_2`: Calculates a difference between a value from a table and a value from a pointer in a0, adds this difference to the value at the pointer in a0, and repeats this in a loop for the count in d0.
- `search_dispatch_table_and_reset_memory`: Searches a table for a matching entry based on range checks, then either executes an indirect jump to a function from a jump table and clears a block of memory, or performs a large memory clear and copies a block of data from one location to another before returning.
- `clear_memory_and_dispatch_jump_table`: Clears a block of memory starting at a specific address up to a second address using a loop, then performs an indirect jump to a location determined by a value loaded from a global variable.
- `branch_to_offset_4`: Performs a short branch to another location.
- `reset_level_object_flags`: Sets and clears activity fields across many fixed object records, applies selected flag bits, invokes one initializer, and conditionally clears two global state values.
- `initialize_global_tables`: Sets a large number of global 16-bit and 32-bit values to specific constants, calls another routine, and then sets more global values.
- `initialize_memory_blocks`: Sets various memory locations to either 255 or 0, sets specific bits in some locations, and calls a routine at address 3192a.
- `initialize_memory_blocks_alternate`: Sets various memory locations to either 255 or 0, sets specific bits in some locations, and calls a routine at address 3192a using a different sequence of addresses.
- `initialize_data_structures_2`: Sets multiple 16-bit values in various memory locations by storing 255 at offset 28 and 0 at offset 24, sets bits 5 and 6 of a byte at offset 25 of two different structures, calls another routine, and stores 255 at offset 28 and 0 at offset 15 of several other structures before returning.
- `reset_memory_tables`: Sets 16-bit values to 255 at offset 28 and 0 at offset 24 for eight different memory locations before returning.
- `initialize_system_parameters`: Sets specific bytes and words at various global addresses, populates several structures with constant values and longwords, and calls a routine via a pointer before branching to another routine.
- `initialize_game_data_structures`: Populates a series of global variables with constant values and configuration parameters, then executes a loop that copies data from a source table into a destination structure using a series of offsets and increments.
- `initialize_structure_and_copy_data`: Writes several values to a structure at offset 30 of a0, calls two subroutines, and then enters a loop that copies data from a table in a1 to a destination at offset 23d98 using a counter in d0.
- `initialize_object_attribute_tables_2`: Populates several data structures with constant values and pointers, then uses nested loops to fill a table with repeated attribute data.
- `initialize_attribute_tables`: Performs a division, populates register d2 with a series of bitwise OR operations, and then writes various constant values to several global variables and memory locations via pointers.
- `initialize_object_attribute_tables`: Populates a series of data structures with constant values using nested loops, then copies a sequence of data from a source table into a destination table using a loop.
- `initialize_game_data_2`: Performs a long sequence of bitwise OR operations on d2 with various constants, sets a byte at offset 8 of a structure in a0, and if a global byte is zero, initializes several global words and longwords before entering a loop that copies data from a source structure in a1 to a destination structure in a0.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_joystick_input`: Checks the status of a hardware bit, modifies a byte in a table based on joystick and button input, and updates a global variable.

### Toki.adf:blocks 22-133 (bytes 11264-68608)#unpacked (raw code file, load address unknown)

- `initialize_graphics_and_process_tables`: Configures custom hardware registers, clears a memory range via a loop, and initializes several global variables and structures.
- `initialize_data_block`: Writes a sequence of 16-bit and 8-bit constants to a specific memory range.
- `initialize_blitter_and_counters`: Loads two addresses into a1, calls another routine twice, then enters a loop that runs 15 times to call another routine if the value at a specific hardware register offset is not 60.
- `setup_blitter_transfer`: Configures blitter registers and calls another routine in a loop to perform multiple area fills or transfers.
- `update_coordinate_table`: Calculates and stores a series of 16-bit values into a table by performing arithmetic on a value in d0 and a constant.
- `copy_words_to_global_buffer`: Copies seven 16-bit words from a structure pointed to by a0 to a global buffer pointed to by a1, then returns.
- `execute_blitter_loop`: Calculates blitter parameters including source, destination, and size based on a table, then executes a loop of blitter transfers.
- `merge_memory_tables`: Performs a bitwise OR operation on four different words from a source table and stores the result in a destination table in a loop.
- `dispatch_blitter_tasks`: Calculates blitter parameters and source/destination addresses based on a structure in a0, then executes a loop of blitter transfers and updates the structure in a0.
- `setup_blitter_loop`: Configures several blitter registers via a pointer to a hardware base address, then enters a loop that calls another routine five times.
- `render_blitter_structure_elements`: Calculates dimensions and coordinates for a blitter operation based on values in a structure, then calls another routine in a loop to perform multiple blitter transfers.
- `wait_for_vblank`: Loops until the value at the VHPOSR register is 60, then branches to another location.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `set_global_counters`: Clears a 16-bit global variable, sets another 16-bit global variable to 255, and calls another routine.
- `reset_and_check_counters`: Clears a 16-bit global variable, sets another 16-bit global variable to 255, and calls check_global_counters.
- `check_global_counters`: Checks two 16-bit global variables and calls another routine if either is zero, otherwise it returns.
- `copy_word_table`: Decrements a 16-bit global variable and, if it reaches zero, copies 32 words from a source table pointed to by a global variable to a destination table at a fixed address, then calls another routine.
- `decrement_global_counter_2`: Decrements a 16-bit global variable at offset 7259c; if the result is not zero, it branches to another location, otherwise it sets the global variable to 1 and sets d5 to 1.
- `process_bitmask_table_2`: Iterates through a table of words using nested loops to perform conditional bitwise masking or subtraction, then increments a global variable and potentially resets it and two other global variables if it reaches ten.
- `write_dma_control`: Writes the value 271 to the DMA control register and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 29 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies 1 to a fixed memory address, then returns.
