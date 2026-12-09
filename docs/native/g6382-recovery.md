# Game 6382 (Persian Gulf Inferno, The (1989)(Innerprise)(NTSC)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06382). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 33 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 2 of 2 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 405 of 405 named (0 author symbols), 405 of 405 described (211 by rule, 148 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 37 of 37 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4275 of 4275 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 670524 |
| code | 21042 |
| data | 93759 |
| padding | 8275 |
| unused | 107520 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Persian Gulf Inferno, The (1989)(Innerprise)(NTSC).adf:NS | 2 | 4265 | 404 |
| Persian Gulf Inferno, The (1989)(Innerprise)(NTSC).adf:bootblock | 1 | 10 | 1 |

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Persian Gulf Inferno, The (1989)(Innerprise)(NTSC).adf:NS

- `setup_dma_and_loop`: Configures DMA channels by writing a specific value to a hardware register, performs conditional execution based on a global variable's value, and includes timing loops that decrement a counter before calling other routines.
- `process_data_blocks_3`: Processes data blocks by toggling flags, copying memory data, updating structures, and managing a loop of conditional operations with bit manipulation.
- `clear_and_initialize_data_2`: Clears several word variables, copies data between memory locations, and calls other routines to process initialized data blocks.
- `initialize_memory_blocks`: Calculates a memory block count using table values, then clears that many longwords starting from a fixed address using a loop.
- `clear_and_initialize_data`: Clears memory regions and initializes various data structures with specific values, including clearing arrays of long words and setting up multiple memory locations with predefined constants.
- `initialize_rendering`: Writes fixed values to global variables, copies data from a table address, adds a constant to the copied value, and calls a rendering routine twice with different parameter combinations.
- `update_flag_bits`: Scans through a memory region until finding a byte with value 255, then sets bit 1 of each byte it encounters during the scan.
- `frag_lea_cmpi_beq_bclr_adda_bra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then compares the memory at a0 with 65535, then branches if the last result was zero, then clears bit 5 of the memory at an offset from a0, then adds 12 to a0, then jumps to another point in the code, then returns.
- `frag_tst_bne_jsr_lea_adda_btst_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a5, then adds a fixed memory address to a5, then tests bit 1 of the memory at a5, then branches if the last result was not zero, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 2 of the memory at a5, then branches if the last result was not zero, then tests bit 3 of the memory at a5, then branches if the last result was not zero, then tests bit 4 of the memory at a5, then branches if the last result was not zero, then tests bit 5 of the memory at a5, then branches if the last result was not zero, then returns.
- `update_render_parameters`: Updates rendering parameters for a graphical element by clearing a bit in a global variable, storing a pointer to a structure, and writing specific word values to memory locations.
- `update_render_parameters_2`: Updates rendering parameters for a graphical element by clearing a bit in a global variable, storing a pointer to a structure, and writing specific word values to memory locations with different parameter sets.
- `update_render_parameters_3`: Updates rendering parameters for a graphical element by clearing a bit in a global variable, storing a pointer to a structure, and writing specific word values to memory locations with varying parameter sets.
- `update_render_parameters_4`: Updates rendering parameters for a graphical element by clearing a bit in a global variable, storing a pointer to a structure, and writing specific word values to memory locations with extensive parameter sets.
- `frag_movea_tst_beq_subi_bra`: Short code fragment that copies a fixed memory address to a4, then tests the memory at a4, then branches if the last result was zero, then subtracts 1 from the memory at a4, then jumps to another point in the code.
- `decrement_and_update`: Decrements a counter in a global variable and advances a pointer by two bytes when certain conditions are met, otherwise it returns immediately.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_lea_btst_beq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then tests bit 1 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_jsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_jsr_rts_3`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 1 of a fixed memory address, then branches if the last result was zero, then tests bit 1 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_ror_btst_beq_bra`: Short code fragment that copies a fixed memory address to d0, then rotates d0 right by 1, then copies d0 to a fixed memory address, then tests bit 0 of d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_jsr_rts_4`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_jsr_rts_5`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_move_bra`: Short code fragment that copies 6 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 6 to d1, then jumps to another point in the code.
- `frag_tst_beq_subi_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 6 from a fixed memory address, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 12 to a fixed memory address, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_tst_beq_subi_move_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 6 from a fixed memory address, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 12 to a fixed memory address, then copies a fixed memory address to d1, then jumps to another point in the code.
- `set_position_parameters`: Calculates and stores multiple position-related values in two memory structures based on global table values and input parameters.
- `set_alternate_position_parameters`: Calculates and stores multiple position-related values in two memory structures based on global table values, input parameters, and a constant increment.
- `decrement_and_advance`: Decrements a word-sized counter in a register and advances multiple memory pointers, with conditional exits based on the counter's value.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `update_structure_with_data`: Toggles a bit in a global variable, then copies data from a fixed address to two memory structures based on the bit's state.
- `toggle_and_copy_data`: Toggles a bit in a global variable and copies twenty bytes from a table to two memory structures based on the bit's state.
- `copy_and_update_structure_data`: Calls an external routine to get a data pointer, then copies 16 bytes of data from that pointer to two memory structures and sets a flag value.
- `copy_and_update_structure_data_2`: Calls an external routine to get a data pointer, then copies 16 bytes of data from that pointer to two memory structures and sets a flag value.
- `frag_movea_cmpi_beq_addi_tst_adda_rts`: Short code fragment that copies a fixed memory address to a1, then compares the memory at a1 with 255, then branches if the last result was zero, then adds 1 to a fixed memory address, then tests the memory at a1, then branches if the last result was zero, then compares the memory at a1 with 1, then branches if the last result was zero, then adds 48 to a0, then returns.
- `tiny_adda_rts`: Small routine of 2 instructions that adds 24 to a0, then returns.
- `frag_move_bra_5`: Short code fragment that copies 2980 to a fixed memory address, then jumps to another point in the code.
- `process_audio_loop`: Implements a loop that decrements a counter and processes audio data entries until the counter reaches zero.
- `compare_and_update_conditions`: Compares word values from multiple memory locations, sets a flag if conditions are met, performs subtraction operations, and branches based on comparison results to update state variables.
- `update_timer_and_flag`: Updates a timer value in a global variable and sets a flag if the timer exceeds a threshold, then performs another comparison and conditional flag setting based on a value from a0.
- `frag_movea_move_clr_cmp_bne_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then copies 2 to the memory at an offset from a1 (2 times in a row), then clears the memory at an offset from a6, then copies a fixed memory address to d2, then compares d2 with a6, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_movea_bset_rts`: Short code fragment that copies 20164 to the memory at an offset from a0, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then sets bit 0 of a fixed memory address, then returns.
- `frag_move_movea_bset_rts_2`: Short code fragment that copies 20164 to the memory at an offset from a0, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then sets bit 0 of a fixed memory address, then returns.
- `process_data_with_counter`: Initializes a counter, processes data in a loop while decrementing the counter, and advances memory pointers with conditional branches based on test results.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_moveq_move_lsl_lea_adda_movea_jmp`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then adds d0 to a0, then copies the memory at a0 to a1, then jumps to the address in a1.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `process_command_sequence`: Reads commands from a sequence and updates values at specific offsets in a structure based on multipliers from global data, then continues processing the next command.
- `update_coordinates`: Reads bytes from a memory buffer, performs arithmetic operations using global variables, and stores results at specific offsets in a data structure.
- `update_position_data`: Reads bytes from a data stream and updates position values in a structure based on multipliers from global variables, then continues processing the stream.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_moveq_move_mulu_add_bra`: Short code fragment that clears d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies a fixed memory address to d1, then copies the memory at a5 (advancing a5) to d0, then multiplies d1 by d2 (unsigned), then adds d1 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_moveq_move_addi_mulu_add_bra`: Short code fragment that clears d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies a fixed memory address to d1, then copies the memory at a5 (advancing a5) to d0, then adds 116 to d0, then multiplies d1 by d2 (unsigned), then adds d1 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_moveq_move_addi_mulu_add_bra_2`: Short code fragment that clears d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies a fixed memory address to d1, then copies the memory at a5 (advancing a5) to d0, then adds 254 to d0, then multiplies d1 by d2 (unsigned), then adds d1 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_moveq_move_addi_mulu_add_bra_3`: Short code fragment that clears d0, then loads 0 into d1, then copies a fixed memory address to d2, then copies a fixed memory address to d1, then copies the memory at a5 (advancing a5) to d0, then adds 394 to d0, then multiplies d1 by d2 (unsigned), then adds d1 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_move_addi_bra`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 622 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `update_position`: Reads a byte from a pointer, uses it as an index to calculate a position value, and stores the result at an offset in another pointer.
- `update_position_2`: Reads a byte from a memory location, processes it with multiplication and addition operations, and stores the result at a specific offset in another memory area.
- `update_position_3`: Reads a byte from a memory location, adjusts it with a constant, multiplies it with a global value, adds another global value, and stores the result at an offset in a structure pointed to by a4.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_move_addi_bra_2`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 394 to d0, then copies d0 to the memory at an offset from a4, then clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 394 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_move_addi_bra_3`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 116 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_move_addi_bra_4`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 394 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_move_addi_bra_5`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 254 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_move_addi_bra_6`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then adds 394 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_clr_move_bra`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then copies d0 to a fixed memory address, then copies the memory at a5 (advancing a5) to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_jsr_addi_bra`: Short code fragment that calls another routine, then adds 1 to the memory at a4, then adds 1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_jsr_subi_bra`: Short code fragment that calls another routine, then subtracts 1 from the memory at a4, then subtracts 1 from the memory at an offset from a4, then jumps to another point in the code.
- `frag_jsr_subi_bra_2`: Short code fragment that calls another routine, then subtracts 1 from the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_jsr_addi_bra_2`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_lsl_beq_subi_rts`: Short code fragment that shifts  left by the memory at an offset from a6, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a6, then returns.
- `frag_bset_subi_jsr_suba_move_rts`: Short code fragment that sets bit 0 of the memory at an offset from a6, then subtracts 1 from the memory at an offset from a6, then calls another routine, then subtracts 60 from a0, then copies the memory at a0 to the memory at an offset from a6, then copies the memory at an offset from a0 to the memory at an offset from a6 (2 times in a row), then returns.
- `frag_lsr_beq_addi_rts`: Short code fragment that shifts  right by the memory at an offset from a6, then branches if the last result was zero, then adds 1 to the memory at a6, then returns.
- `set_flag_and_copy_data`: Sets a specific bit in memory, increments a counter, copies data from memory locations to a structure with offset calculations, and calls another routine.
- `frag_lsr_beq_addi_rts_2`: Short code fragment that shifts  right by the memory at an offset from a6, then branches if the last result was zero, then adds 1 to the memory at an offset from a6, then returns.
- `frag_bset_addi_jsr_adda_move_rts`: Short code fragment that sets bit 15 of the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then calls another routine, then adds 60 to a0, then copies the memory at a0 to the memory at an offset from a6, then copies the memory at an offset from a0 to the memory at an offset from a6 (2 times in a row), then returns.
- `frag_lsl_beq_subi_rts_2`: Short code fragment that shifts  left by the memory at an offset from a6, then branches if the last result was zero, then subtracts 1 from the memory at a6, then returns.
- `set_flag_and_copy_data_2`: Sets a specific bit in memory, decrements a counter, copies data from memory locations to a structure with offset calculations, and calls another routine.
- `calculate_offset`: Combines two 8-bit values into a 32-bit offset by multiplying the second value by 60, adding the first value, and using the result to index into a table at a fixed address.
- `update_position_data_2`: Reads byte values from a data stream and updates position coordinates in a structure based on those values and multipliers, then advances the data pointer and continues processing.
- `update_position_4`: Reads bytes from a data stream and updates position values in a structure based on calculated offsets, then advances the data pointer and continues processing.
- `load_position_data`: Reads byte values from a data stream and stores them into global variables, updating pointers and handling different data types based on the first byte read.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address (4 times in a row), then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 65536 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_clr_bra_2`: Short code fragment that copies an address to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_clr_bra_3`: Short code fragment that copies 65535 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_clr_bra_4`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `frag_moveq_move_lea_lsl_adda_movea_bra`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then loads the address of a fixed memory address into a0, then shifts d0 left by 2, then adds d0 to a0, then copies the memory at a0 to a5, then jumps to another point in the code.
- `frag_moveq_move_lea_lsl_adda_movea_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then copies a5 to a fixed memory address, then loads the address of a fixed memory address into a0, then shifts d0 left by 2, then adds d0 to a0, then copies the memory at a0 to a5, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code.
- `frag_cmpi_beq_tst_subq_adda_bra`: Short code fragment that compares a fixed memory address with 255, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then adds 1 to a5, then jumps to another point in the code.
- `frag_move_subq_bra`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then copies d0 to a fixed memory address, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_adda_move_bra`: Short code fragment that adds 2 to a5, then copies 255 to a fixed memory address, then jumps to another point in the code.
- `frag_jsr_move_bclr_bra`: Short code fragment that calls another routine, then copies the memory at a0 to the memory at an offset from a6, then copies the memory at an offset from a0 to the memory at an offset from a6 (4 times in a row), then clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_jsr_move_bset_bra`: Short code fragment that calls another routine, then copies the memory at a0 to the memory at an offset from a6, then copies the memory at an offset from a0 to the memory at an offset from a6 (4 times in a row), then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `update_entity_status`: Updates entity status flags and memory locations based on conditional checks and bit operations, then branches to different code paths depending on a value read from a table.
- `frag_clr_adda_bra`: Short code fragment that clears a fixed memory address, then adds 10 to a0, then jumps to another point in the code.
- `decrement_timer`: Decrements a timer value stored at a calculated memory location and sets a bit in another memory location, then loads data from a table and performs arithmetic operations before branching to another routine.
- `frag_move_cmpi_bcs_bset_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 11, then branches if the carry flag is set, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `update_entity_position_2`: Reads byte values from a data structure and performs arithmetic operations on them, storing results into another data structure based on a control byte value.
- `initialize_object`: Reads configuration data from a table using a byte index, updates object coordinates based on calculated values, and advances the data pointer accordingly.
- `frag_adda_bra`: Short code fragment that adds 2 to a0, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_cmpi_beq_bra`: Short code fragment that compares a fixed memory address with 80, then branches if the last result was zero, then compares a fixed memory address with 81, then branches if the last result was zero, then compares a fixed memory address with 82, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 3840 to the memory at an offset from a0, then copies 4095 to the memory at an offset from a0 (2 times in a row), then copies 0 to a fixed memory address, then loads the address of a fixed memory address into a5, then returns.
- `frag_btst_beq_lea_move_rts`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies 3840 to the memory at an offset from a0, then copies 4095 to the memory at an offset from a0 (2 times in a row), then copies 1 to a fixed memory address, then loads the address of a fixed memory address into a5, then returns.
- `frag_btst_beq_lea_move_rts_2`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies 3840 to the memory at an offset from a0, then copies 4095 to the memory at an offset from a0 (2 times in a row), then copies 2 to a fixed memory address, then loads the address of a fixed memory address into a5, then returns.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `initialize_entity`: Initializes entity data by clearing a global variable, setting a bit in another global variable, storing a pointer value, decrementing a timer, and advancing a data pointer.
- `frag_clr_adda_bra_2`: Short code fragment that clears a fixed memory address, then adds 10 to a0, then jumps to another point in the code.
- `decrement_timer_2`: Decrements a timer value stored at a calculated memory location and sets a bit in another memory location, then loads data from a table and performs arithmetic operations before branching to another routine.
- `frag_bclr_bra`: Short code fragment that clears bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_move_cmpi_bcs_bset_bra_2`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 11, then branches if the carry flag is set, then sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `check_entity_conditions`: Tests conditions based on entity data and updates state flags, branching to different handlers based on a lookup table index.
- `update_position_5`: Reads byte values from a structure and updates position coordinates based on conditional checks, then advances a pointer through a table.
- `frag_adda_bra_2`: Short code fragment that adds 2 to a0, then jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_cmpi_beq_bra_2`: Short code fragment that compares a fixed memory address with 80, then branches if the last result was zero, then compares a fixed memory address with 81, then branches if the last result was zero, then compares a fixed memory address with 82, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 3840 to the memory at an offset from a0, then copies 4095 to the memory at an offset from a0 (2 times in a row), then copies 0 to a fixed memory address, then loads the address of a fixed memory address into a5, then returns.
- `check_flag_and_init`: Tests a specific bit in a global variable and branches to an offset if the bit is clear, otherwise it proceeds to initialize entity data by setting values in a structure and updating a global variable.
- `check_flag_and_setup`: Tests another specific bit in a global variable and branches to an offset if the bit is clear, otherwise it configures entity parameters in a structure and updates a global variable with a different value.
- `frag_jsr_btst_bne_move_cmpi_beq_bclr_rt`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then compares d0 with 41, then branches if the last result was zero, then compares d0 with 42, then branches if the last result was zero, then clears bit 0 of a fixed memory address, then returns.
- `frag_move_cmpi_bcs_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 3, then branches if the carry flag is set, then compares d0 with 6, then branches if the carry flag is set, then compares d0 with 9, then branches if the carry flag is set, then returns.
- `frag_btst_bne_bset_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then sets bit 0 of a fixed memory address, then returns.
- `frag_btst_bne_bset_rts_2`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was not zero, then sets bit 0 of a fixed memory address, then returns.
- `frag_btst_bne_bset_rts_3`: Short code fragment that tests bit 2 of a fixed memory address, then branches if the last result was not zero, then sets bit 0 of a fixed memory address, then returns.
- `check_and_set_flag`: Tests bits 0 and 1 of a global variable, sets bit 0 if both are clear, then loads addresses from two fixed locations into a1 and a2, copies word values from a6 to the structures at a1 and a2, adjusts the copied values by subtracting 8 and 22 respectively, and stores pointers to these structures at specific offsets of the structure pointed by a1.
- `frag_adda_lea_move_bra`: Short code fragment that adds 1 to a0, then loads the address of a fixed memory address into a1, then copies 18010 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_moveq_move_lea_lsl_adda_movea_rts`: Short code fragment that loads 0 into d0, then copies the memory at a0 to d0, then loads the address of a fixed memory address into a0, then shifts d0 left by 2, then adds d0 to a0, then copies the memory at a0 to a5, then returns.
- `frag_movea_bra_2`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code.
- `frag_jsr_movea_move_btst_bne_adda_bra`: Short code fragment that calls another routine, then copies a0 to a1, then copies a5 to a0, then copies a fixed memory address to d1, then tests bit 1 of d1, then branches if the last result was not zero, then tests bit 3 of d1, then branches if the last result was not zero, then adds 2 to a5, then jumps to another point in the code.
- `frag_suba_cmpi_beq_bra`: Short code fragment that subtracts 240 from a1, then compares the memory at a1 with 41, then branches if the last result was zero, then compares the memory at a1 with 42, then branches if the last result was zero, then jumps to another point in the code.
- `frag_adda_cmpi_beq_bra`: Short code fragment that adds 1 to a0, then adds 240 to a1, then compares the memory at a1 with 41, then branches if the last result was zero, then compares the memory at a1 with 42, then branches if the last result was zero, then jumps to another point in the code.
- `frag_movea_adda_move_btst_beq_cmpi_bcs`: Short code fragment that copies a5 to a0, then adds 1 to a5, then copies a fixed memory address to d0, then tests bit 2 of d0, then branches if the last result was zero, then compares the memory at an offset from a6 with 11, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_movea_adda_move_btst_beq_cmpi_bcs_2`: Short code fragment that copies a5 to a0, then adds 1 to a5, then copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was zero, then compares the memory at an offset from a6 with 11, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_movea_adda_move_btst_beq_cmpi_bcs_3`: Short code fragment that copies a5 to a0, then adds 1 to a5, then copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then compares the memory at an offset from a6 with 11, then branches if the carry flag is set, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_moveq_move_lea_lsl_adda_movea_bra_3`: Short code fragment that loads 0 into d0, then copies the memory at a0 to d0, then loads the address of a fixed memory address into a0, then shifts d0 left by 2, then adds d0 to a0, then copies the memory at a0 to a5, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 18679 to the memory at an offset from a0, then copies 32120 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 18790 to the memory at an offset from a0, then copies 32120 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 18901 to the memory at an offset from a0, then copies 32120 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies 19014 to the memory at an offset from a0, then copies 32120 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 1 to the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 2 to the memory at an offset from a4 (2 times in a row), then jumps to another point in the code.
- `frag_lea_move_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_subi_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then subtracts 64 from the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_addi_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then adds 64 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_move_bra_6`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bclr_bset_bra`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 1 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 0 of a fixed memory address, then jumps to another point in the code.
- `clear_and_initialize`: Clears a byte at a fixed memory address, loads addresses from two fixed locations into a0 and a2, then writes zero values to multiple word and longword offsets of the structures pointed by a0 and a2, including setting a specific word offset to 2.
- `frag_move_btst_beq_bra`: Short code fragment that copies a fixed memory address to d1, then tests bit 5 of d1, then branches if the last result was zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_clr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_lea_move_bra`: Short code fragment that compares the memory at an offset from a6 with 41, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies 19127 to the memory at an offset from a0, then copies 32120 to the memory at an offset from a0, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `frag_tst_beq_clr_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_lea_move_bra_2`: Short code fragment that compares the memory at an offset from a6 with 41, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies 19222 to the memory at an offset from a0, then copies 32120 to the memory at an offset from a0, then loads the address of a fixed memory address into a5, then jumps to another point in the code.
- `process_command_sequence_2`: Reads commands from a sequence, updates positions based on command types, and advances the sequence pointer.
- `frag_movea_bra_4`: Short code fragment that copies a5 to a0, then jumps to another point in the code.
- `frag_adda_movea_bra`: Short code fragment that adds 1 to a5, then copies a5 to a0, then jumps to another point in the code.
- `frag_move_btst_bne_adda_bra`: Short code fragment that copies a fixed memory address to d0, then tests bit 5 of d0, then branches if the last result was not zero, then tests bit 3 of d0, then branches if the last result was not zero, then adds 2 to a5, then jumps to another point in the code.
- `process_object_data`: Reads object data from a buffer, updates object coordinates based on calculated values, and manages object state transitions through conditional branches.
- `frag_adda_bra_3`: Short code fragment that adds 1 to a0, then jumps to another point in the code.
- `frag_tst_beq_cmpi_adda_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 2, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code.
- `frag_adda_bra_4`: Short code fragment that adds 3 to a0, then jumps to another point in the code.
- `frag_move_sub_tst_ble_clr_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts d0 from a fixed memory address, then tests a fixed memory address, then branches if the comparison was less or equal, then clears a fixed memory address, then returns.
- `frag_move_tst_beq_subi_bset_rts`: Short code fragment that copies 3 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then sets bit 2 of a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_movea_bra_5`: Short code fragment that copies a fixed memory address to a5, then jumps to another point in the code.
- `process_projectile_collision`: Checks projectile collisions against targets, updates target states, and modifies projectile data based on collision results.
- `frag_movea_move_bra`: Short code fragment that copies a0 to a1, then copies the memory at a0 to d2, then jumps to another point in the code.
- `update_position_and_timer`: Updates position and timer values based on comparisons with global variables, then branches back to itself for continued processing.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `decrement_timer_3`: Decrements a 16-bit timer value in a global variable and performs conditional jumps based on the result and other global state, then branches to another routine.
- `frag_move_bra_8`: Short code fragment that copies 1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `check_target_collision`: Tests if a target object is eligible for collision detection by checking its state and position relative to the player, then updates the target's status byte and position data based on the result.
- `frag_movea_move_bra_2`: Short code fragment that copies a0 to a1, then copies the memory at a0 to d2, then jumps to another point in the code.
- `update_object_position`: Updates object position and timer values, performs conditional checks on object state and coordinates, and advances to the next object in a list.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `decrement_timer_4`: Decrements a 16-bit timer value in a structure and performs a conditional branch based on the result.
- `frag_move_bra_9`: Short code fragment that copies 1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `check_collision`: Tests collision conditions between objects and updates their state based on distance and flags, then branches to another routine for further processing.
- `frag_movea_move_bra_3`: Short code fragment that copies a0 to a1, then copies the memory at a0 to d2, then jumps to another point in the code.
- `update_position_7`: Updates position coordinates based on input values and performs boundary checks, then advances to the next position entry.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `decrement_counter`: Decrements a 16-bit counter at offset 20 of a structure pointed to by a1, then copies a 32-bit value from offset 16 of that structure to offset 12 of another structure pointed to by a0.
- `frag_move_bra_10`: Short code fragment that copies 1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `check_collision_2`: Examines object properties at memory locations pointed to by a0 and a6, comparing their values with constants and flags.
- `frag_movea_move_bra_4`: Short code fragment that copies a0 to a1, then copies the memory at a0 to d2, then jumps to another point in the code.
- `update_position_and_timer_2`: Updates position and timer values in a data structure, and branches to another routine when the timer reaches zero.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `decrement_timer_5`: Decrements a timer value located at offset 20 of a structure pointed to by a1, and if the result is zero, it branches to another routine.
- `frag_move_bra_11`: Short code fragment that copies 1 to the memory at an offset from a0, then copies the memory at an offset from a1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_cmpa_bne_clr_bra`: Short code fragment that copies a fixed memory address to d0, then compares a0 with d0, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `initialize_object_data`: Loads word values from a pointer into memory locations at two separate addresses, then loads another word value into a third location and stores it at a fourth address.
- `frag_lea_move_bra_7`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_lea_clr_move_cmp_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears d0, then copies the memory at a0 to d0, then compares d0 with the memory at a6, then branches if the last result was zero, then clears the memory at an offset from a6, then loads the address of a fixed memory address into a0, then copies 4 to the memory at an offset from a0, then returns.
- `frag_move_rts_6`: Short code fragment that copies 19982 to the memory at an offset from a0, then returns.
- `frag_clr_movea_bra`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to a5, then jumps to another point in the code.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a6 to a fixed memory address, then jumps to another point in the code.
- `frag_movea_clr_move_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at an offset from a6 (2 times in a row), then copies 4 to the memory at an offset from a0 (2 times in a row), then returns.
- `update_object_state`: Updates the state of an object by decrementing its counter and managing its active status flags, then advances a pointer to the next object.
- `frag_moveq_move_lea_mulu_adda_jsr_bra`: Short code fragment that loads 0 into d0, then copies the memory at a5 (advancing a5) to d0, then loads the address of a fixed memory address into a0, then multiplies d0 by 10 (unsigned), then adds d0 to a0, then copies a0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `update_entity_position`: Reads a byte from a global variable, uses it as an index to calculate a memory address, then updates entity position data based on the indexed values and performs arithmetic operations on coordinates.
- `update_animation_state`: Reads a byte from a global pointer, uses it as an index to calculate a memory address, then updates animation state variables based on the indexed data.
- `frag_move`: Short code fragment that copies the memory at a1 to d0, then copies the memory at a0 to d1, then copies the memory at a1 to d1, then copies the memory at a2 to d0, then copies the memory at a0 to the memory just below a0 (moving a0 down), then copies d0 to the memory just below a0 (moving a0 down).
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_position_6`: Reads a byte from a pointer, uses it as an index to calculate a memory address, stores that address in a global variable, then calls another routine before returning.
- `process_command_sequence_3`: Reads bytes from a sequence, uses them as indices to access a table, and updates structure fields based on the table values.
- `update_position_data_3`: Loads a byte from a pointer, uses it as an index to calculate a memory address, stores that address in a global variable, then calls another routine before returning.
- `frag_move_bra_12`: Short code fragment that copies 33281 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_13`: Short code fragment that copies 33282 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies 33284 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_15`: Short code fragment that copies 33288 to a fixed memory address, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_16`: Short code fragment that copies 33282 to a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_7`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `read_joystick_input`: Processes joystick movement data from a hardware register and sets bits in a word variable based on specific bit patterns, then stores the result in a global variable.
- `frag_bset_bra_3`: Short code fragment that sets bit 1 of d2, then jumps to another point in the code.
- `frag_bset_bra_4`: Short code fragment that sets bit 3 of d2, then jumps to another point in the code.
- `frag_bset_bra_5`: Short code fragment that sets bit 2 of d2, then jumps to another point in the code.
- `frag_bset_bra_6`: Short code fragment that sets bit 4 of d2, then jumps to another point in the code.
- `frag_bset_bra_7`: Short code fragment that sets bit 5 of d2, then jumps to another point in the code.
- `update_entity_state`: Updates entity state flags and performs conditional operations based on bit tests and comparisons.
- `frag_move_tst_beq_cmpi_addi_subi_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then tests d0, then branches if the last result was zero, then compares the memory at an offset from a1 with 9, then branches if the last result was zero, then adds 1 to the memory at an offset from a1, then subtracts 1 from d0, then jumps to another point in the code.
- `update_counter_values`: Loads a byte value from memory, tests if it's zero, compares it with another value, updates counters, and loops back to process more data.
- `frag_move_tst_beq_cmpi_addi_subi_bra_2`: Short code fragment that copies the memory at an offset from a0 to d0, then tests d0, then branches if the last result was zero, then compares a fixed memory address with 9, then branches if the last result was zero, then adds 1 to a fixed memory address, then subtracts 1 from d0, then jumps to another point in the code.
- `update_display_chars`: Updates character display values at multiple memory locations with numeric data from a buffer, then waits for specific joystick button states before proceeding.
- `frag_jsr_moveq_move_bra`: Short code fragment that calls another routine (2 times in a row), then loads 0 into d0, then copies 2 to a fixed memory address, then calls another routine, then loads 0 into d0, then calls another routine, then jumps to another point in the code.
- `frag_move_and_tst_beq_bra`: Short code fragment that copies a fixed memory address to d0, then masks d0 with the memory at a0, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_move_bset_jsr_bra`: Short code fragment that loads the address of a fixed memory address into a2, then copies 3003 to the memory at an offset from a2, then copies 1911 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_bset_jsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a2, then copies 3003 to the memory at an offset from a2, then copies 1911 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then sets bit 2 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_jsr_bra`: Short code fragment that sets bit 0 of a fixed memory address, then copies 31 to a fixed memory address, then copies 1 to a fixed memory address, then copies 10 to a fixed memory address, then copies 250 to a fixed memory address, then copies 34 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_jsr_bra_2`: Short code fragment that sets bit 1 of a fixed memory address, then copies 31 to a fixed memory address, then copies 2 to a fixed memory address, then copies 10 to a fixed memory address, then copies 258 to a fixed memory address, then copies 34 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_jsr_bra_3`: Short code fragment that sets bit 2 of a fixed memory address, then copies 31 to a fixed memory address, then copies 2 to a fixed memory address, then copies 10 to a fixed memory address, then copies 266 to a fixed memory address, then copies 34 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_jsr_bra_4`: Short code fragment that sets bit 3 of a fixed memory address, then copies 31 to a fixed memory address, then copies 3 to a fixed memory address, then copies 10 to a fixed memory address, then copies 274 to a fixed memory address, then copies 34 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_jsr_bra_5`: Short code fragment that sets bit 4 of a fixed memory address, then copies 31 to a fixed memory address, then copies 11 to a fixed memory address, then copies 10 to a fixed memory address, then copies 282 to a fixed memory address, then copies 34 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_move_bset_bra`: Short code fragment that copies 9 to a fixed memory address, then sets bit 2 of a fixed memory address, then jumps to another point in the code.
- `handle_input_wait`: Handles input processing by checking joystick status, waiting for vertical blank interrupt, and managing game state transitions based on input conditions.
- `write_object_coordinates`: Writes coordinate and flag data to memory locations based on values read from specific addresses, then waits for a vertical blank interrupt before returning.
- `frag_tst_beq_subi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `frag_move_jsr_btst_bne_rts`: Short code fragment that copies 50 to a fixed memory address, then calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 3, then branches if the last result was zero, then copies 2 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 3 to a fixed memory address, then returns.
- `compare_and_update_forward`: Loads word values from memory locations, compares them, updates pointers and counters in forward direction, then returns.
- `compare_and_update_backward`: Loads word values from memory locations, compares them, updates pointers and counters in backward direction, then returns.
- `process_rendering_loop`: Processes a rendering loop by calculating offsets, loading data from memory, performing conditional operations based on byte values, calling rendering functions with varying parameters, and updating counters and pointers.
- `frag_addi_move_bra`: Short code fragment that adds 8 to a fixed memory address, then adds 1 to a fixed memory address, then copies 20 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `initialize_projectile_data`: Writes structured data values including coordinates, dimensions, and flags into multiple memory locations pointed to by a global variable, using calculated offsets and fixed constants.
- `frag_move_movea_rts`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then returns.
- `frag_move_movea_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then returns.
- `frag_move_movea_rts_3`: Short code fragment that copies 4 to a fixed memory address, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then returns.
- `frag_move_movea_rts_4`: Short code fragment that copies 8 to a fixed memory address, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address (3 times in a row), then returns.
- `initialize_system`: Sets up system resources by calling several initialization routines, stores the current stack pointer to a global variable, and copies data between multiple memory locations using fixed offsets.
- `initialize_graphics_data`: Initializes graphics library handles and copies data from a structure to global variables, then performs a comparison check on a word value before returning.
- `update_dma_and_input`: Updates DMA control registers and processes input from hardware, including checking joystick status and managing timing loops with decrementing counters.
- `setup_input_processing`: Sets up initial values in global variables, checks for a specific condition in memory, and enters a loop that processes input from hardware registers while updating memory locations.
- `initialize_dma_channels`: Sets up DMA channel configurations by writing specific values to multiple hardware registers including DMACON and several custom register addresses, then calls several other routines to complete the initialization process.
- `frag_jsr_move_rts`: Short code fragment that calls another routine (3 times in a row), then copies 1024 to a fixed memory address, then calls another routine, then returns.
- `frag_move_not_ror_tst_blt_rts`: Short code fragment that copies a fixed memory address to d0, then inverts d0, then rotates d0 right by 1, then copies d0 to a fixed memory address, then tests d0, then branches if the comparison was less, then returns.
- `frag_move_rts_9`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `convert_number_to_digits`: Takes a word value and converts it into a series of individual decimal digits stored in a memory buffer, processing the number in thousands, hundreds, tens, and units places.
- `frag_jsr_lea_move_addi_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies a fixed memory address to the memory at a0, then adds 48 to the memory at a0 (advancing a0) (2 times in a row), then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `frag_move_beq_bsr_addi_bra_rts`: Short code fragment that copies the memory at a2 (advancing a2) to a fixed memory address, then branches if the last result was zero, then calls another routine, then adds 6 to a fixed memory address, then jumps to another point in the code, then returns.
- `calculate_object_properties`: Calculates object property addresses based on register values and global variables, then copies various data fields to memory locations at fixed offsets.
- `setup_object_properties`: Calculates an address based on register values and global variables, then copies various data fields to memory locations at fixed offsets from another address.
- `allocate_memory_block`: Attempts to allocate a large memory block with specific parameters, retrying with smaller sizes until successful or reaching zero size, then stores the allocation result and size.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `update_and_copy_data`: Updates several global variables with incremented values, copies data from one memory location to another using a loop, and then updates additional memory locations with calculated values.
- `frag_move_sub_cmp_bgt_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then compares d0 with a fixed memory address, then branches if the comparison was greater, then returns.
- `calculate_coordinates`: Performs arithmetic operations including shifts, multiplications, and additions on values from memory, then stores the results to various memory locations in a structured pattern.
- `configure_interrupt_handlers`: Configures interrupt settings by reading from custom registers, setting up interrupt enable bits, copying data to specific memory locations, and updating interrupt request registers with predefined values.
- `frag_move_add_dbra_rts`: Short code fragment that copies 5 to d2, then copies the memory at a1 (advancing a1) to d1, then adds d0 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d2, then returns.
- `frag_move_addi_rts`: Short code fragment that copies 1 to a fixed memory address, then adds 32768 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns.
- `process_data_blocks_2`: Processes data blocks by toggling flags, copying memory data, updating structures, and managing a loop of conditional operations with bit manipulation and pointer arithmetic.
- `process_data_blocks`: Copies data from one memory area to another while checking for specific 32-bit signatures, then executes different code paths based on the signature matches.
- `fill_pattern_buffer_with_word_pairs`: Loops 5 times reading a 32-bit value from the source in a1, then writes to the destination in a0 a starting counter word at offset 224 incremented by 2 each iteration, followed by the high and low halves of the source value as two 16-bit words, advancing both pointers.
- `frag_move_movea_addq_dbra_rts`: Short code fragment that copies 384 to d3, then copies 31 to d4, then copies a fixed memory address to a1, then copies d3 to the memory at a0 (advancing a0), then adds 2 to d3, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d4, then returns.
- `frag_move_movea_addq_dbra_rts_2`: Short code fragment that copies 384 to d3, then copies 31 to d4, then copies a fixed memory address to a1, then copies d3 to the memory at a0 (advancing a0), then adds 2 to d3, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d4, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 29972 to a fixed memory address, then copies 32772 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_tst_beq_move_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 4 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 30054 to a fixed memory address, then copies 32816 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 30054 to a fixed memory address, then copies 32800 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_tst_beq_move_clr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 48 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then returns.
- `handle_interrupts_and_return`: Saves all registers to the stack, reads interrupt status from hardware registers, checks specific interrupt bits and branches to different handlers based on their state, then restores registers and returns from exception.
- `frag_movem_move_rte`: Short code fragment that restores saved registers from the stack, then copies 2 to a fixed memory address, then returns from the exception.
- `frag_movem_move_rte_2`: Short code fragment that restores saved registers from the stack, then copies 4 to a fixed memory address, then returns from the exception.
- `handle_interrupt_request`: Processes interrupt requests by testing specific bits in hardware status registers, branching to different handlers based on the interrupt type, and updating interrupt request flags accordingly.
- `frag_btst_bne_jsr_movem_move_rte`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `frag_movem_move_rte_3`: Short code fragment that restores saved registers from the stack, then copies 48 to a fixed memory address, then returns from the exception.
- `frag_cmpi_bne_btst_rts`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was not zero, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_addq_cmpi_beq_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 50, then branches if the last result was zero, then returns.
- `frag_clr_addi_cmpi_beq_bsr_rts`: Short code fragment that clears a fixed memory address, then adds 1 to a fixed memory address, then compares a fixed memory address with 10, then branches if the last result was zero, then calls another routine, then returns.
- `frag_clr_addq_cmpi_beq_bsr_rts`: Short code fragment that clears a fixed memory address, then adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `frag_clr_addq_cmpi_beq_bsr_rts_2`: Short code fragment that clears a fixed memory address, then adds 1 to a fixed memory address, then compares a fixed memory address with 10, then branches if the last result was zero, then calls another routine (3 times in a row), then returns.
- `frag_clr_addi_cmpi_beq_bsr_rts_2`: Short code fragment that clears a fixed memory address, then adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was zero, then calls another routine (4 times in a row), then returns.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 3 to a fixed memory address, then copies 5 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then calls another routine (4 times in a row), then returns.
- `initialize_object_properties`: Sets multiple object property fields including width, height, and type, then performs two separate operations that update a global variable and call another routine with different data sources.
- `setup_object_properties_2`: Configures object properties by setting specific values in global variables and updating a table entry before calling another routine twice with different parameters.
- `set_object_properties`: Sets specific values in global variables and updates object properties by calling another routine twice with different data pointers and values.
- `configure_object_properties`: Sets specific values in global variables and updates a table entry before calling another routine twice with different parameters.
- `frag_jsr_rts`: Short code fragment that calls another routine (7 times in a row), then returns.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then tests bit 1 of a fixed memory address, then branches if the last result was not zero, then tests bit 2 of a fixed memory address, then branches if the last result was not zero, then returns.
- `clear_bit_and_set_properties`: Clears bit 0 of a global variable, sets multiple object properties including a counter and coordinates, then copies a calculated value from a register to another global variable.
- `reset_input_flags`: Clears a specific bit in a global variable, sets other global variables to fixed values, copies word values from memory to global variables, and then calls another routine with a calculated value.
- `clear_second_input_flag`: Clears a different bit in a global variable, sets other global variables to fixed values, copies word values from memory to global variables, and then calls another routine with a calculated value.
- `frag_lea_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_clr_move_addi_jsr_rts`: Short code fragment that clears the memory at an offset from a0, then copies the memory at an offset from a0 to a fixed memory address, then adds 48 to a fixed memory address, then copies 40 to a fixed memory address, then copies 37 to a fixed memory address, then copies 0 to a fixed memory address, then copies 10 to a fixed memory address, then calls another routine, then returns.
- `frag_clr_move_addi_jsr_rts_2`: Short code fragment that clears the memory at an offset from a0, then copies the memory at an offset from a0 to a fixed memory address, then adds 48 to a fixed memory address, then copies 82 to a fixed memory address, then copies 37 to a fixed memory address, then copies 0 to a fixed memory address, then copies 10 to a fixed memory address, then calls another routine, then returns.
- `frag_clr_move_addi_jsr_rts_3`: Short code fragment that clears the memory at an offset from a0, then copies the memory at an offset from a0 to a fixed memory address, then adds 48 to a fixed memory address, then copies 190 to a fixed memory address, then copies 37 to a fixed memory address, then copies 0 to a fixed memory address, then copies 10 to a fixed memory address, then calls another routine, then returns.
- `frag_jsr_move_rts_2`: Short code fragment that calls another routine, then copies 31596 to a fixed memory address, then copies 2048 to a fixed memory address, then calls another routine, then copies a fixed memory address to a fixed memory address, then returns.
- `load_and_process_files`: Loads file data into memory locations, processes file operations, and stores results in specific global variables through multiple library calls.
- `call_old_open_library`: Library stub: loads its arguments and the exec library base, calls OldOpenLibrary and returns its result to the caller.
- `open_and_read_file`: Opens a file using DOS library calls with specific access mode, reads data into memory locations, and handles file closing operations.
- `frag_movea_move_jsr_clr_rts`: Short code fragment that copies a fixed memory address to a6, then copies a fixed memory address to d1, then calls another routine, then clears a fixed memory address, then returns.
- `update_file_pointers`: Updates file pointer locations in global variables and performs sequential data operations including reading and writing structured data blocks, then returns.
- `parse_icon_file_chunks`: Opens the NSIIcons file, reads its 8-byte header, then iterates through chunks by searching for four-character identifiers (BHDR and BODY) using a chunk-finding helper, storing the resulting pointers into global variables at offsets from the base data pointer.
- `process_coordinates`: Processes coordinate data by reading position values, performing arithmetic operations including subtraction, multiplication, and bit manipulation, then stores calculated results in memory locations.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bra_17`: Short code fragment that copies 2 to the memory at an offset from a4, then jumps to another point in the code.
- `process_object_data_2`: Processes object data by copying memory blocks, updating flags, and calling other routines based on conditional checks of object properties.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a5 (2 times in a row), then clears the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.
- `calculate_positions`: Calculates position values using multiplication, addition, and bit manipulation operations.
- `update_coordinates_2`: Updates coordinate values by reading from memory locations, performing arithmetic operations, and storing results in specific memory offsets.
- `set_render_parameters_2`: Calculates rendering parameters including position, color, and flags by performing arithmetic operations on various global values and object properties.
- `set_render_parameters`: Sets rendering parameters including position, color, and flags.
- `initialize_menu_data`: Initializes menu-related data by copying values to global variables, calling another routine, and then transferring word-sized data from one memory location to another in a loop.
- `frag_lsl_lea_move_bsr_rts`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a fixed memory address, then copies 640 to a fixed memory address, then copies 28330 to a fixed memory address, then calls another routine, then returns.
- `copy_memory_block`: Copies a block of 16 words from one memory location to another using a loop with decrementing counter, then updates a global variable pointer and calls a routine to complete the operation.
- `initialize_item_data`: Initializes item-related data by copying values to global variables, calling another routine, and then transferring word-sized data from one memory location to another in a loop.
- `frag_move_jsr_rts`: Short code fragment that copies 34290 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `frag_move_jsr_rts_2`: Short code fragment that copies 1000 to a fixed memory address, then copies 28378 to a fixed memory address, then calls another routine, then returns.
- `initialize_item_data_2`: Initializes item-related data by copying values to global variables, calling another routine, and then transferring word-sized data from one memory location to another in a loop.
- `frag_move_jsr_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine (4 times in a row), then returns.
- `frag_movea_lea_clr_jsr_move_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then clears d0, then calls another routine, then copies d0 to a6, then copies d0 to a fixed memory address, then returns.
- `open_and_read_file_header`: Opens a file using DOS library calls with specific access mode, reads a fixed amount of data into memory, and stores the next data word from the file.
- `frag_move_addi_jsr_rts`: Short code fragment that copies a fixed memory address to d1, then copies a fixed memory address to d2, then adds 8 to d2, then copies a fixed memory address to d3, then calls another routine, then copies a fixed memory address to d1, then calls another routine, then returns.
- `decode_texture_data`: Decodes texture data by reading bytes from memory, performing bit shifts and OR operations, and storing the results as words in a destination buffer.
- `initialize_data_structure`: Initializes a data structure by storing the stack pointer, loading addresses from global variables, and calling a decompression routine.
- `decompress_data`: Decompresses data using a run-length encoding algorithm that handles both literal bytes and repeated sequences.
- `frag_adda_cmp_beq_bra_move_rts`: Short code fragment that adds 12 to a0, then compares d0 with the memory at a0 (advancing a0), then branches if the last result was zero, then adds the memory at a0 (advancing a0) to a0, then jumps to another point in the code, then copies the memory at a0 (advancing a0) to d0, then returns.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `handle_bit_flags_and_operations`: Handles bit flag operations by testing specific bits in global variables, performs conditional operations based on those flags, and clears a global variable when certain conditions are met.
- `calculate_offset_value`: Computes a word value by subtracting a memory value from 15, multiplying the result by 17, and storing it at a fixed memory location.
- `update_loop_values_2`: Clears specific global variables, updates loop counters by adding values from global variables, performs conditional checks on loop bounds, and calls another routine for processing.
- `frag_addi_bset_subi_bmi_bra`: Short code fragment that adds 16 to a fixed memory address, then sets bit 0 of a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then jumps to another point in the code.
- `frag_subi_addi_bset_move_cmp_bge_bra`: Short code fragment that subtracts 16 from a fixed memory address, then adds 1 to a fixed memory address, then sets bit 1 of a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_move_add_subi_bra`: Short code fragment that copies a fixed memory address to d0, then adds d0 to a fixed memory address, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_move_sub_addi_bra`: Short code fragment that copies a fixed memory address to d0, then subtracts d0 from a fixed memory address, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_addi_bset_subi_bmi_rts`: Short code fragment that adds 16 to a fixed memory address, then sets bit 2 of a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then returns.
- `frag_subi_addi_bset_move_cmp_bge_rts`: Short code fragment that subtracts 16 from a fixed memory address, then adds 1 to a fixed memory address, then sets bit 3 of a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then returns.
- `frag_move_add_subi_bset_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to a fixed memory address, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then subtracts 29 from a fixed memory address, then sets bit 1 of a fixed memory address, then returns.
- `frag_move_sub_addi_bset_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts d0 from a fixed memory address, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then adds 29 to a fixed memory address, then sets bit 1 of a fixed memory address, then returns.
- `decrement_and_process_loop`: Decrements a global variable, calls another routine for processing, calculates offsets based on global variables, and processes a loop of graphic data.
- `increment_and_process_loop`: Increments a global variable, calls another routine for processing, calculates offsets based on global variables, and processes a loop of graphic data.
- `process_graphic_data`: Calls a processing routine, calculates offsets based on global variables, reads bytes from memory, and processes a loop of graphic data with incrementing pointers.
- `calculate_and_process_data`: Calculates an offset using multiplication and addition operations, then processes a loop of graphic data by reading bytes and calling another routine while updating pointers.
- `frag_lea_moveq_move_mulu_add_adda_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then multiplies d1 by a fixed memory address (unsigned), then adds d0 to d1, then adds d1 to a0, then returns.
- `update_loop_values`: Processes a loop of data by multiplying a value, adding it to a base, comparing against bounds, and storing results while decrementing a counter.
- `frag_move_mulu_add_bsr_bra`: Short code fragment that copies a fixed memory address to d3, then multiplies d3 by a fixed memory address (unsigned), then adds d3 to d1, then copies the memory at a1 to d3, then copies the memory at an offset from a1 to d4, then calls another routine, then jumps to another point in the code.
- `frag_move_mulu_sub_bsr_bra`: Short code fragment that copies a fixed memory address to d3, then multiplies d3 by a fixed memory address (unsigned), then subtracts d3 from d1, then copies the memory at an offset from a1 to d3, then copies the memory at a1 to d4, then calls another routine, then jumps to another point in the code.
- `setup_blitter_parameters`: Configures blitter hardware registers including source and destination pointers, modulo values, control settings, and size parameters for graphics operations.
- `compute_and_process_offsets`: Calculates offset values using multiplication and addition operations, updates pointers based on computed values, and processes graphic data through multiple subroutine calls before returning.
- `iterate_and_update_pointers`: Copies the a0 register to a5, processes a loop of graphic data with byte operations, updates pointers and calculates offsets using multiplication before repeating the process.
- `initialize_rendering_loop`: Initializes rendering parameters by calculating offsets, clearing status flags, setting up DMA registers, and processing a loop of graphic data with conditional updates.
- `copy_and_process_memory_blocks`: Initializes source and destination addresses, performs memory copying operations with nested loops, processes data blocks by reading bytes and calling another routine while updating pointers.
- `copy_memory_blocks`: Copies memory blocks from a source address to a destination using multiplication factors and nested loops to handle multiple iterations of data transfer.
- `process_division_results`: Performs division operations with bit shifts, processes results through a loop, and stores updated values while managing comparison checks.
- `calculate_fractional_values`: Calculates fractional values by performing division operations with bit shifts and stores the results in memory locations for later use.
- `extract_and_store_bits`: Extracts specific bits from word values using shift and mask operations, then stores the results in designated memory locations.
- `call_display_alert`: Library stub: loads its arguments and the intuition library base, calls DisplayAlert and returns its result to the caller.
- `frag_movea_lea_clr_jsr_move_rts_2`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then clears d0, then calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_jsr_rts_6`: Short code fragment that calls another routine (2 times in a row), then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `update_memory_pointers`: Updates multiple memory locations by reading from indexed pointers, performing calculations, and storing results while incrementing counters and setting flags.
- `configure_audio_channels`: Configures audio hardware registers for sound output by checking bit flags, setting channel parameters, and managing playback state.
- `frag_move_jsr_rts_4`: Short code fragment that copies 4 to a fixed memory address, then calls another routine, then returns.
- `decrement_and_check_audio_timers`: Decrements audio timer values in multiple global variables and branches to specific handlers based on whether the timers reach zero, updating audio channel parameters and DMA control bits accordingly.
- `frag_bset_rts`: Short code fragment that sets bit 0 of a fixed memory address, then returns.
- `update_audio_channels`: Updates audio channel parameters using data from a table, sets DMA control bits, and handles conditional jumps to other routines based on bit tests.
- `update_pointer_and_dispatch`: Clears a register, loads an address from memory into a0, reads a byte from that address, compares it to 255, and if not equal increments the pointer and updates another memory location before branching.
- `setup_audio_dma_parameters`: Sets up DMA audio parameters by writing values to hardware registers including AUD1LCH, AUD1LEN, AUD1PER, AUD1VOL, and DMACON, then performs conditional operations based on bit testing.
- `frag_clr_movea_move_addi_lsl_adda_bra`: Short code fragment that clears d0, then copies a fixed memory address to a0, then copies the memory at a0 to d0, then adds 1 to a fixed memory address, then shifts d0 left by 2, then copies a fixed memory address to a1, then adds d0 to a1, then copies the memory at a1 to a fixed memory address, then jumps to another point in the code.
- `setup_audio_channels`: Configures audio registers for channel 2 using data from a table, updates pointers and flags, and handles conditional branching based on bit tests.
- `load_and_update_pointer`: Reads a byte from a global variable, increments that variable, shifts the byte value left by two bits, uses the shifted value as an offset to calculate another address, and loads a long word from that address into a global variable.
- `setup_audio_parameters`: Initializes audio playback by configuring hardware registers with sound data pointers, frequency values, volume settings, and updating memory pointers.
- `frag_clr_movea_move_addi_lsl_adda_rts`: Short code fragment that clears d0, then copies a fixed memory address to a0, then copies the memory at a0 to d0, then adds 1 to a fixed memory address, then shifts d0 left by 2, then copies a fixed memory address to a1, then adds d0 to a1, then copies the memory at a1 to a fixed memory address, then returns.
- `copy_sound_data`: Copies sound data from one location to another while searching for specific byte values, updating pointers and a counter during the process.
- `calculate_memory_addresses`: Adds fixed offsets to a base memory address and stores the resulting addresses into multiple global variables, returning the final calculated address after adding another offset.
- `initialize_sound_table`: Initializes a sound data table by setting up memory addresses and values for multiple audio entries, then returns to the caller.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a0 to a0, then copies 4784 to d0, then copies the memory at an offset from a0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### Persian Gulf Inferno, The (1989)(Innerprise)(NTSC).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
