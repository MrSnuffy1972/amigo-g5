# Game 1298 (virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01298). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (914608 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 118 of 118 named (0 author symbols), 118 of 118 described (51 by rule, 57 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1095 of 1095 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 880 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2239 of 2240 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 11360 |
| code | 12122 |
| data | 703664 |
| padding | 70 |
| unused | 187392 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf:bootblock | 1 | 269 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 847 | 58 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 794 | 30 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 142 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 80 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| logged disk load from Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf | 1 | 15 | 2 |
| Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf bytes 29696-30208 (code never loaded by a reference run) | 1 | 92 | 1 |
| Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf bytes 144-512 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: custom-format (non-DOS) disk, 1392 non-empty blocks: matched against track-loaded segments
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 636 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 32 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 113 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 72 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: 15 executed PCs whose RAM was overwritten before any snapshot match its bytes 0-144: recovered as a unit run at an address
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: bytes 29696-30208 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 address
- Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf bytes 144-512 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 368 bytes decode)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: 3 logged loads cover 656 bytes of the image
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: 20 track-loaded blocks found in recovered runtime segments and classified through them
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 2-26 (bytes 1024-13824) outside the filesystem hold data, not code (opcode density 0.015, entropy 4.19)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 29-30 (bytes 14848-15872) outside the filesystem hold data, not code (opcode density 0.018, entropy 5.20)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 46-46 (bytes 23552-24064) outside the filesystem hold data, not code (opcode density 0.027, entropy 3.23)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 64-68 (bytes 32768-35328) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.70)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 70-72 (bytes 35840-37376) outside the filesystem hold data, not code (opcode density 0.003, entropy 2.74)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 74-123 (bytes 37888-63488) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.51)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 132-167 (bytes 67584-86016) outside the filesystem hold data, not code (opcode density 0.011, entropy 6.40)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 499-608 (bytes 255488-311808) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.62)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 616-719 (bytes 315392-368640) outside the filesystem hold data, not code (opcode density 0.007, entropy 4.90)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 724-849 (bytes 370688-435200) outside the filesystem hold data, not code (opcode density 0.037, entropy 6.22)
- virus (1988)(d. braben)[cr shockwave][t +6 axxess 1992]/Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf: blocks 851-1759 (bytes 435712-901120) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.14)
- 1 never-loaded region(s), 368 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_graphics_data` (runtime segment an address): Sets up graphics-related data structures including vertex coordinates and triangle definitions, then configures audio and DMA registers while initializing various global variables. Kind: disk hardware check. Pass path: The routine initializes graphics data and sets up hardware registers including ADKCON. If the check passes (i.e., the disk is valid), it continues execution with normal initialization. The presence of ADKCON manipulation and CIA register ac.

## Functions


### Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf:bootblock

- `store_next_entry_trap`: Loads the address of the next routine into a register, stores it into a global variable, and executes a trap before falling through into the following routine.
- `setup_vectors_and_jump`: Disables interrupts and DMA channels, sets up a new stack pointer, and copies a vector table from read-only memory into a memory region in a loop before jumping to it.
- `load_sector_then_jump`: Loads the address of a disk sector into a register, calls a routine, then loads a memory address and a byte count and calls another routine before jumping to that address.
- `store_masked_selector_word`: Computes a masked selector from a routine's result, stores its low two bits plus three as a word at the start of a structure in a3, stores a longword at offset three of that structure, writes two control values to global variables, and calls another routine before returning.
- `load_global_address`: Loads the address of a global variable into a register and returns.
- `load_interface_addresses`: Loads the addresses of the two parallel interface data registers into registers and returns without touching them.
- `step_units_in_rows_eleven`: Derives a unit count from one input and a position from another, calling a routine for each unit.
- `pulse_control_bit_on_status`: Initializes a control byte through a pointer, calls a routine that busy-waits on the beam position registers, then waits on a status bit and repeatedly pulses a control bit while a second status bit remains set.
- `validate_range_then_pulse_control`: Returns minus one when its input lies outside the zero-to-seventy-nine range.
- `alternate_flag_and_pulse_control`: Checks a stored flag and, when it is zero, increments it and clears a control bit, otherwise clears it, increments another counter, pulses a control bit, and returns the flag value.
- `set_control_bit_from_input`: Sets bit two of a control byte through a pointer when a register is zero and clears it otherwise.
- `set_selected_bit_high_flag`: Calls a routine that busy-waits on the beam position registers until it returns zero, reads a 16-bit value from a memory location, sets the bit selected by its low three bits in a control byte, sets the top bit of that byte, and returns.
- `repeat_raster_wait_until_zero`: Loads a counter with eleven and repeatedly calls a routine that busy-waits on the beam position registers until that routine returns zero, then restores the registers and returns.
- `repeat_raster_poll_until_zero`: Loads a counter with one hundred and twenty repeatedly calls a routine that busy-waits on the beam position registers until that routine returns zero, then restores the registers and returns.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `decode_interleaved_marker_blocks`: Waits for the vertical retrace, then scans a data structure for the 17721 marker and, for each occurrence, interleaves the bits of two adjacent words into a new buffer.
- `interleave_structure_bytes`: Reads two bytes from a structure, interleaves their bits, and stores the result in a register before returning.
- `copy_block_by_modular_index`: Computes an index from the low nibble of a register minus a stored byte, adding eleven when the result is negative, then copies 512 bytes from a table at that index into the destination and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies 16708 to a fixed memory address, then returns.
- `accumulate_counters_periodically`: Adds three 16-bit values from offsets 9A, 9C and 9E of a structure to global variables at offsets 2176, 2178 and 217A, then increments a counter at offset 98.
- `frag_move_bpl_lea_bra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then branches if the last result was not negative, then loads the address of a fixed memory address into a0, then jumps to another point in the code, then copies a0 to a fixed memory address, then returns.
- `pack_table_entries_into_buffer`: Stores an address in a global variable, then reads words from a table until a negative word is found, writing a packed high nibble and low nibble pair into a destination buffer at offset 49808, and returns.
- `copy_structure_data_blocks`: Copies data from three source structures to a destination buffer in chunks of 17 words each, with a total of 65 such blocks copied.
- `program_blitter_scan_sequence`: Disables blitters and clears several custom registers, then loops 65 times setting up blitter channels with addresses derived from a table pointer and a destination buffer.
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
- `frag_bsr_lea_move_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then copies a fixed memory address to the memory at an offset from a0, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a0 to a fixed memory address, then calls another routine, then returns.
- `frag_move_andi_beq_bsr`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 32, then branches if the last result was zero, then calls another routine, then copies the top of the stack to d0.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_graphics_data`: Sets up graphics-related data structures including vertex coordinates and triangle definitions, then configures audio and DMA registers while initializing various global variables.
- `frag_move_lea_clr_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then clears the memory at an offset from a6, then copies 15 to a fixed memory address, then clears a fixed memory address (4 times in a row), then copies the top of the stack to a6, then returns.
- `frag_move_lea_eori_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then exclusive-ors 15 into d0, then copies the top of the stack to a6, then returns.
- `frag_move_lea_andi_eori_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then masks d0 with 15, then copies d0 to a fixed memory address, then exclusive-ors 15 into d0, then copies d0 to the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `frag_move_lea_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then copies the top of the stack to a6, then returns.
- `copy_structure_data`: Copies 16 longwords and 6 words from multiple fixed offsets in a table to a destination structure, with each group of longwords followed by a clear instruction, then stores 6 words from another table at specific offsets in the same structure.
- `frag_move_lea_andi_clr_movea_rts`: Short code fragment that copies a6 to the stack, then loads the address of a location in the code into a6, then masks d0 with 63, then copies d0 to the memory at an offset from a6 (2 times in a row), then copies 65535 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies the top of the stack to a6, then returns.
- `process_game_object_update`: Processes game object state updates including movement calculations, conditional operations based on bit flags, and updating various counters and parameters.
- `initialize_structure`: Initializes multiple fields in a data structure pointed to by a0 with zero or specific values, then performs conditional operations based on data from another buffer, updating fields and calling routines based on parsed input.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_tst_beq_move_andi_lsr_clr_bra`: Short code fragment that tests d1, then branches if the last result was zero, then copies d1 to d2, then masks d1 with 15, then shifts d2 right by 4, then copies d1 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then clears the memory at an offset from a0, then jumps to another point in the code.
- `frag_neg_move_bra`: Short code fragment that negates d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `update_movement_state`: Updates movement-related fields in a data structure based on input values and performs conditional operations including negation and value clamping.
- `frag_move_bra_clr`: Short code fragment that copies 65535 to the memory at an offset from a0, then jumps to another point in the code, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code, then copies 2 to the memory at an offset from a6, then clears the memory at an offset from a0, then jumps to another point in the code.
- `set_interrupt_handlers`: Configures interrupt vector table entries with specific routine addresses and sets up hardware registers for interrupt management.
- `frag_move_addq_bra_cmpi_ble`: Short code fragment that copies 65535 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then jumps to another point in the code, then compares d1 with 64, then branches if the comparison was less or equal, then copies 64 to d1, then copies d1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_cmpi_bgt_tst_beq`: Short code fragment that copies 65535 to the memory at an offset from a6, then jumps to another point in the code, then compares d1 with 1, then branches if the comparison was greater, then tests d1, then branches if the last result was zero, then copies 2 to d1, then copies d1 to the memory at an offset from a6, then jumps to another point in the code.
- `jump_table_dispatch`: Uses a jump table to dispatch execution to different functions based on input values, performing indirect function calls through an array of addresses.
- `store_and_set_bit`: Writes a word value to two different locations in a structure, reads from a table using the value as an index, and sets a bit in another structure based on a comparison result.
- `disable_audio_channels`: Reads a 4-bit flag from a structure, clears it, disables DMA channels, writes audio registers for each enabled channel with specific values, waits for raster lines, and then re-enables DMA with a specific bit set.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `update_object_movement`: Updates the movement state of a game object stored in the structure pointed to by a0, clamping its horizontal and vertical speeds to the range -64 to 64 and advancing its position by the current speed.
- `reset_audio_volumes`: Checks a condition in a structure, updates a counter if the condition is not met, compares the counter to a constant, and if equal sets multiple audio volume registers to zero while also setting a specific register to a fixed value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_globals_enable_dma`: Clears four 32-bit global variables to zero and writes a value of 15 to the DMA controller register to enable the DMA channels, then returns.
- `frag_tst_bne_subi_neg_asr_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then subtracts 8192 from d1, then negates d1, then shifts d1 right by 2, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `update_global_state`: Loads data from a table indexed by a parameter into a global structure, performs comparisons with values in the global structure, and updates specific fields of the global structure based on the comparison results.
- `frag_movem_or_add_rts`: Short code fragment that copies several registers to or from memory, then merges the memory at an offset from a1 into d6, then adds a location in the code to d4, then copies several registers to or from memory, then restores saved registers from the stack, then returns.
- `frag_tst_bpl_btst_bne_move_add_movem_rt`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d4, then adds a location in the code to d4, then copies d4 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_cmp_bgt_lea_bra`: Short code fragment that compares d1 with d2, then branches if the comparison was greater, then compares d1 with d3, then branches if the comparison was greater, then compares d1 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_cmp_bgt_lea_bra_2`: Short code fragment that compares d2 with d3, then branches if the comparison was greater, then compares d2 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_cmp_bgt_lea_bra_3`: Short code fragment that compares d3 with the memory at an offset from a0, then branches if the comparison was greater, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `bitwise_and_operation`: Performs bitwise AND operations between source data and destination memory locations across multiple offsets, using bit shifting and masking techniques.
- `update_animation_data`: Processes animation frame data by updating position and velocity values, then stores the results back to memory locations.
- `bitwise_and_or_operation_2`: Executes a combination of bitwise AND and OR operations on source data with destination memory locations at various offsets, applying bit manipulation techniques.
- `bitwise_or_operation`: Performs bitwise OR operations on data from a source buffer with destination words at multiple offsets, shifting bits left and right based on input parameters.
- `bitwise_and_or_not_operation_2`: Carries out mixed bitwise AND, OR, and NOT operations on source data with destination memory locations across multiple memory addresses using bit shifting.
- `bitwise_and_not_operation`: Executes bitwise AND NOT operations on data from a source buffer with destination words at multiple offsets, combining bit shifts with logical operations.
- `bitwise_or_and_not_operation_2`: Performs bitwise OR operations followed by AND NOT operations on source data with destination memory locations at various offsets, applying bit manipulation techniques.
- `bitwise_and_or_operation`: Carries out mixed bitwise AND and OR operations on data from a source buffer with destination words across multiple memory locations using bit shifting techniques.
- `bitwise_and_or_not2_operation_2`: Executes bitwise AND NOT operations combined with OR operations on source data with destination memory locations across multiple memory offsets using bit shifting.
- `bitwise_and_or_not_operation`: Executes a combination of bitwise AND, OR, and NOT operations on data from a source buffer with destination words at various offsets, applying different logical operations to specific memory locations.
- `bitwise_or_operation_2`: Performs bitwise OR operations between source data and destination memory locations across multiple offsets, applying bit manipulation techniques with bit shifting.
- `bitwise_or_and_not_operation`: Performs bitwise OR operations followed by AND NOT operations on data from a source buffer with destination words across multiple memory locations using bit shifting.
- `bitwise_and_or_not3_operation`: Executes a combination of bitwise AND, OR, and NOT operations on source data with destination memory locations at various memory offsets using bit shifting techniques.
- `bitwise_and_or_not2_operation`: Executes bitwise AND NOT operations combined with OR operations on data from a source buffer with destination words at various memory offsets, applying different logical operations to specific locations.
- `apply_bitwise_or_operation`: Performs bitwise OR operations on data from a source buffer with destination words at multiple memory locations, followed by AND NOT operations with inverted shifted bits.
- `bitwise_or_and_not3_operation`: Carries out OR operations followed by AND NOT operations on data from a source buffer with destination words across multiple memory locations using bit shifting techniques.
- `apply_bitwise_and_operation`: Executes bitwise AND operations on data from a source buffer with destination words at multiple memory locations, applying negation to the shifted bits.
- `bitwise_and_not4_operation`: Performs bitwise AND NOT operations on data from a source buffer with destination words at multiple offsets, applying negation to the shifted bits before storing results.
- `apply_bitwise_or_and_not_operation`: Carries out OR operations followed by AND NOT operations on data from a source buffer with destination words across multiple memory locations using shifted bit patterns.
- `bitwise_or_and_not5_operation`: Executes OR operations followed by AND NOT operations on data from a source buffer with destination words across multiple memory locations using bit shifting and logical negation.
- `frag_tst_bne_move_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then copies 11796 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address, then copies 4 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `frag_jsr_tst_bne_rts`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_video_system`: Initializes video interrupt handling by setting up display registers, configuring CIA interrupt control registers, and managing interrupt enable flags.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `handle_video_interrupt`: Processes video interrupt handling including display register updates, joystick input reading, and color palette management while managing hardware interrupt states.
- `handle_keyboard_command_dispatch`: Saves two registers and reads a keyboard status byte, returning early when bit 3 is clear.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 128 to the memory at a1, then copies 128 to the memory at an offset from a1, then returns.
- `frag_bchg_ori_movem_move_andi_rts`: Short code fragment that flips bit d0 of a fixed memory address, then merges 124 into d0, then merges 244 into d6, then copies several registers to or from memory, then copies the memory at a1 to d2, then masks d2 with 3, then returns.
- `frag_move_andi_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_graphics_registers`: Configures multiple graphics hardware registers including bitplane and sprite control registers, sets up display window parameters, and initializes copper list pointers for video rendering.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### logged disk load from Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf

- `load_address_to_global`: Loads the address of the instruction following the trap into a 32-bit global variable and executes a trap.
- `configure_dma_interrupts_and_colour`: Writes the DMA and interrupt enable registers and the background colour register, then makes two calls to unnamed routines.

### Virus (1988)(D. Braben)[cr Shockwave][t +6 Axxess 1992].adf bytes 29696-30208 (code never loaded by a reference run)

- `copy_tables_configure_blitter`: Returns immediately when called with a nonzero value in a1, otherwise it copies several tables into fast memory, configures the blitter and playfield registers based on the current display position, and returns.
