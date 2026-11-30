# Game 3635 (final day, the (1990)(computec verlag)[cr ep]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03635). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901376 top-level bytes in 23 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 145 of 145 named (0 author symbols), 145 of 145 described (50 by rule, 70 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 175 of 175 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 330760 bytes, 106 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6010 of 6010 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 541696 |
| code | 5128 |
| data | 291605 |
| padding | 4579 |
| unused | 58368 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:00 | 1 | 99 | 3 |
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:01 | 1 | 99 | 3 |
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:0d | 1 | 155 | 3 |
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:bootblock | 1 | 311 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:0d#unpacked | 1 | 4352 | 56 |
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:04 (raw code file, load address unknown) | 1 | 961 | 50 |
| Final Day, The (1990)(Computec Verlag)[cr EP].adf:7b (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- runtime segment an address (play-lgpwide): 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf:00: TetraPack 2.2 (xfd) stream found by ancient scan (18476 -> 73728 bytes) but only 0 of 18 sampled windows are in reference RAM: not used
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf:01: TetraPack 2.2 (xfd) stream found by ancient scan (51504 -> 196608 bytes) but only 0 of 35 sampled windows are in reference RAM: not used
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf:0d: crunched executable unpacked with ancient scan (DefJam Cruncher 3.2 (xfd), 113104 -> 274432 bytes), 88 of 88 windows confirmed in reference RAM, loaded at an address: recovered as u6
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf:04: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf:7b: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf: blocks 1105-1105 (bytes 565760-566272) hold ASCII text
- final day, the (1990)(computec verlag)[cr ep]/Final Day, The (1990)(Computec Verlag)[cr EP].adf:0d: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 52992 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `validate_and_copy_data` (bootblock): Validates data parameters and copies data between memory locations while updating global counters and managing bit flags in hardware registers. Kind: track/checksum validation. Pass path: the branch where bVar7 is false and the data copy operation proceeds (i.e., the 'if (bVar7)' condition fails, allowing execution to enter the data copying loop)..
- `process_data_block` (04 (raw code file, load address unknown)): Processes a data block by copying bytes from a source buffer to a destination, handling boundary conditions and updating counters in a global structure. Kind: disk hardware check. Pass path: The check passes if CIAB_PRB is read correctly and the data matches expected values; the successful path takes the branch where `bVar7` is false and proceeds to load data via `u7__sub_0190()` and `u7__sub_0256()`..
- `start_disk_read_if_flagged` (04 (raw code file, load address unknown)): When the condition flag on entry is true, writes a transfer pointer, transfer length and sync values to the disk and DMA registers, then calls two routines. Kind: disk track check. Pass path: branch taken when check passes (bne.b an address in caller sub_04A8), followed by bsr.w an address and cmp.b #an address, d0.
- `start_disk_dma_write` (04 (raw code file, load address unknown)): When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result. Kind: disk track check. Pass path: The check passes when 'CIAA_PRA & 8' is true, leading to execution of the DMA setup and call to u7__sub_0AF0(), which likely verifies a valid disk track or sector..
- `deselect_drive_bit` (04 (raw code file, load address unknown)): Clears one drive-select bit in the drive port register, with the bit chosen from a stored drive index, and keeps the other port bits unchanged. Kind: disk hardware check. Pass path: the branch is taken when the check passes, and the routine deselects a drive bit in CIAB_PRB.
- `wait_for_port_bit_clear` (04 (raw code file, load address unknown)): Writes an all-ones value to a global, calls two routines, then polls bit five of it for a bounded count. Kind: disk hardware check. Pass path: returns 0 (success) when bit 5 of CIAA_PRA is clear.
- `set_port_direction_bit` (04 (raw code file, load address unknown)): Calls a routine for a status byte, clears bit one when the sign argument is non-negative, forces bit zero on, writes the byte to the port register and calls a routine. Kind: disk hardware check. Pass path: The check passes if the value from u7__sub_0C32() is less than -1 (i.e., negative), which would cause the branch to be taken and set a specific bit in CIAB_PRB. If the check fails, it likely leads to a different code path or trap..
- `frag_bsr_move` (04 (raw code file, load address unknown)): Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 15000 to d0. Kind: disk hardware check. Pass path: btst.b #an address, an address.l branches to an address (continues execution) when check passes.
- `build_drive_select_bits` (04 (raw code file, load address unknown)): Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value. Kind: disk hardware check. Pass path: The check passes if the condition in the routine (likely involving CIAB_PRB and drive select bits) matches expected values, allowing execution to continue without triggering a trap or sabotage path. The specific branch taken when the check .

## Functions


### Final Day, The (1990)(Computec Verlag)[cr EP].adf:00

- `copy_memory_loop`: Copies memory bytes in a loop from one location to another while comparing addresses and performing bit operations on a value.
- `rotate_and_store`: Rotates a value right by one bit, stores the high byte of the original value to a memory location, and returns the rotated value with the most significant bit set.
- `bit_shift_and_accumulate`: Performs bit shifting operations on a value while counting iterations, accumulating results through rotation operations.

### Final Day, The (1990)(Computec Verlag)[cr EP].adf:01

- `copy_memory_loop_v2`: Copies memory bytes in a loop from one location to another while comparing addresses and performing bit operations on a value, with different address offsets.
- `rotate_and_store_byte`: Rotates a value right by one bit, stores the high byte to a memory location, and returns the rotated value with the most significant bit set.
- `bit_shift_accumulate`: Performs bit shifting operations on a value while counting iterations, accumulating results through rotation operations and handling carry flags.

### Final Day, The (1990)(Computec Verlag)[cr EP].adf:0d

- `decode_bit_stream`: Processes a bit stream by performing left shifts, checking carry flags, and accumulating values through multiple iterations with conditional logic.
- `process_bit_stream_2`: Processes a bit stream by performing left shifts, checking carry flags, and accumulating values through multiple iterations with conditional branching based on the processed bits.
- `process_bit_stream`: Processes a bit stream by performing left shifts, checking carry flags, and accumulating values through multiple iterations with conditional branching.

### Final Day, The (1990)(Computec Verlag)[cr EP].adf:bootblock

- `initialize_boot_block`: Loads the address of a location in the code into a0, stores that address at offset 128 of the structure in a6, then executes a trap instruction.
- `frag_move_lea_dbra_jmp`: Short code fragment that copies 8192 to the status register, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies 255 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `initialize_hardware`: Initializes hardware registers including clearing memory areas, setting up DMA control registers, configuring interrupt enable bits, and managing joystick status through multiple register writes.
- `validate_and_copy_data`: Validates data parameters and copies data between memory locations while updating global counters and managing bit flags in hardware registers.
- `copy_data_chunks`: Copies data in chunks from a source buffer to a destination, updating counters and handling remainder bytes until all data is copied.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `process_string_characters`: Processes characters from a buffer by incrementing a counter, testing for null terminator, and converting uppercase letters to lowercase while calculating a hash value.
- `frag_divu_swap_movem_rts`: Short code fragment that divides d0 by 72 (unsigned), then swaps the halves of d0, then restores saved registers from the stack, then returns.
- `frag_tst_beq_bset_cmpm_rts`: Short code fragment that tests the memory at a0, then branches if the last result was zero, then sets bit 5 of the memory at a0, then sets bit 5 of the memory at a1, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was zero, then returns.
- `frag_movem_moveq_add_dbra_tst_rts`: Short code fragment that saves registers on the stack, then loads 127 into d1, then loads 0 into d0, then adds the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then tests d0, then restores saved registers from the stack, then returns.
- `validate_disk_parameter`: Checks if a disk parameter value falls within a valid range of 0 to 10, and adjusts it by rounding down to the nearest multiple of 11 if it exceeds this range.
- `calculate_disk_parameters`: Calculates disk controller parameters by performing division and multiplication operations, then stores the results in memory locations.
- `frag_move_dbra_bsr_beq_bra`: Short code fragment that copies 3840 to a fixed memory address, then copies d6 to d0, then loops back while counting down d7, then calls another routine, then branches if the last result was zero, then copies 65516 to the memory at an offset from a6, then copies d6 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `manage_bit_operations`: Increments a counter, stores it at offset 20 of the structure in a6, clears bit 7 of the memory at a5, sets a bit in the memory at a5 based on the counter value, then performs conditional operations based on bit 4 of the memory at a3.
- `frag_btst_bne_addq_move_clr`: Short code fragment that tests bit 2 of the memory at a5, then branches if the last result was not zero, then adds 1 to d3, then copies d3 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 65516 to the memory at an offset from a6.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_ori_bclr_rts`: Short code fragment that copies the memory at an offset from a6 to d1, then merges 248 into the memory at a5, then clears bit d1 of the memory at a5, then returns.
- `handle_disk_operations`: Stores d0 at offset 14 of the structure in a6, sets bit 2 of the memory at a5, tests bit 0 of d0, clears bit 2 of the memory at a5 if the test fails, and performs conditional jumps based on comparisons with values at offsets from a6.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bset_subq_bra`: Short code fragment that sets bit 1 of the memory at a5, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `frag_bclr_addq_bset`: Short code fragment that clears bit 1 of the memory at a5, then adds 1 to the memory at an offset from a6, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5.
- `frag_move_dbra`: Short code fragment that copies d7 to the stack, then copies 2048 to d7, then loops back while counting down d7, then copies the top of the stack to d7.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a3, then branches if the last result was not zero, then returns.
- `initialize_disk_controller`: Configures disk controller registers with specific values, waits for a bit to be set in a status register through a loop with a countdown, then sets another register value before returning.
- `process_data_blocks`: Processes data blocks by reading from memory addresses, performing bit operations, storing results in a buffer, and swapping bytes based on values from the buffer.
- `frag_lsr_move_moveq_movem_rts`: Short code fragment that shifts d0 right by 1, then copies d0 to the memory at an offset from a6, then loads 255 into d0, then restores saved registers from the stack, then returns.
- `frag_lea_moveq_cmp_beq_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a2, then loads 10 into d1, then compares d0 with an indexed entry from a2, then branches if the last result was zero, then loops back while counting down d1, then loads 255 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `disable_dma_and_interrupts`: Clears a global variable, disables DMA channels by writing to the DMACON register with bit 15 cleared, and clears the same global variable multiple times.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmpi_beq_move_jmp`: Short code fragment that compares d4 with 4, then branches if the last result was zero, then copies a0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d0 to a fixed memory address, then copies d2 to a fixed memory address, then copies d3 to a fixed memory address, then copies d4 to a fixed memory address, then jumps to another point in the code.

### Final Day, The (1990)(Computec Verlag)[cr EP].adf:0d#unpacked

- `setup_display_dma`: Configures display DMA parameters by setting up various hardware registers, initializing memory locations, and managing bit flags for different display and interrupt control settings.
- `store_dma_values`: Stores a 32-bit value from a register to two 16-bit locations in a structure, writing the lower 16 bits to offset 6 and the upper 16 bits to offset 2.
- `copy_memory_blocks`: Copies data between memory locations using loop counters and address calculations, clears specific bits in global variables, and performs conditional clearing of bits based on a comparison with zero.
- `frag_clr_btst_beq_cmpi_jsr_move_rts`: Short code fragment that clears d3, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 0, then branches if the last result was zero, then calls another routine, then copies 1 to d3, then returns.
- `frag_jsr_cmpi_beq_bne_bclr_bra`: Short code fragment that calls another routine, then compares d3 with 1, then branches if the last result was zero, then compares a fixed memory address with 0, then branches if the last result was not zero, then clears bit 2 of a fixed memory address (2 times in a row), then calls another routine, then jumps to another point in the code.
- `handle_input_and_render`: Calculates values from memory addresses, copies data between arrays, tests bit 2 of a memory location, adds offset to an address if the test passes, and calls routines based on input from CIAA_PRA register.
- `frag_clr_cmpi_bne_beq_move_subi_rts`: Short code fragment that clears d3, then compares a fixed memory address with 0, then branches if the last result was not zero, then compares a fixed memory address with 0, then branches if the last result was zero, then copies 10 to a fixed memory address, then subtracts 1 from a fixed memory address (2 times in a row), then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d3, then returns.
- `validate_and_update_state`: Loads an address into a6, compares values at various offsets with zero or specific constants, and sets bit 7 of memory if conditions are met while checking vertical position values.
- `frag_btst_bne_clr_move_cmpi_bhi_bset_br`: Short code fragment that tests bit 7 of the memory at an offset from a6, then branches if the last result was not zero, then clears d1, then copies a fixed memory address to d1, then compares d1 with 80, then branches if the comparison was higher (unsigned), then sets bit 7 of the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then jumps to another point in the code.
- `process_game_objects`: Iterates through a game object table, checks conditions on each object, and calls a function when certain criteria are met.
- `update_position_counter`: Updates a position counter based on byte values from a buffer and performs conditional checks against threshold values.
- `update_position_and_check_limit`: Reads a byte value from a buffer, adds it to a position counter in memory, and compares the result against a fixed threshold.
- `accumulate_and_compare_with_global`: Adds a byte value from a buffer to a counter at a memory location, then compares this sum with a calculated value from a global structure.
- `subtract_and_bound_check`: Subtracts a byte value from a counter and performs a conditional check against a calculated threshold.
- `execute_function_if_conditions_met`: Iterates through game objects, checking if specific conditions are met before calling another function.
- `frag_cmpi_bne_movea_bra`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was not zero, then copies an address to a4, then jumps to another point in the code.
- `load_and_blit_data`: Loads data from a table using indexed offsets and configures blitter registers to perform multiple graphics operations.
- `setup_blitter_parameters`: Configures multiple blitter registers with calculated values based on input parameters and a lookup table.
- `reset_object_flags_and_call_function`: Clears specific flags in two object structures and calls a function to reset their state.
- `adjust_coordinates_and_validate`: Performs arithmetic operations on coordinate values based on input conditions, then validates the results against thresholds using conditional branches.
- `frag_cmpi_bls_subi_addi_bra`: Short code fragment that compares d2 with 31, then branches if the comparison was lower or same (unsigned), then subtracts 32 from d2, then adds 2 to d5, then jumps to another point in the code.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `initialize_dma_parameters`: Initializes DMA parameters for hardware operations by loading addresses from memory locations and setting up loop counters.
- `update_dma_parameters`: Updates DMA parameter entries in a global table with addresses and values from input buffers, then increments counters and performs conditional operations based on those counters.
- `frag_cmpi_beq_move`: Short code fragment that compares d4 with 4, then branches if the last result was zero, then copies a0 to a fixed memory address, then copies d1 to a fixed memory address, then copies d0 to a fixed memory address, then copies d2 to a fixed memory address, then copies d3 to a fixed memory address, then copies d4 to a fixed memory address.
- `process_dma_transfer`: Handles direct memory access operations by configuring hardware registers, processing data transfers through a global pointer, and managing interrupt flags before calling another routine to complete the operation.
- `handle_input_and_display`: Handles input from joystick/mouse fire buttons and disk status, then performs display operations by copying character data to buffers and updating screen values through loops.
- `copy_character_data_to_buffer`: Copies character data from a lookup table to a destination buffer, handling special cases for different character codes and repeating the copy operation multiple times.
- `frag_movem_moveq_bsr_dbra_rts`: Short code fragment that saves registers on the stack, then loads 16 into d5, then calls another routine, then loops back while counting down d5, then restores saved registers from the stack, then returns.
- `initialize_blitter_and_clear_memory`: Waits for vertical blanking, configures blitter registers with specific values, and clears a memory region with zero values using a loop.
- `initialize_coprocessor`: Sets up coprocessor registers COP1LCH and COPJMP1 with specific values, then returns immediately.
- `frag_move_movea_swap_rts`: Short code fragment that copies an address to d0, then copies 50994 to a0, then copies d0 to the memory at an offset from a0, then swaps the halves of d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `frag_movea_adda_lea_move_cmpa_bne_rts`: Short code fragment that copies a fixed memory address to a0, then copies a0 to a2, then adds 240 to a2, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with a2, then branches if the last result was not zero, then returns.
- `update_and_process_table`: Updates a global variable and processes table entries in a loop, incrementing the variable after each iteration until it reaches sixteen.
- `initialize_animation_table`: Initializes a table of animation data by setting each entry to a fixed address and calling another routine for each entry, repeating a specific number of times based on a global variable's value.
- `find_min_max_values`: Scans through a 2D array of bytes, tracking minimum and maximum values found in the data structure.
- `setup_blitter_operations`: Configures blitter registers with various parameters including source and destination addresses, sizes, and control words for graphics operations.
- `process_table_entries`: Processes entries in a table by reading byte values, calculating offsets, and conditionally calling another routine.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 14 of a fixed memory address, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 256 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then copies 38420 to a fixed memory address, then returns.
- `calculate_screen_offset`: Calculates horizontal and vertical screen offsets based on values read from a global variable, then calls another routine with these computed values.
- `configure_blitter_dma`: Sets up multiple blitter operations by configuring source, destination, and control registers for graphics rendering tasks.
- `copy_animation_data`: Copies animation frame data from a source buffer to a destination while processing pixel information and clearing unused bytes.
- `frag_movea_move_clr_adda_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 190 to d0, then clears the memory at an offset from a0, then adds 8 to a0, then loops back while counting down d0, then returns.
- `update_animation_frame`: Updates animation frame data by copying values from a table to a target location while incrementing an index counter.
- `initialize_audio_dma`: Initializes audio DMA parameters by setting up volume registers, clearing audio channels, and configuring various hardware registers for sound output.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 64 to d0, then copies d0 to a fixed memory address (4 times in a row), then copies 4095 to d1, then loops back while counting down d1, then loops back while counting down d0, then returns.
- `manage_audio_dma`: Manages audio DMA channel setup by calculating memory addresses for sound data, processing multiple display entries through another routine, and updating frame counters for audio playback.
- `process_display_entry`: Processes a display list entry by reading graphics data from a table, updating position and color information, and writing the results to a display buffer structure.
- `update_dma_parameters_3`: Loads values from memory locations relative to a3 and d4 register into a6 structure, performs arithmetic operations on these values, updates fields in the structure based on comparison results, writes a value to the DMACON register, calls another routine, and stores several values from the structure to memory locations pointed by a4 and a5 before returning.
- `update_dma_parameters_2`: Configures DMA display list entries for audio and video channels using data from memory tables, then enables the DMA channels by setting bit 15 of the DMACON register.
- `frag_cmpa_bne_lea_rts`: Short code fragment that compares a6 with 54556, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `frag_cmpa_bne_lea_rts_2`: Short code fragment that compares a6 with 54580, then branches if the last result was not zero, then loads the address of a location in the code into a4, then returns.
- `initialize_display_dma`: Performs extensive initialization of DMA parameters including setting up various hardware registers like DMACON, CIAA_PRA, and JOY1DAT, loads data from memory locations into registers, performs multiple arithmetic operations and comparisons, handles conditional branches based on register values, calls other routines through jsr and bsr instructions, and manages data movement between memory locations.

### Final Day, The (1990)(Computec Verlag)[cr EP].adf:04 (raw code file, load address unknown)

- `decode_hex_character`: Decodes hexadecimal characters from memory by performing bit shifts and lookups in predefined tables, then processes the results through a series of operations.
- `copy_byte_with_mask`: Copies a byte from one memory location to another using an index offset, then returns immediately.
- `process_data_block`: Processes a data block by copying bytes from a source buffer to a destination, handling boundary conditions and updating counters in a global structure.
- `calculate_hash_value`: Processes a string by incrementing a counter and applying bitwise operations to compute a hash value with division result.
- `frag_tst_beq_bset_cmpm_rts_2`: Short code fragment that tests the memory at a0, then branches if the last result was zero, then sets bit 5 of the memory at a0, then sets bit 5 of the memory at a1, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was zero, then returns.
- `frag_movem_moveq_add_dbra_tst_rts_2`: Short code fragment that saves registers on the stack, then loads 127 into d1, then loads 0 into d0, then adds the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then tests d0, then restores saved registers from the stack, then returns.
- `update_graphics_color`: Updates a graphics color register based on calculated values and manages bit flags in memory, then returns.
- `manage_bit_flags`: Manages bit flags in memory locations, performs subroutine calls based on conditional tests, and updates values at specific offsets.
- `frag_rts_bsr_bra`: Short code fragment that returns, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_move_ori_bclr_rts_2`: Short code fragment that copies the memory at an offset from a6 to d1, then merges 248 into the memory at a5, then clears bit d1 of the memory at a5, then returns.
- `update_flag_and_compare`: Sets a flag bit, clears another flag bit based on a condition, then compares values and calls subroutines accordingly.
- `frag_bset_subq_bra_2`: Short code fragment that sets bit 1 of the memory at a5, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code.
- `frag_bclr_addq_bset_2`: Short code fragment that clears bit 1 of the memory at a5, then adds 1 to the memory at an offset from a6, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5.
- `frag_move_dbra_2`: Short code fragment that copies d7 to the stack, then copies 2048 to d7, then loops back while counting down d7, then copies the top of the stack to d7.
- `frag_btst_bne_rts_2`: Short code fragment that tests bit 5 of the memory at a3, then branches if the last result was not zero, then returns.
- `configure_graphics_registers`: Writes multiple predefined values to specific memory offsets in a graphics control structure, then performs conditional loops with decrementing counters.
- `process_data_blocks_2`: Processes 10 blocks of data by reading word values, applying bit operations, and storing results in a buffer.
- `frag_lea_moveq_cmp_beq_dbra_rts_2`: Short code fragment that loads the address of the memory at an offset from a6 into a2, then loads 10 into d1, then compares d0 with an indexed entry from a2, then branches if the last result was zero, then loops back while counting down d1, then loads 255 into d0, then returns.
- `store_and_advance_pointer`: Saves several incoming register values into a global variable, then, when a condition holds, divides a value into quotient and remainder and drives another routine, repeatedly adjusting a counter and a pointer while advancing the pointer by a computed amount and resetting the counter.
- `fill_buffer_with_alternating_pattern`: Fills a buffer of 416 longwords with an alternating one-and-zero bit pattern, unless its first longword already holds that pattern.
- `mark_slot_until_range`: Loops up to ten times, and while a counter is zero it reads a byte and returns early when that byte is below eleven.
- `wait_for_value_match`: Runs three routines a count number of times, then polls up to ten times for a value equal to 28 and returns when it is found or the attempts run out.
- `program_blitter_registers`: Programs the blitter's control, pointer, modulo and size registers with values computed from its arguments through several helper calls.
- `step_eleven_position_counter`: Repeats a routine a count number of times while advancing a position counter that wraps every eleven steps.
- `start_blitter_copy_pass`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `validate_game_data`: Checks game data integrity by validating checksums and pattern matches across multiple memory regions, returning specific error codes based on validation failures.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `validate_data_checksum`: Validates data integrity by performing bit manipulation operations on longword values and comparing the results with expected checksums.
- `merge_alternating_bit_longwords`: Merges two longwords by keeping the alternating-bit positions of each, shifting the first one left by one bit and OR-ing it with the second.
- `xor_checksum_table`: XORs together the longwords of a table, sized by the count in the data register, then masks the result with an alternating-bit pattern and returns it.
- `shift_longword_pair_bits`: Shifts a longword and the word after it by the same count, then combines the shifted parts into one 32-bit result.
- `call_three_routines_in_order`: Calls three routines one after another and returns with no result.
- `store_masked_bit_pattern`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `search_pattern_match`: Searches for specific pattern matches in memory sequences using comparison operations and returns specific indices based on matching conditions.
- `frag_tst_beq_subq_addq_move_bsr_rts`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `frag_btst_bne_rts_3`: Short code fragment that tests bit 6 of the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `init_memory_block`: Initializes a block of memory by storing a sentinel value and several fixed constants at fixed offsets from a pointer.
- `start_disk_read_if_flagged`: When the condition flag on entry is true, writes a transfer pointer, transfer length and sync values to the disk and DMA registers, then calls two routines.
- `start_disk_dma_write`: When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result.
- `frag_move_btst_bne_subq_moveq_rts`: Short code fragment that copies an address to d0, then copies the memory at an offset from a0 to d1, then tests bit 1 of d1, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then copies 16384 to the memory at an offset from a0, then loads 255 into d0, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `deselect_drive_bit`: Clears one drive-select bit in the drive port register, with the bit chosen from a stored drive index, and keeps the other port bits unchanged.
- `wait_for_port_bit_clear`: Writes an all-ones value to a global, calls two routines, then polls bit five of it for a bounded count.
- `seek_drive_to_track`: Compares the stored track position with the target track, steps the head once for each track of difference, records the new position and returns 0.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `set_port_direction_bit`: Calls a routine for a status byte, clears bit one when the sign argument is non-negative, forces bit zero on, writes the byte to the port register and calls a routine.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 15000 to d0.
- `frag_subq_bne_rts`: Short code fragment that subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `build_drive_select_bits`: Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value.
