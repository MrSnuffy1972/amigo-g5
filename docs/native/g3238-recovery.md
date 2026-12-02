# Game 3238 (crazy sue goes on (1992)(h. jumpshoe)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03238). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (913296 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 15 raw-word lines |
| Functions named and described | pass, 265 of 265 named (0 author symbols), 265 of 265 described (138 by rule, 118 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 260 of 260 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 430080 bytes, 90 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5068 of 5069 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2668 |
| code | 9584 |
| data | 263476 |
| padding | 640 |
| unused | 636928 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Disk-Validator | 1 | 386 | 1 |
| Crazy Sue Goes On (1992)(H. Jumpshoe).adf:Crazy_Sue_II | 1 | 187 | 36 |
| Crazy Sue Goes On (1992)(H. Jumpshoe).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1866 | 134 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 3 |
| Crazy Sue Goes On (1992)(H. Jumpshoe).adf:Crazy_Sue_II#unpacked | 1 | 2731 | 90 |

## Cases handled

- runtime segment an address (play-rs-m1500-unpk01): 235 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- crazy sue goes on (1992)(h. jumpshoe)/Crazy Sue Goes On (1992)(H. Jumpshoe).adf:Crazy_Sue_II: crunched executable unpacked with ancient scan (Double Action 1.0 (xfd), 241988 -> 430080 bytes), 163 of 163 windows confirmed in reference RAM, loaded at an address: recovered as u5
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- crazy sue goes on (1992)(h. jumpshoe)/Crazy Sue Goes On (1992)(H. Jumpshoe).adf:Crazy_Sue_II: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 1 never-loaded region(s), 430080 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_hardware` (Crazy_Sue_II): Sets up hardware registers by writing specific values to custom control locations, configures CIAB port B with a series of bytes, and enables DMA and interrupt channels before copying a code fragment and jumping to another routine. Kind: disk hardware check. Pass path: The routine initializes CIAB_PRB and performs a series of writes, likely checking for specific hardware responses or states (e.g., disk drive activity or CIA register values) to verify the presence of a valid disk or specific hardware confi.

## Functions


### Disk-Validator

- `initialize_validator`: Sets up validation parameters and initializes data structures based on global state, then performs a series of operations involving bit manipulation and conditional execution before returning.

### Crazy Sue Goes On (1992)(H. Jumpshoe).adf:Crazy_Sue_II

- `initialize_hardware`: Sets up hardware registers by writing specific values to custom control locations, configures CIAB port B with a series of bytes, and enables DMA and interrupt channels before copying a code fragment and jumping to another routine.
- `frag_movea_move_sub_cmpa_bcs_subq_bne_b`: Short code fragment that copies a location in the code to a1, then copies a location in the code to d0, then subtracts a1 from d0, then compares a0 with a1, then branches if the carry flag is set, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_adda_move_subq_bne_bra`: Short code fragment that adds d0 to a0, then adds d0 to a1, then copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then subtracts 4 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_subq_move_lea_moveq_jmp`: Short code fragment that subtracts 1 from d6, then copies d6 to d3, then loads the address of a location in the code into a6, then loads 8 into d4, then jumps to the address in a4.
- `frag_move_dbra_lea_bra`: Short code fragment that copies d6 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_moveq_lea_jmp`: Short code fragment that loads 3 into d4, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_addi_bra`: Short code fragment that adds 6 to d6, then jumps to another point in the code.
- `frag_moveq_lea_jmp_2`: Short code fragment that loads 10 into d4, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_moveq_bra`: Short code fragment that loads 16 into d4, then jumps to another point in the code.
- `initialize_and_process`: Initializes multiple pointers and processes data through a loop that shifts bits and updates a global variable, then branches based on the processed value to execute different code paths.
- `frag_cmp_bcs_beq_lea_jmp`: Short code fragment that compares d6 with 6, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_lea_jmp`: Short code fragment that loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_beq_lea_moveq_jmp`: Short code fragment that compares d6 with 2, then branches if the carry flag is set, then branches if the last result was zero, then loads the address of a location in the code into a6, then loads 1 into d4, then jumps to the address in a4.
- `frag_moveq_jmp`: Short code fragment that loads 2 into d4, then jumps to the address in a4.
- `frag_moveq_bra_2`: Short code fragment that loads 3 into d3, then jumps to another point in the code.
- `frag_moveq_tst_beq_bra`: Short code fragment that loads 1 into d3, then tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_lea_bra`: Short code fragment that tests d6, then branches if the last result was zero, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_beq_bra_2`: Short code fragment that tests d6, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmp_bcs_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_lea_jmp_2`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads the address of a location in the code into a6, then jumps to the address in a5.
- `frag_cmp_bcs_moveq_lea_jmp`: Short code fragment that compares d6 with 3, then branches if the carry flag is set, then loads 8 into d4, then loads 10 into d3, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_add_lea_bra`: Short code fragment that adds d6 to d3, then loads the address of a location in the code into a6, then jumps to another point in the code.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d6, then branches if the last result was not zero, then loads 7 into d4, then loads 2 into d2, then jumps to another point in the code.
- `frag_moveq_move_lea_jmp`: Short code fragment that loads 8 into d4, then copies 130 to d2, then loads the address of a location in the code into a6, then jumps to the address in a4.
- `frag_add_movea_adda_move_dbra_bra`: Short code fragment that adds d2 to d6, then copies a2 to a6, then adds d6 to a6, then copies the memory just below a6 (moving a6 down) to the memory just below a2 (moving a2 down), then loops back while counting down d3, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 7 into d3, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 4 into d3, then jumps to another point in the code.
- `frag_moveq_cmp_bcs_beq_bra`: Short code fragment that loads 2 into d3, then compares d6 with 1, then branches if the carry flag is set, then branches if the last result was zero, then loads 3 into d3, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `frag_lsl_beq_roxl_dbra_jmp`: Short code fragment that shifts d5 left by 1, then branches if the last result was zero, then rotates d6 left through the extend flag by 1, then loops back while counting down d4, then jumps to the address in a6.
- `frag_cmpa_beq_move_roxl_bra`: Short code fragment that compares a0 with a1, then branches if the last result was zero, then copies the memory just below a0 (moving a0 down) to d5, then copies d5 to the memory at an offset from a3, then rotates d5 left through the extend flag by 1, then jumps to another point in the code.
- `copy_and_compare`: Copies bytes from one memory area to another while comparing addresses, then performs conditional operations based on byte comparisons with predefined values.
- `frag_move_movea_jmp`: Short code fragment that copies d0 to the memory just below a2 (moving a2 down), then copies a location in the code to a2, then copies 0 to the memory at an offset from a4 (2 times in a row), then jumps to the address in a2.
- `frag_move_subq_bne_bra`: Short code fragment that copies the memory just below a0 (moving a0 down) to d2, then copies the memory just below a0 (moving a0 down) to d1, then copies d1 to the memory just below a2 (moving a2 down), then subtracts 1 from d2, then branches if the last result was not zero, then copies d1 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d1, then copies the memory just below a0 (moving a0 down) to d2, then jumps to another point in the code.

### Crazy Sue Goes On (1992)(H. Jumpshoe).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_move_lea`: Short code fragment that jumps to another point in the code, then copies 9 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `initialize_video_and_interrupts`: Enables interrupts and DMA channels, configures coprocessor registers, calls multiple routines for initialization, and sets up global variables related to video and game state.
- `frag_move_bsr_rts`: Short code fragment that copies 9984 to the status register, then copies 32767 to a fixed memory address (3 times in a row), then calls another routine, then copies a fixed memory address to a fixed memory address (3 times in a row), then returns.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies 16 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_movem_jsr_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine (4 times in a row), then copies 16 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_movem_bsr_move_rte_2`: Short code fragment that saves registers on the stack, then calls another routine, then copies 2048 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `keyboard_interrupt`: Handles keyboard interrupt processing by reading hardware registers, clearing specific bits, performing bit rotations, and updating a global variable with the result.
- `state_check`: Checks a global state variable and performs conditional operations based on comparisons with memory values, updating another global variable when conditions are met.
- `frag_tst_beq_subq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_tst_bmi_bra`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was not zero, then copies 4 to a fixed memory address, then tests a fixed memory address, then branches if the last result was negative, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `conditional_branch`: Performs multiple conditional checks against a global variable and branches to different routines based on the comparison results.
- `frag_tst_beq_subq_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_addq_bra`: Short code fragment that compares a fixed memory address with 500, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `check_and_update_value`: Tests a global variable and branches if zero, then decrements another global variable and branches if positive.
- `frag_subq_bmi_movea_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was negative, then copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then jumps to another point in the code.
- `frag_movea_adda_tst_beq_move_bra`: Short code fragment that copies a location in the code to a0, then adds 6 to a0, then tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to a fixed memory address, then copies the memory at an offset from a0 to a fixed memory address, then copies a0 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `character_dispatch`: Dispatches based on character comparisons to perform various memory updates and operations, including setting global variables to specific values or incrementing counters.
- `frag_move_rts`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `frag_clr_rts_3`: Short code fragment that clears a fixed memory address, then returns.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at an offset from a0, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 65535 to the memory at an offset from a0, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_rts_3`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 65535 to a fixed memory address, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_addq_rts`: Short code fragment that loads the address of a location in the code into a0, then adds 1 to the memory at an offset from a0, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a2, then copies 5 to the memory at an offset from a2, then copies 2 to the memory at an offset from a2, then returns.
- `counter_decrement`: Decrements a counter when certain conditions are met, updating a global variable with the result of the decrement operation.
- `frag_tst_beq_subq_bgt_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the comparison was greater, then copies 380 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `frag_subq_bgt_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the comparison was greater, then copies 380 to a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `memory_initialize`: Initializes multiple memory locations with specific values, setting several global variables to zero and others to a fixed value.
- `data_pattern_fill`: Fills memory locations with calculated values using arithmetic operations and bit manipulation, updating multiple memory locations in sequence.
- `frag_movem_subq_move_dbra_rts`: Short code fragment that saves registers on the stack, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_cmpi_bne_dbra_rts`: Short code fragment that saves registers on the stack, then copies an address to a5, then compares the memory at a5 with 160, then branches if the last result was not zero, then compares the memory at a5 with 161, then branches if the last result was not zero, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `initialize_blitter`: Configures blitter registers with specific values and performs several blitter-related operations including setting up source and destination pointers, then sets a control register to a fixed value.
- `frag_move_movea_bsr_rts`: Short code fragment that copies a1 to the stack, then copies 1024 to a1, then calls another routine, then copies 1024 to a fixed memory address, then copies 1 to a fixed memory address, then copies the top of the stack to a1, then returns.
- `decode_bit_pattern`: Processes bit sequences from a packed data stream, decoding patterns and writing decoded bytes to a destination buffer based on control bits and lookup values.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bit_shift_and_xor`: Processes a bit sequence by shifting bits right, XORing values, and rotating bits through carry flags while decrementing a counter to control the loop iterations.
- `memory_clear_loop`: Clears memory locations in a loop, setting specific bytes and words to zero while incrementing an address pointer through each iteration.
- `copy_initial_data`: Copies multiple data blocks from program memory to a global variable area, with each block consisting of long words and a word, and repeats this process for several blocks.
- `clear_structure_fields`: Clears specific fields in a structure by setting bytes and words to zero, then copies data from program memory to the same structure area.
- `frag_move_addq_cmpi_bne_rts`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to d0, then compares the memory at a0 with 65535, then branches if the last result was not zero, then returns.
- `input_handler`: Handles input processing by checking a condition, reading from memory locations, clearing or setting flags based on bit tests, and updating global variables with processed values.
- `frag_clr_move_btst_bne_tst_beq_addq_bra`: Short code fragment that clears a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies a fixed memory address to d0, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 1 to a fixed memory address, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_clr_cmp_bne_move_bra`: Short code fragment that clears a fixed memory address (2 times in a row), then compares d0 with 3, then branches if the last result was not zero, then copies 3 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d0 with 768, then branches if the last result was not zero, then copies 7 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_2`: Short code fragment that compares d0 with 256, then branches if the last result was not zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_3`: Short code fragment that compares d0 with 1, then branches if the last result was not zero, then copies 5 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_4`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 4 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_5`: Short code fragment that compares d0 with 259, then branches if the last result was not zero, then copies 2 to a fixed memory address, then jumps to another point in the code.
- `frag_cmp_bne_move_bra_6`: Short code fragment that compares d0 with 769, then branches if the last result was not zero, then copies 6 to a fixed memory address, then jumps to another point in the code.
- `update_flag_and_write_byte`: Updates a flag value based on input conditions, then writes a modified byte to a memory location and updates a pointer in a global variable.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `initialize_counter_and_convert`: Initializes a counter and performs arithmetic operations on it, then converts the result into a string representation by adding character values.
- `setup_audio_channels`: Initializes audio channel volumes by clearing multiple registers, setting up volume values for four channels, and configuring hardware registers related to sound output.
- `frag_moveq_movea_move_bclr_rts`: Short code fragment that loads 0 into d0, then copies an address to a0, then copies d0 to the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then clears bit 1 of a fixed memory address, then returns.
- `frag_tst_bmi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was negative, then returns.
- `manage_counter_values`: Loads a value from memory, performs conditional operations based on sign and comparison tests, and manages counter values with arithmetic and branching instructions.
- `update_counter_loop`: Performs arithmetic operations on a counter value, handles conditional branching based on comparisons, and manages loop control with increment and decrement operations.
- `update_audio_registers_2`: Updates audio volume registers based on comparisons between a value from a structure and threshold values from a table, storing a word value to a hardware register when conditions are met.
- `process_input_state`: Reads a byte value from a structure, extracts its lower four bits, and uses this value as an index to select different operations on position and state data within the same structure.
- `frag_move_rts_5`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `divide_and_compare`: Divides a byte value by three, swaps the result, and performs comparisons against specific values to determine branch targets for conditional execution.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `lookup_and_compare`: Performs a lookup operation using input data to index into a table, compares the result with another value, and branches based on the comparison outcome.
- `frag_move_rts_6`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrement_position_clamp_minimum`: Subtracts a byte parameter from a 16-bit position.
- `increment_position_clamp_maximum`: Adds a byte parameter to a 16-bit position.
- `update_and_compare`: Reads a byte value from a memory location, copies it to another location, clears the original, and performs arithmetic and comparison operations on word values in memory based on the copied byte.
- `subtract_and_compare`: Subtracts a value from memory, compares it with another value, and updates memory locations based on comparison results while potentially modifying control flow.
- `calculate_and_accumulate`: Calculates a value by multiplying and shifting input data, then adds this to another value and updates a phase counter in a structure.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `adjust_and_limit`: Adjusts a value by adding a processed byte, limits it to a maximum, and compares it against another value to update memory locations with either the adjusted or comparison result.
- `frag_move_rts_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `adjust_and_compare`: Adjusts a value based on input data, compares it with another value, and sets or clears flags depending on the comparison result.
- `frag_move_rts_8`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `process_sprite_attributes`: Reads sprite data from tables using index values, updates position and graphics parameters, and configures audio registers while managing frame counters.
- `process_sprite_data`: Reads sprite attributes from a table using index values from the input structure, updates position and graphics parameters, and writes modified data to another structure based on comparison results.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then jumps to another point in the code.
- `update_position_flag_2`: Compares a value from a table with another value in a global variable, stores the result of the comparison into a flag, and updates a position value based on the comparison result.
- `update_position_flag`: Updates a position flag based on comparison between two values and sets a byte to either zero or one depending on the result of the comparison.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a6, then jumps to another point in the code.
- `update_audio_registers`: Updates audio channel registers with specific values, waits for vertical blanking periods, then configures audio channels for playback.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `frag_not_rts`: Short code fragment that inverts the memory at an offset from a4, then returns.
- `frag_move_subq_not_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a4, then inverts the memory at an offset from a4, then returns.
- `frag_cmpi_ble_move_cmp_bpl_rts`: Short code fragment that compares the memory at an offset from a6 with 64, then branches if the comparison was less or equal, then copies 64 to the memory at an offset from a6, then copies the memory at an offset from a4 to d0, then compares d0 with the memory at an offset from a6, then branches if the last result was not negative, then copies d0 to the memory at an offset from a5, then returns.
- `frag_move_rts_9`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `frag_cmpi_ble_move_beq_clr_rts`: Short code fragment that compares the memory at an offset from a6 with 31, then branches if the comparison was less or equal, then copies 31 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a4, then clears the memory at an offset from a4, then returns.
- `frag_movea_adda_moveq_move_mulu_addi_rt`: Short code fragment that copies a0 to a1, then adds 22 to a1, then copies a1 to a2, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then multiplies d0 by 24 (unsigned), then adds 24 to d0, then adds d0 to a2, then copies the memory at an offset from a0 to d0, then returns.
- `initialize_audio_channels`: Initializes multiple audio channels by setting their period, length, and volume registers, then enables DMA for audio output.
- `perform_arithmetic_operations`: Performs arithmetic operations on input values, calls two subroutines that handle bit manipulation and flag updates, then returns.
- `frag_lsr_bcc_move_bset_rts`: Short code fragment that shifts d0 right by 1, then branches if the carry flag is clear, then copies d0 to the memory at an offset from a0, then sets bit 0 of the memory at an offset from a0, then returns.
- `frag_move_bclr_rts`: Short code fragment that copies d0 to the memory at an offset from a0, then clears bit 0 of the memory at an offset from a0, then returns.
- `frag_move_btst_bne_bclr_bra`: Short code fragment that copies d0 to the memory at a0, then tests bit 8 of d0, then branches if the last result was not zero, then clears bit 2 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_move_btst_bne_bclr_rts`: Short code fragment that sets bit 2 of the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then tests bit 8 of d1, then branches if the last result was not zero, then clears bit 1 of the memory at an offset from a0, then returns.
- `frag_bset_rts`: Short code fragment that sets bit 1 of the memory at an offset from a0, then returns.
- `update_game_counters`: Adjusts multiple global variables based on a counter loaded from memory, performs arithmetic operations on graphics-related values, and modifies data in a table through pointer references.
- `update_graphics_counters`: Updates multiple graphics-related counters and performs arithmetic operations on them, including decrementing values in global variables and setting specific register values based on conditional checks.
- `load_and_store_values`: Loads a word value from a table, swaps its byte order, and stores the resulting long word to multiple global variables.
- `configure_blitter_operations`: Sets up blitter registers for graphics operations by calculating and loading values into multiple hardware control registers, including BLTAPTH, BLTDPTH, BLTSIZE, and others.
- `process_collision_detection`: Processes collision detection logic by loading coordinates from memory, performing arithmetic calculations on position values, and calling a function through a jump table when specific conditions are met.
- `check_collision`: Processes object collision detection by iterating through pairs of game entities, comparing their bounding boxes, and updating collision state flags when overlaps occur.
- `frag_movea_move_clr_adda_dbra_rts`: Short code fragment that copies an address to a0, then copies 63 to d0, then clears the memory at a0 (advancing a0) (5 times in a row), then adds 20 to a0, then loops back while counting down d0, then returns.
- `process_game_state_changes`: Checks various game state conditions and updates global variables accordingly, while also handling memory synchronization and calling other routines to process state changes when certain conditions are met.
- `update_collision_flags`: Sets bits in a global variable and iterates through a table of structures, checking conditions and updating values based on the iteration results.
- `frag_bset_move_add_addi_bsr_bra`: Short code fragment that sets bit 0 of a fixed memory address, then copies d1 to a fixed memory address, then adds d1 to d1 (2 times in a row), then adds an address to d1, then copies d1 to d0, then calls another routine, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_move_bsr_lea_rts`: Short code fragment that tests d0, then branches if the last result was zero, then copies 50876 to d0, then calls another routine, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies 3 to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a location in the code into a1, then copies 5 to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then returns.
- `frag_tst_beq_move_bsr_lea_bclr_rts`: Short code fragment that tests d0, then branches if the last result was zero, then copies 50928 to d0, then calls another routine, then branches if the last result was zero, then loads the address of a location in the code into a1, then clears bit 0 of the memory at an offset from a1, then returns.
- `frag_lea_bset_rts`: Short code fragment that loads the address of a location in the code into a1, then sets bit 0 of the memory at an offset from a1, then returns.
- `frag_tst_beq_move_bsr_lea_clr_rts`: Short code fragment that tests d0, then branches if the last result was zero, then copies 50966 to d0, then calls another routine, then branches if the last result was zero, then loads the address of a location in the code into a1, then clears the memory at an offset from a1, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a location in the code into a1, then copies 65535 to the memory at an offset from a1, then returns.
- `frag_lea_move_add_rts`: Short code fragment that loads the address of a location in the code into a1, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a1, then returns.
- `frag_lea_addq_rts_2`: Short code fragment that loads the address of a location in the code into a1, then adds 1 to the memory at an offset from a1, then returns.
- `check_conditions_loop`: Processes a loop that checks conditions against data in a table, decrementing a counter when conditions are met, and returns early if the counter becomes negative.
- `frag_moveq_movem_rts`: Short code fragment that loads 1 into d1, then restores saved registers from the stack, then returns.
- `frag_subq_bra`: Short code fragment that subtracts 1 from d2, then jumps to another point in the code.
- `setup_dma_registers`: Configures multiple DMA control registers in the custom hardware with specific values after checking a bit status register.
- `frag_move_swap_clr_lea_add_movea_rts`: Short code fragment that copies a0 to the stack, then swaps the halves of d7, then clears d7, then swaps the halves of d7, then loads the address of a location in the code into a0, then adds d7 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `save_registers_and_init_video`: Saves all general-purpose and address registers to the stack, sets the status register to enable interrupts, calls a routine to initialize video registers, writes a specific value to a hardware register, restores the status register, and then restores all saved registers before returning.
- `loop_until_marker_and_init_video`: Calls a routine multiple times in a loop until encountering a specific marker value in a table, waits for a condition to become true, writes a specific value to a hardware register, and then returns.
- `initialize_video_registers`: Saves all general-purpose and address registers to the stack, calls multiple initialization routines, sets specific hardware color and coprocessor registers to predefined values, then restores the saved registers before returning.
- `frag_bsr_clr_move_rts`: Short code fragment that calls another routine, then clears a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then copies 51056 to a fixed memory address, then calls another routine, then returns.
- `frag_movem_move_adda_dbra_rts`: Short code fragment that saves registers on the stack, then copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at an offset from a1 (3 times in a row), then adds 160 to a1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_moveq_move_add_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 209 to d1, then copies 368 to d2, then copies d0 to the memory at a0 (advancing a0), then adds d2 to d0, then loops back while counting down d1, then returns.
- `update_structure_fields`: Updates fields in a data structure by decrementing a byte value, copying data from one location to another, and modifying pointers based on conditions.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.w) and then falls through into the code that follows, with no return of its own.

### Crazy Sue Goes On (1992)(H. Jumpshoe).adf:Crazy_Sue_II#unpacked

- `initialize_game_state`: Initializes various game structures and hardware registers including interrupt and DMA control, clears multiple data fields, sets up copper list pointers, and configures color tables and input handling.
- `update_game_flag`: Checks a global variable and increments a pointer if conditions are met, then sets a color register to a specific value.
- `initialize_color_table`: Initializes a color table by writing specific word values to multiple memory locations, setting both high and low bytes of each entry.
- `fill_structure_with_values`: Populates a structure with calculated values by performing arithmetic operations on input registers and storing results at specific offsets.
- `frag_movem_subq_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `wait_for_vertical_sync`: Waits for vertical blanking intervals by polling a hardware register until specific values are detected, repeating a specified number of times.
- `initialize_blitter_2`: Configures multiple blitter hardware registers including address pointers, dimensions, and control settings with specific values, then sets a final register to enable blitter operations.
- `frag_move_movea_bsr_rts_2`: Short code fragment that copies a1 to the stack, then copies 1024 to a1, then calls another routine, then copies 1024 to a fixed memory address, then copies 1 to a fixed memory address, then copies the top of the stack to a1, then returns.
- `decode_bitstream`: Reads compressed data from a buffer using bit-level operations and stores decoded bytes into memory.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `rotate_data_bits`: Performs bit rotation operations on data values in a loop, shifting bits right through a carry flag and handling carry propagation, while also managing memory access and conditional branching based on the shifted values.
- `clear_structure_fields_2`: Clears specific fields in a structure array by setting bytes and words to zero, iterating through multiple entries with a fixed offset.
- `copy_data_blocks`: Copies data from multiple source locations to a destination buffer, performing memory transfers for long and word values in sequence.
- `clear_structure_data`: Clears specific memory locations in a data structure with various data sizes and then copies data from a table to another location.
- `frag_move_addq_cmpi_bne_rts_2`: Short code fragment that copies d0 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to d0, then compares the memory at a0 with 65535, then branches if the last result was not zero, then returns.
- `process_joystick_input`: Reads joystick input values from hardware registers, processes button states, and updates game input variables based on detected input patterns.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `update_counter_and_convert`: Updates a counter in a data structure by decrementing it with a loop, performs division operations, and converts the final values into character representations.
- `setup_audio_buffer`: Initializes audio buffer data by copying source addresses, processing sequential byte values, and setting up volume registers while clearing various audio channel states.
- `frag_moveq_movea_move_bclr_rts_2`: Short code fragment that loads 0 into d0, then copies an address to a0, then copies d0 to the memory at an offset from a0 (4 times in a row), then copies 15 to the memory at an offset from a0, then clears bit 1 of a fixed memory address, then returns.
- `update_sue_acceleration`: Updates Sue's acceleration and velocity values based on input parameters, clamping velocity to a maximum value and resetting acceleration when velocity exceeds the limit.
- `update_sue_velocity`: Loads a long value from offset 10 of a structure, adds it to another long value at offset 12, and compares the result with the constant sixty-four before setting a maximum limit.
- `update_sue_counter`: Increments a byte value at offset 8 of a structure, compares it with another byte at offset 4, and resets the counter to zero when the comparison fails.
- `update_sue_positions`: Updates Sue's position multiple times using a loop that processes different data pointers and compares values before storing results.
- `update_sue_position`: Processes Sue's movement based on state and input parameters, updating her position and handling boundary collisions.
- `frag_move_rts_10`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `calculate_sue_offset`: Divides a byte value by three using signed division, swaps the result to a word, and branches based on whether the result equals zero or two.
- `frag_moveq_move_andi_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code, then copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `handle_sue_movement`: Processes Sue's movement by calculating offsets, checking boundaries, and updating position values based on direction and constraints.
- `update_sprite_animation`: Manages sprite animation state by updating counters and handling conditional logic for different animation frames.
- `calculate_sue_velocity`: Computes velocity adjustments for Sue's movement using lookup tables and arithmetic operations based on directional data.
- `adjust_sue_acceleration`: Loads a byte from offset 3 of a structure, shifts it right by four bits, and adds the result to a word value at offset 18 of the same structure.
- `frag_move_rts_11`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `adjust_sue_speed`: Modifies Sue's speed by reading from a table, applying bit masking, and updating position values with conditional branching.
- `frag_move_rts_12`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `update_sprite_dma`: Configures audio DMA channels using buffer pointers from a table, updates sprite data for multiple channels, and manages sprite animation frame counters.
- `update_sprite_data`: Processes sprite animation parameters from a table, updates position and velocity values, handles collision detection with screen boundaries, and manages various sprite state flags including fire button status, timer counts, and input handling.
- `update_position_coordinates`: Updates position coordinates by adding calculated values to d0 and d1, then performs two subroutine calls with modified coordinates, and restores saved registers before returning.
- `frag_lsr_bcc_move_bset_rts_bclr`: Short code fragment that shifts d0 right by 1, then branches if the carry flag is clear, then copies d0 to the memory at an offset from a0, then sets bit 0 of the memory at an offset from a0, then returns, then copies d0 to the memory at an offset from a0, then clears bit 0 of the memory at an offset from a0, then returns.
- `update_flags_and_bytes`: Stores a byte from register d0 at the address in a0, updates bits 2 and 1 of the byte at offset 3 from a0 based on bit 8 of d0, stores a byte from register d1 at offset 2 from a0, and then updates bits 2 and 1 of the byte at offset 3 from a0 based on bit 8 of d1.
- `update_scroll_offsets`: Adjusts horizontal and vertical scroll offsets based on a counter value, updates related global variables, and modifies coordinates in a data structure.
- `load_and_process_data`: Loads word values from a table, processes them through a series of arithmetic operations, and stores the results into multiple memory locations including global variables and a specific memory address.
- `configure_blitter_operations_2`: Sets up blitter registers with specific values for graphics operations, configures bitplane pointers and dimensions, and performs multiple blitter operations by calling another routine to wait for completion before proceeding.
- `perform_collision_check`: Checks for collisions between game objects by comparing coordinates and performing arithmetic operations on position values, then calls a function if collision conditions are met.
- `check_collision_2`: Examines object pairs for collision by comparing their bounding coordinates and updates collision flags accordingly, potentially invoking a callback routine when a collision occurs.
- `frag_movea_move_clr_adda_dbra_rts_2`: Short code fragment that copies an address to a0, then copies 63 to d0, then clears the memory at a0 (advancing a0) (5 times in a row), then adds 20 to a0, then loops back while counting down d0, then returns.
- `process_game_data_blocks`: Processes multiple data blocks by copying values between memory locations, updating counters, and handling conditional operations based on comparison results.
- `check_sue_status`: Tests bits in memory locations at fixed addresses, clears specific bits, and performs conditional jumps based on the results of bit testing operations.
- `frag_bset_move_add_addi_bsr_bra_2`: Short code fragment that sets bit 0 of a fixed memory address, then copies d1 to a fixed memory address, then adds d1 to d1 (2 times in a row), then adds an address to d1, then copies d1 to d0, then calls initialize_hardware_registers, then jumps to another point in the code.
- `clear_sue_flags`: Compares a word value at a fixed memory address with one, and clears specific flags in memory locations when the condition is met.
- `initialize_sue_data`: Checks a word value at a fixed memory address for zero, loads index values from tables, and calls another routine to process data blocks using calculated addresses.
- `initialize_data_blocks`: Sets up data block pointers, performs bit operations on memory locations, and clears specific memory areas before proceeding.
- `manage_sue_timer`: Decrements a word value at a fixed memory address, sets it to four when it becomes negative, and performs conditional jumps based on comparison with the constant seven.
- `process_movement_indices`: Compares a word value at a fixed memory address with the constant three, and performs bit testing and conditional operations on data blocks based on index values.
- `process_data_indices`: Calculates indices using division and multiplication operations, then uses these to access arrays and perform conditional operations.
- `frag_bsr_moveq_move_add_addi_rts`: Short code fragment that calls copy_data_blocks_2, then loads 0 into d0, then copies a location in the code to d0, then adds d0 to d0 (2 times in a row), then adds an address to d0, then calls initialize_hardware_registers, then returns.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_move_bsr_lea_rts_2`: Short code fragment that tests d0, then branches if the last result was zero, then copies 50876 to d0, then calls check_conditions, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies 3 to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then returns.
- `frag_lea_move_rts_5`: Short code fragment that loads the address of a location in the code into a1, then copies 5 to the memory at an offset from a1, then copies 2 to the memory at an offset from a1, then returns.
- `frag_tst_beq_move_bsr_lea_bclr_rts_2`: Short code fragment that tests d0, then branches if the last result was zero, then copies 50928 to d0, then calls check_conditions, then branches if the last result was zero, then loads the address of a location in the code into a1, then clears bit 0 of the memory at an offset from a1, then returns.
- `frag_lea_bset_rts_2`: Short code fragment that loads the address of a location in the code into a1, then sets bit 0 of the memory at an offset from a1, then returns.
- `frag_tst_beq_move_bsr_lea_clr_rts_2`: Short code fragment that tests d0, then branches if the last result was zero, then copies 50966 to d0, then calls check_conditions, then branches if the last result was zero, then loads the address of a location in the code into a1, then clears the memory at an offset from a1, then returns.
- `frag_lea_move_rts_6`: Short code fragment that loads the address of a location in the code into a1, then copies 65535 to the memory at an offset from a1, then returns.
- `frag_lea_move_add_rts_2`: Short code fragment that loads the address of a location in the code into a1, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a1, then returns.
- `frag_lea_addq_rts_3`: Short code fragment that loads the address of a location in the code into a1, then adds 1 to the memory at an offset from a1, then returns.
- `check_conditions`: Tests a bit in a global variable and compares a value from memory, then decrements a counter if the condition is met.
- `initialize_hardware_registers`: Sets up multiple hardware registers including blitter configurations, copper list pointers, and color table entries by writing specific values to memory locations.
- `frag_move_swap_clr_lea_add_movea_rts_2`: Short code fragment that copies a0 to the stack, then swaps the halves of d7, then clears d7, then swaps the halves of d7, then loads the address of a location in the code into a0, then adds d7 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `initialize_and_process_game_state`: Initializes color and copper settings, decodes data blocks into memory, updates counters, and processes game state information based on system conditions.
- `setup_display_system`: Initializes display hardware by setting up copper lists, configuring audio buffers, and managing system registers for video output.
- `update_copper_list`: Saves processor registers to stack, modifies system status registers, updates copper list pointers in hardware registers, and restores saved registers before returning.
- `setup_copper_list`: Initializes copper list pointers and configures hardware registers by writing specific values to memory locations, then sets up color table entries and returns.
- `initialize_color_and_copper`: Initializes color table entries by writing specific values to memory locations, sets up copper list pointers, and configures hardware registers for display control.
- `frag_bsr_clr_move_rts_2`: Short code fragment that calls another routine, then clears a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address, then copies 51056 to a fixed memory address, then calls another routine, then returns.
- `copy_data_blocks_2`: Copies data from one memory location to another in chunks, with a fixed offset between each copy operation.
- `frag_movem_move_clr_adda_dbra_rts`: Short code fragment that saves registers on the stack, then copies 15 to d0, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then adds 160 to a0, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `decode_and_store`: Decodes a sequence of characters by treating them as decimal digits, uses the values to index into a large table, and stores multiple bytes from that table at increasing offsets in another memory area.
- `decode_and_copy`: Decodes character data by converting digits to offsets, then copies specific bytes from a large table to a destination buffer at fixed intervals, advancing both source and destination pointers as it processes each character.
- `update_tile_mask`: Processes a sequence of numeric characters to update tile mask data at varying offsets, clearing and setting bits based on lookup table values.
- `update_and_decode_loop`: Performs a loop of ten iterations to update counters and decode character sequences, storing results at calculated memory addresses.
- `bubble_sort_structure`: Performs a bubble sort on a structure array, comparing long values at specific offsets and swapping corresponding elements in multiple fields until no swaps occur.
- `update_text_buffer`: Updates a text buffer by processing character sequences, performing operations on buffer contents based on comparison results, and handling various character modifications before returning.
- `calculate_collision_delta`: Performs arithmetic operations on coordinate values from memory locations, compares results with thresholds, and stores computed differences into a global variable based on conditional logic.
- `animation_state_machine`: Manages animation state transitions based on bit flags, timer values, and comparison results, updating pointers and setting values in a structure while handling different conditional branches.
- `process_sprite_animation`: Processes sprite animation data by updating coordinates, handling frame transitions, and managing animation state in global variables.
- `frag_move_lea_bset_clr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then sets bit 6 of the memory at an offset from a0, then copies 65535 to a fixed memory address, then clears a fixed memory address, then copies the top of the stack to a0, then returns.
- `copy_multiple_blocks`: Copies data blocks from multiple source locations to destination locations using byte-by-byte transfers with decrementing counters for three separate memory regions.
- `copy_and_update_data`: Copies data between memory locations using byte-by-byte operations, updates various counter and position values, and calls other routines to handle game state changes.
- `manage_game_state`: Updates game state variables including scroll offsets, counter values, and memory locations while handling conditional logic based on comparison results.
- `wait_for_vblank`: Waits for vertical blank by polling a hardware register until it reaches a specific value, then performs multiple operations including storing values from a pointer and calling other routines.
