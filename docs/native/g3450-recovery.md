# Game 3450 (DragonTiles v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03450). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (704766 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 108 of 108 named (0 author symbols), 108 of 108 described (47 by rule, 55 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 774 of 774 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2556 of 2557 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 278521 |
| code | 10668 |
| data | 415502 |
| padding | 75 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| DragonTiles | 4 | 2401 | 70 |
| game.slave | 1 | 99 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 56 | 30 |

## Cases handled

- DragonTiles_v1.0/DragonTiles_v1.0.hdf: hard-disk image (AmigaDOS OFS, 768 blocks): its filesystem parses and all 9 files in it are byte-identical to the extracted tree DragonTiles_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### DragonTiles

- `check_startup_message`: Initializes a global variable to zero, retrieves the current task pointer, and checks if the task has a CLI. If not, it waits for and gets a message from the task's port, then calls another routine before optionally replying to the received message.
- `wait_for_fire_button`: Waits for the fire button to be pressed and released, then checks a global variable and clears it before returning.
- `process_input_loop`: Reads joystick/mouse fire button status from CIAA_PRA in a loop until the button is pressed, then calls wait_for_input and processes coordinates.
- `setup_blitter_parameters_2`: Configures blitter parameters by setting up multiple hardware registers with specific values, then calls another routine to process these settings for graphics operations.
- `wait_for_input`: Waits for a specific hardware input bit to clear, then waits for it to set, performs a delay loop, and checks two global variables before returning.
- `process_coordinates`: Processes coordinate values by dividing them with specific constants, performs arithmetic operations, and stores the result in global variables.
- `setup_and_process_data`: Sets up loop counters and calls multiple routines to process data, performs iterative operations with incrementing values, and returns after completing all iterations.
- `process_tile_data`: Processes tile data by loading bytes from a buffer, performing bit shifts and calculations, and configuring blitter parameters for each tile in a grid layout.
- `unpack_nibbles`: Extracts high and low nibbles from a sequence of bytes and stores them as separate bytes in another location.
- `initialize_game_state`: Initializes multiple global variables with specific values, sets up blitter parameters, and configures coordinate data for rendering.
- `configure_blitter_loop`: Sets up blitter parameters in a loop, processes data from a buffer by shifting bits and storing values, then calls another routine to execute the blitter configuration.
- `initialize_video_system`: Initializes video registers by writing specific values to multiple hardware registers.
- `read_joystick_input`: Checks joystick button states and updates a global variable with a value based on the input state, then waits for specific button conditions to be met.
- `read_mouse_input`: Checks mouse button states and updates a global variable with a value based on the input state, then waits for specific button conditions to be met.
- `initialize_data_blocks`: Clears several memory locations to zero, copies data from one area to another, and sets specific values in multiple memory locations.
- `configure_video_registers`: Writes various values to video-related registers and performs a delay loop before writing additional values to different registers.
- `clear_structure_data`: Clears multiple memory locations in a structure and resets a flag when a condition is met, then increments a counter in the structure.
- `update_tile_coordinates`: Updates tile position coordinates in global variables based on comparison results from input values, and performs conditional blitter configuration setup.
- `setup_sprite_data`: Calls a polling routine, then sets up sprite-related parameters in a structure with specific values for multiple fields.
- `setup_sprite_data_v2`: Calls a polling routine, then sets up sprite-related parameters in a structure with specific values for multiple fields, using different values than the previous routine.
- `copy_game_data`: Copies game data from multiple source locations to a destination buffer and clears the original source locations.
- `calculate_coordinates`: Calculates coordinate values based on input parameters and performs boundary checks before storing results.
- `calculate_byte_offset`: Performs arithmetic operations on input values to calculate an address offset and returns the byte value at that location.
- `clear_byte_at_offset`: Calculates an address based on input parameters and clears the byte at that location to zero.
- `calculate_and_store_byte`: Calculates an address using three input parameters and stores a byte value at that calculated address.
- `initialize_game_tables`: Clears multiple global memory regions and populates data from a lookup table, then performs iterative updates on game state variables based on comparisons with stored values.
- `update_random_table`: Updates a random table entry and stores computed values to multiple memory locations.
- `setup_blitter_config`: Initializes blitter configuration parameters with specific values for hardware registers.
- `configure_blitter_operations`: Sets up multiple blitter operations by configuring register values and calling the blitter setup routine.
- `clear_and_update_counters`: Clears and updates multiple counters in a nested loop structure, writing zero to specific global variables before incrementing them.
- `set_tile_flag`: Reads coordinate values from global variables, performs boundary checks on the coordinates, and writes the value 1 to a memory location when conditions are met.
- `initialize_blitter_parameters`: Calculates and sets up blitter parameters based on input coordinates and performs conditional configuration.
- `frag_movem_movea_move_bsr_tst_bne_jsr_r`: Short code fragment that saves registers on the stack, then copies an address to a6, then copies 16 to the memory at an offset from a6, then copies 0 to a fixed memory address, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `process_input_buffer`: Copies bytes from an input buffer to a global variable while decrementing a counter, and continues until the counter reaches zero or a specific condition is met.
- `process_input_and_render`: Processes input data, configures rendering parameters, and updates game state based on input conditions.
- `frag_movem_moveq_mulu_add_move_rts`: Short code fragment that saves registers on the stack, then loads 14 into d2, then multiplies d2 by d1 (unsigned), then adds d0 to d2, then loads 0 into d0, then copies an indexed entry from a0 to d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_mulu_add_move_rts_2`: Short code fragment that saves registers on the stack, then loads 14 into d3, then multiplies d3 by d1 (unsigned), then adds d0 to d3, then copies d2 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at an offset from a6 with 241, then branches if the last result was not zero, then returns.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 14 of the memory at an offset from a6 (2 times in a row), then branches if the last result was not zero, then copies a0 to the memory at an offset from a6, then copies 256 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6 (2 times in a row), then copies 41000 to the memory at an offset from a6, then returns.
- `update_random_data`: Reads hardware timer values from CIA and custom registers, performs bitwise operations on them, and stores the results in two memory locations repeatedly.
- `generate_pseudo_random`: Shifts bits through multiple memory locations using logical and arithmetic operations, then multiplies the result by a constant and scales it to a byte value.
- `frag_movem_lea_divu_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then divides d1 by 100 (unsigned), then calls another routine, then divides d1 by 10 (unsigned), then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_addi_move_clr_swap_rts`: Short code fragment that adds 48 to d1, then copies d1 to the memory at a0 (advancing a0), then clears d1, then swaps the halves of d1, then returns.
- `check_coordinate_range`: Compares two coordinate values against boundary limits and returns a boolean result indicating whether both coordinates fall within the specified range.
- `adjust_mouse_coordinates`: Reads mouse movement data from a hardware register, calculates differences between current and previous coordinates, clamps the adjusted values within specific ranges, and updates global variables with the new coordinates.
- `setup_blitter_parameters`: Calculates memory addresses for blitter operations, sets up various hardware registers with specific values, and configures blitter parameters in a loop.
- `wait_while_flag_bit_set`: Polls a byte in a structure until bit 6 is clear, then returns.
- `compute_shifted_values`: Shifts and rotates register values through multiple operations, combines results into byte values, and returns the final computed value.
- `frag_movem_lea_adda_moveq_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then adds 95000 to a1, then loads the address of a fixed memory address into a0, then loads 31 into d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_addq_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0, then adds 4 to a0, then loops back while counting down d0, then returns.
- `initialize_graphics_data`: Writes predefined constant values to various memory locations, performs swap operations on data, and sets up graphics-related parameters.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_move_rts`: Short code fragment that copies an address to a6, then copies 49168 to the memory at an offset from a6, then copies a0 to a fixed memory address, then returns.
- `wait_for_input_release`: Waits for a specific hardware bit to clear, then waits for it to set, reads input values, and performs a delay loop before returning.
- `setup_system_libraries`: Opens system libraries, reads data from library structures, configures interrupt and DMA registers, and stores various hardware register values.
- `restore_system_state`: Restores saved system register values, updates coprocessor addresses, configures interrupt and DMA settings, and releases system permits.
- `initialize_game_data`: Initializes game data structures by copying a buffer pointer to a global variable, then processes a sequence of bytes from that buffer to build a lookup table and set up hardware registers.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `update_audio_registers`: Updates audio period registers based on command data and global state, with conditional logic affecting different audio channels.
- `update_sprite_data_2`: Loads sprite configuration data from a lookup table based on indexed values, updates position and status fields, and configures DMA settings accordingly.
- `process_movement_command`: Reads a command byte from a structure, masks it to extract a lower nibble, and branches to different handling routines based on the value.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `update_movement_data`: Reads a command byte from a structure, masks it to extract a lower nibble, and branches to different handling routines based on the value.
- `adjust_movement_speed`: Checks if a movement value is zero and returns early if so.
- `calculate_and_store_offset`: Calculates an offset based on input parameters, performs bit manipulation operations, and stores the final calculated value in a global structure.
- `process_instruction`: Reads a byte from a structure, extracts its lower nibble, and uses it as an index to dispatch to different handling routines based on the value.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.

### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_system`: Sets up system memory pointers, initializes stack and user stack pointers, performs several library calls with specific parameters, and handles conditional jumps based on comparison results with predefined constants.
- `frag_move_tst_rte`: Short code fragment that copies 32 to a fixed memory address, then tests a fixed memory address, then returns from the exception.
- `handle_interrupts`: Checks interrupt status registers and handles specific conditions based on comparison results with global variables.
- `wait_vsync_cycle`: Waits for vertical blanking by polling the VHPOSR register until it changes twice, then returns a bitwise operation result on data from memory offset 3072.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `empty_routine`: the routine performs no observable work and ends without modifying registers or memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code (2 times in a row).
