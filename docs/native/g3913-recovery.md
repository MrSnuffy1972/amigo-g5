# Game 3913 (HeavyMetalHeroes v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03913). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1849340 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 41 of 41 units identical (bytes and relocations), 209 raw-word lines |
| Functions named and described | pass, 274 of 274 named (0 author symbols), 274 of 274 described (115 by rule, 145 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4208 of 4210 (99.95%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5399 of 5399 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 162907 |
| code | 21940 |
| data | 1651777 |
| padding | 9132 |
| unused | 3584 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 143 | 13 |
| logged disk load from Disk.1 | 1 | 225 | 16 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 303 | 20 |
| logged disk load from Disk.1 | 1 | 339 | 30 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 228 | 7 |
| logged disk load from Disk.1 | 1 | 980 | 35 |
| logged disk load from Disk.1 | 1 | 1359 | 39 |
| logged disk load from Disk.1 | 1 | 877 | 33 |
| logged disk load from Disk.1 | 1 | 626 | 27 |
| logged disk load from Disk.1 | 1 | 328 | 18 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 199 | 10 |
| logged disk load from Disk.1 | 1 | 203 | 7 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 18 |

## Cases handled

- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: raw disk image (819200 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0.hdf: hard-disk image (AmigaDOS OFS, 1984 blocks): its filesystem parses and all 5 files in it are byte-identical to the extracted tree HeavyMetalHeroes_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 38 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: 38 logged loads cover 190464 bytes of the image
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 8-12 (bytes 2048-3328) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.17)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 1940-1959 (bytes 496640-501760) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.20)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 2300-2319 (bytes 588800-593920) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.75)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 2460-2479 (bytes 629760-634880) outside the filesystem hold data, not code (opcode density 0.006, entropy 5.43)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 2500-2519 (bytes 640000-645120) outside the filesystem hold data, not code (opcode density 0.030, entropy 7.00)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 2620-2639 (bytes 670720-675840) outside the filesystem hold data, not code (opcode density 0.026, entropy 7.19)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 2660-2679 (bytes 680960-686080) outside the filesystem hold data, not code (opcode density 0.024, entropy 7.20)
- HeavyMetalHeroes_v1.0/HeavyMetalHeroes_v1.0_hdf/HeavyMetalHeroes/Disk.1: chunks 3184-3199 (bytes 815104-819200) outside the filesystem hold data, not code (opcode density 0.000, entropy -0.00)
- 34 packed track region(s), 589056 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `update_system_and_copy_graphics`: Updates system parameters by calling a routine with a pointer from a register, then populates two interrupt vectors with specific addresses and calls a routine to perform memory operations.
- `update_system_parameters`: Writes several longwords and a byte to specific memory locations, updates a global variable based on a comparison of a value in d0, and calls three different routines before jumping to an address stored at offset 1800.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step (2 times in a row), then jumps to another point in the code.
- `loop_and_call_routine`: Calculates a value based on a byte from a table and a register, then enters a loop that calls another routine while incrementing a value in d0 and a pointer in a0.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_pea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then jumps to another point in the code.
- `frag_move_addq_rts`: Short code fragment that copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_movem_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `call_function_via_pointer`: Sets up d1 with the value 270 and calls a routine using a pointer from a table.
- `call_function_with_offset`: Sets up d1 with the value 270 and calls a routine using a pointer from a table with a different offset.
- `patch_memory_range`: Compares a value at a memory address with a constant and, if they match, writes a new value to a range of memory starting at 1800.
- `frag_nop_dbra_rts`: Short code fragment that pauses for one no-operation step, then loops back while counting down d0, then returns.

### logged disk load from Disk.1

- `initialize_cia_hardware_registers`: Loads a chip pattern into d5, reads two 16-bit values from global variables to compute a bitmask in d3, and writes it to the CIA PRA register.
- `frag_move_rts_4`: Short code fragment that copies 255 to the memory at an offset from a4, then copies 191 to the memory at an offset from a4, then copies 223 to the memory at an offset from a4, then copies 239 to the memory at an offset from a4, then copies 247 to the memory at an offset from a4, then copies 255 to the memory at an offset from a4, then returns.
- `frag_btst_beq_moveq_bsr_bra_2`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `calculate_signed_difference_delta`: Copies a value from d0 to d6 and subtracts a global variable stored at an absolute address.
- `frag_move_ori_bra_2`: Short code fragment that copies a fixed memory address to d1, then merges 128 into d1, then jumps to another point in the code.
- `pulse_cia_port_reset_line`: Reads the current state of the CIA PRA, sets bits 7 and 1 to generate a specific control pattern, and writes it to the port.
- `process_data_block_loop`: Masks d0 and d1 to 16 bits, then loops d1 times: each iteration calls another routine that may branch on a negative result, stores the value 2 into an absolute address in chip RAM, saves registers on the stack, calls two subroutines with early exit on negative status, increments d0 by 1, and repeats.
- `frag_movea_movem_subq_bmi_bne_st_bra`: Short code fragment that copies the top of the stack to a0, then restores saved registers from the stack, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then branches if the last result was not zero, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `configure_floppy_disk_controller`: Writes a sequence of specific configuration values to offsets within the structure pointed to by a5, likely setting up DMA and command registers.
- `frag_move_moveq_rts_2`: Short code fragment that copies 16384 to the memory at an offset from a5, then loads 255 into d4, then returns.
- `verify_chip_memory_checksum`: Checks for a specific signature at an absolute address and calls a subroutine to compute a checksum of a data block.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d4, then returns.
- `frag_lsr_move_subq_eor_dbra_and_rts`: Short code fragment that shifts d1 right by 2, then copies the memory at a0 (advancing a0) to d0, then subtracts 2 from d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d5, then returns.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d5, then masks d1 with d5, then adds d0 to d0, then merges d1 into d0, then returns.
- `unpack_nibble_data_pairs`: Iterates through a source buffer pointed to by a0, reading 32-bit words and masking them with a global value in d5.

### logged disk load from Disk.1

- `update_cia_port_and_wait`: Sets bits in a CIA register based on a value in a register, writes three bytes to the CIA port B, and then enters a loop that waits for bit 5 of CIA port A to be set while decrementing a counter.
- `write_port_sequence_clearing_bits`: Writes six port values in turn to the same byte register at a fixed offset, each with a different single bit cleared, and ends with all bits set.
- `frag_btst_beq_moveq_bsr_bra`: Short code fragment that tests bit 4 of the memory at an offset from a4, then branches if the last result was zero, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_tst_bpl_bsr_sub_beq_add_neg`: Short code fragment that copies d0 to d6, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine, then subtracts a fixed memory address from d6, then branches if the last result was zero, then adds d6 to a fixed memory address, then copies d6 to d0, then branches if the last result was not negative, then negates d0.
- `frag_move_ori_bra`: Short code fragment that copies a fixed memory address to d1, then merges 128 into d1, then jumps to another point in the code.
- `frag_move_ori_not_subq_bra`: Short code fragment that copies a fixed memory address to d1, then merges 130 into d1, then copies d1 to d2, then merges 1 into d2, then inverts d1, then inverts d2, then subtracts 1 from d0, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_mulu_dbra_rts`: Short code fragment that copies d1 to the memory at an offset from a4, then copies 520 to d3, then multiplies d4 by d4 (unsigned), then loops back while counting down d3, then loops back while counting down d0, then returns.
- `loop_and_update_field`: Executes a loop 255 times, multiplying d4 by itself and updating a word at offset 30 of a structure in a5 with a value from offset 30 of a5 masked with 2, then writes 16384 to offset 36 of a5 and clears d4 before returning.
- `frag_move_moveq_rts`: Short code fragment that copies 16384 to the memory at an offset from a5, then loads 255 into d4, then returns.
- `execute_complex_sequence`: Writes a value to a fixed memory location, calls another routine, and if a condition is met, enters a loop that performs a multiplication, calls several routines, and manipulates a global variable and a structure pointed to by a6.
- `frag_movem_subq_bmi_bne_st_bra`: Short code fragment that restores saved registers from the stack, then subtracts 1 from a fixed memory address, then branches if the last result was negative, then branches if the last result was not zero, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `check_status_bits`: Tests bit 3 and bit 5 of a byte at offset 1 of a structure in a4, and if both are clear, writes several values to offsets 36, 156, 32, 158, 158, and 217 of a structure in a5 before branching to another routine.
- `initialize_memory_patterns`: Fills a memory block starting at a specific address with a repeating pattern using a loop, writes a constant to an offset of a second address, performs arithmetic on bytes from two memory locations, and calls several other routines with various pointer and value arguments before returning.
- `xor_checksum_longword_run`: XORs a run of longwords starting at the input address into one accumulator, with the count taken from the high bits of a word argument.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine.
- `update_flag_bit_no_calls`: Clears bit seven of a byte at a pointer and sets it again when bit six is clear and bit zero of the preceding byte is clear.
- `process_masked_longword`: Combines a longword with a mask using exclusive or and addition, shifts the result, sets bit thirty-one, masks it back, ORs in the masked value, then clears bit thirty-one if bit zero of the preceding byte is set before storing the result through a0.
- `initialize_game_state`: Sets multiple game state variables to initial values including a counter, flags, and coordinates, then performs several conditional updates based on bit tests.

### logged disk load from Disk.1

- `frag_move_dbra_rts`: Short code fragment that copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_clr_dbra_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_clr_dbra_rts_3`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 7999 to d0, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `scale_and_distribute_data`: Runs a loop 16 times to double values from a source buffer and store them in a destination buffer, then runs nested loops to distribute values from a source buffer into four different offsets of a destination buffer pointed to by a1.
- `calculate_timer_and_set_cia`: Calculates a value by multiplying a word from a1 by 10000 and dividing by a global variable, then updates CIA registers with the result and waits for an interrupt bit to be set.
- `wait_while_byte_flag_set`: Spins while bit 6 of the byte at offset 2 from a5 is set, then returns.
- `configure_cia_registers`: Writes specific byte values to several CIA interrupt control and control registers, stores a word at offset 154 of a structure in a5, and updates two global variables with longword values before returning.
- `update_keyboard_status`: Reads a byte from the keyboard serial register, modifies it through bitwise operations, and stores the result at an offset from a table.
- `frag_move_btst_beq_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then tests bit 0 of d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then copies 8192 to the memory at an offset from a5, then copies the top of the stack to d0, then returns from the exception.
- `frag_movea_adda_lea_move_add_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then adds 10 to a0, then loads the address of a fixed memory address into a1, then copies 15 to d0, then copies the memory at a0 (advancing a0) to d1, then adds d1 to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `process_input_command_stream`: Initializes masks and reads a pointer from a global variable, then checks specific bits in the data structure.
- `zero_fill_buffer_block`: Loops d3 times, each iteration writing sixteen 16-bit zero words from d1 through the post-increment pointer in a1 to clear a block of memory.
- `frag_and_sub_move_asr_add_neg_jmp`: Short code fragment that masks d0 with d5, then subtracts d0 from d2, then copies d0 to d3, then shifts d3 right by d6, then masks d0 with d4, then adds d0 to d0, then negates d0, then jumps to another point in the code.
- `copy_word_block_buffers`: Loops d3 times, each iteration copying sixteen 16-bit words from the source buffer at a0 to the destination buffer at a1 using post-increment addressing.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_subq_bmi_move_dbra_rts`: Short code fragment that subtracts 1 from d2, then branches if the last result was negative, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d2, then returns.
- `clear_and_process_table`: If a global variable is non-zero, it clears 999 blocks of 8 bytes each starting from that variable.
- `xor_shifted_rows_into_plane`: Walks a grid of 16-bit source words, shifting each non-zero word by a bit count and XOR-ing its two 16-bit halves into destination words.
- `frag_clr_move_addq_add_tst_beq_rts`: Short code fragment that clears a fixed memory address, then copies d0 to the stack, then adds 1 to a fixed memory address, then copies a fixed memory address to d0, then adds d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `frag_move_ori_tst_beq_rts`: Short code fragment that copies the memory at a2 to the memory just below a1 (moving a1 down), then merges 120 into d0, then copies an indexed entry from a6 to the memory just below a2 (moving a2 down), then tests a fixed memory address, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_tst_beq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_move_movea_bsr_dbra_rts`: Short code fragment that copies 12210 to a fixed memory address, then copies a2 to a3, then copies 15 to d2, then calls another routine (3 times in a row), then loops back while counting down d2, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_movea_move_bsr_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a1, then copies a3 to a2, then copies 15 to d0, then copies the memory at a2 (advancing a2) to d1, then calls another routine (3 times in a row), then adds 2 to a1, then loops back while counting down d0, then returns.
- `compare_low_nibble_values`: Masks the lower 4 bits of two 16-bit values in d3 and d1 and compares them.
- `compare_high_nibble_values`: Masks bits 4 through 7 of two 16-bit values in d3 and d1 and compares them.
- `compare_byte_high_bits`: Masks bits 8 through 11 of two 16-bit values in d3 and d1 and compares them.

### logged disk load from Disk.1

- `xor_data_block`: Initializes a counter with 6768 and enters a loop that reads four 32-bit words from a table and performs an XOR operation on each with a value in d1, then decrements the counter.
- `frag_bsr_cmp_beq_move_jsr_clr_rts`: Short code fragment that calls another routine, then compares d1 with a fixed memory address, then branches if the last result was zero, then copies 4095 to a fixed memory address, then copies 4095 to the memory at an offset from a5, then calls another routine (2 times in a row), then clears a fixed memory address, then returns.
- `initialize_and_reorganize_data_structures`: Populates data tables through two distinct loops using varying offsets and counts, then enters a main loop that calls several routines and performs conditional checks on a global variable.
- `populate_and_copy_data_tables`: Performs three distinct nested loop operations to populate various offsets of a global structure with data from hardcoded tables, initializes a section of the global variable with a repeating pattern of four 16-bit values, and finally performs a large memory copy of the entire global variable to itself.
- `copy_structured_data`: Performs a nested loop to copy words from a source table to a destination structure, using offsets of 0, 8000, 16000, and 24000 relative to the destination pointer.
- `process_conditional_logic`: Calls another routine and performs a series of conditional checks and assignments to a global variable, potentially calling another routine multiple times before returning a byte value.
- `frag_move_ori_movea`: Short code fragment that copies d7 to d3, then merges 32 into the memory just below a0 (moving a0 down), then copies the memory just below a0 (moving a0 down) to d0 (2 times in a row), then copies d7 to a0, then copies d1 to a0, then copies a5 to a0, then copies d5 to a0, then copies the memory just below a0 (moving a0 down) to d0, then copies d3 to a0.

### logged disk load from Disk.1

- `frag_move_movea_add_adda_jmp`: Short code fragment that copies a fixed memory address to d0, then copies 32640 to a0, then adds d0 to d0 (2 times in a row), then adds d0 to a0, then copies the memory at a0 to a1, then jumps to the address in a1.
- `frag_move_addq_rts_2`: Short code fragment that copies 31722 to a fixed memory address, then copies an address to a fixed memory address, then copies 100 to a fixed memory address, then copies 20 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `frag_subq_bne_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `clear_memory_blocks`: Clears several 16-bit words at specific offsets from a pointer stored in a global variable using a loop that runs 20 times.
- `parse_data_stream_and_update_counters`: Calls frag_move_addq_rts_2 and parse_data_stream, then checks if a byte at a global variable is zero; if so, it writes three values to global memory, increments a counter, and returns, otherwise it performs several memory writes using registers and pointers.
- `frag_move_clr_rts`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_lea_move_clr_dbra_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 703 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies 32902 to a fixed memory address, then clears a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `check_and_call_routines`: Saves registers to the stack, calls two routines, tests two long values at specific memory locations, and if certain conditions are met, calls a third routine before restoring the registers and returning.
- `process_nested_buffer_masks`: Calls three routines, then enters a nested loop that performs bitwise AND operations between 16-bit words from a source table and a destination buffer, storing the results at specific offsets.
- `shift_and_update_buffer`: Shifts bits through a series of 16-bit words in a buffer using a loop, then conditionally copies a block of data from a calculated source address to a destination address.
- `rotate_bit_sequences`: Executes four separate loops that rotate bits through 16-bit words at different base addresses and performs bitwise OR operations on specific offsets.
- `execute_complex_loop_sequence`: Sets a global pointer, calls two routines, and performs a nested loop structure that calls various routines while updating a global variable and manipulating local 16-bit values.
- `frag_movea_move_clr_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 3679 to d0, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then adds 2 to a0, then loops back while counting down d0, then returns.
- `accumulate_returned_values_2`: Runs a loop five times, calling another routine in each iteration and subtracting the returned value from a register.
- `frag_move_subi_bsr_movea_dbra_rts`: Short code fragment that copies 9 to d1, then copies d1 to the stack, then copies the memory at a1 (advancing a1) to d0, then copies a1 to the stack, then subtracts 32 from d0, then calls another routine, then copies the top of the stack to a1, then copies the top of the stack to d1, then loops back while counting down d1, then returns.
- `process_data_buffers`: Loads a long value from a memory location into d0, sets a0 and a6 to specific addresses, writes a four-byte constant to a global variable, calls another routine, and clears the original memory location.
- `reorganize_data_stream_buffer`: Checks if a value in a register is non-zero, then iterates through a memory buffer to find a specific position.
- `initialize_data_structures`: Copies eight words from a memory location to a destination table, populates a subsequent table with a repeating pattern of values, and copies eight more words from another memory location.
- `frag_lea_moveq_move_dbra_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 7 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine, then copies 11796 to d0, then calls another routine, then returns.
- `process_buffer_and_copy`: Saves registers, increments a global variable, and if a specific bit pattern is met in a global variable, calls three routines and then enters a loop that copies 16-bit values from a table to a destination pointed to by a1.
- `update_obfuscated_value`: Performs a series of bitwise shifts, masks, and XOR operations on a 16-bit value from a global variable and stores the result back.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `calculate_address_offset`: Uses a byte from a global variable to calculate a destination address through multiplication and addition, then returns that address in a register.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subi.w) and then falls through into the code that follows, with no return of its own.
- `apply_iterative_bit_masks`: Calls one routine and enters a loop that performs bitwise AND and OR operations on bytes from a source to a destination buffer, then increments a global variable and conditionally calls another routine.
- `frag_bsr_move_addq_adda_dbra_cmpi_beq_r`: Short code fragment that calls another routine, then copies 9 to d0, then adds 1 to a1, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then adds 40 to a0, then loops back while counting down d0, then adds 1 to a fixed memory address, then compares a fixed memory address with 40, then branches if the last result was zero, then returns.
- `copy_interleaved_bytes`: Calculates a source address based on a global variable and a byte, then uses a loop to copy bytes into a destination structure at offsets 0, 8000, 16000, and 24000.
- `frag_move_addq_rts_3`: Short code fragment that copies 0 to a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `parse_data_stream`: Enters a loop that reads bytes from a buffer and, depending on the byte value, calls other routines or updates various registers and memory locations based on the byte content.
- `execute_multi_stage_bitmasks`: Calculates a destination address using a value from a global variable and a multiplier, then executes three different sequences of routine calls to apply bitwise operations to a buffer based on values from a table.
- `apply_bitwise_masks`: If a byte in d6 is non-zero, it runs a loop that applies bitwise AND and OR operations between a source buffer and a destination structure at various offsets.
- `apply_bitmask_to_buffer`: Calculates a source address based on an index and a base pointer, then enters a loop that performs bitwise AND and OR operations on specific word offsets within a destination buffer using data fetched from the source.
- `apply_bitmask_to_buffer_2`: Iterates seven times through a data table to perform bitwise AND and OR operations on specific word-sized offsets within a destination buffer pointed to by a6.
- `initialize_structure_and_loop`: Writes several 16-bit values to a structure pointed to by a6, updates a pointer and a 32-bit value in that structure using a global variable, and enters a loop that calls another routine repeatedly based on the value of a global variable.

### logged disk load from Disk.1

- `update_structured_bit_data`: Performs a series of routine calls to update a structure, then enters a loop that uses a value from a global variable to determine how many times to call another routine.
- `update_structure_values`: Calculates a 32-bit value from d6, stores it and a pointer from a6 into a structure at a5, and enters a loop that waits for a bit to be set in a byte at offset 2 of that structure before updating the values again.
- `frag_andi_mulu_addi_add_bra`: Short code fragment that masks d6 with 255, then multiplies d6 by 256 (unsigned), then adds an address to d6, then adds a1 to d6, then jumps to another point in the code.
- `copy_data_with_padding`: Copies 32-bit words from a source pointed to by a4 to a destination pointed to by a6, inserting a zero word after every word copied, and repeats this in a loop controlled by d4.
- `update_structure_with_constant`: Calculates a 32-bit value from d6, stores it and a pointer from a6 into a structure at a5 along with the constant 2050 at offset 56, and enters a loop that waits for a bit to be set in a byte at offset 2 of that structure before updating the values again.
- `calculate_and_call_buffer_offset`: Enters a loop that calculates a destination address by multiplying a byte from a source buffer by a constant, then calls a routine at that address.
- `process_bitstream_data`: Copies a sequence of words from a source to a destination, then performs a nested loop that processes the data by shifting bits and performing logical operations to transform the values in the destination buffer.
- `frag_movea_bsr_move_clr_adda_dbra_rts`: Short code fragment that copies 14922 to a0, then calls another routine, then copies 15188 to a0, then calls another routine, then copies 28788 to a0, then copies 47 to d0, then clears the memory at a0, then adds 40 to a0, then loops back while counting down d0, then returns.
- `frag_move_clr_bset_adda_dbra_rts`: Short code fragment that copies 18 to d0, then clears d1, then sets bit 13 of d1, then copies d1 to the memory at a0, then adds 12 to a0, then loops back while counting down d0, then returns.
- `recursively_update_global_state`: Decrements a global variable and calls itself recursively based on the resulting value and bitwise checks, then enters a loop that processes a table of data by checking specific byte values and updating memory via pointers.
- `update_entity_attributes`: Iterates through a table of structures, checking if a byte at offset 1 equals 1; if so, it calls another routine and then processes an entry by reading values from the structure, performing bitwise operations, and writing updated values into a different structure located via a table lookup.
- `iterate_table_entries`: Iterates through a table starting at 28788, checking if a byte at offset 1 of each entry is 2, and if so, calls another routine with values from that entry after shifting them right by 3 bits.
- `update_position_from_table`: Updates two 16-bit values at offsets 4 and 6 of a structure in a2 by either adding values from the structure itself or by calculating an offset into a table based on a byte at offset 30 and adding values from that table.
- `clear_value_on_range_check`: Checks if d1 is within a specific range and if d2 meets certain criteria relative to a global variable, and if these conditions are not met, clears a 16-bit word at the address in a2.
- `frag_tst_beq_movea_adda_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a0, then adds 6634 to a0, then copies a fixed memory address to a2, then adds 6674 to a2, then copies an address to a1, then copies a fixed memory address to d1, then copies an address to d4, then jumps to another point in the code.
- `apply_pattern_to_memory`: Checks a global variable, then enters a loop that reads 32-bit values from a source, applies a bitmask, and writes the resulting 16-bit halves to multiple specific offsets within two different memory structures.
- `process_global_state_logic`: Performs complex conditional arithmetic and bitwise checks on a global variable, calling other routines and a specific function based on the variable's value and bit patterns before returning a calculated short integer.
- `manipulate_global_state_and_recurse`: Modifies a global variable through a series of arithmetic operations, bitwise checks, and range clamping, while making multiple recursive calls to itself and calling another routine when certain conditions are met.
- `update_global_counter_and_address`: Compares a value in d3 against constants, and if it falls within a range, increments a global variable and calculates a new address using a multiplier and a base pointer.
- `iterate_and_process_table_entries`: Iterates through a table of structures using a loop of 48 elements, checking if a byte at offset 1 of each structure equals 2.
- `increment_and_dispatch_structure_data`: Increments a word at offset 2 of a structure, and if the value is not 11, it checks if a masked value in a register is less than 161 to potentially call another routine; otherwise, it clears the word at offset 0 and the longwords at offsets 4 and 8 of the structure before returning.
- `frag_move_ror_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then rotates d0 right by 8, then copies the memory at a0 (advancing a0) to d0, then rotates d0 right by 8, then copies the memory at a0 (advancing a0) to d0, then rotates d0 right by 8, then copies the memory at a0 (advancing a0) to d0, then returns.
- `frag_move_lsl_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, adda.l) and then falls through into the code that follows, with no return of its own.
- `populate_structure_and_call_handler`: Calculates an address based on a pointer from a system register and several input values, then populates a structure pointed to by a5 with various constants and pointers before calling a routine at a fixed address within a loop.
- `initialize_data_blocks`: Loops 16 times to clear specific offsets within a structure pointed to by a1 and copies a word from a pointer in a0 to an offset 12000 bytes ahead of a1.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (movea.l) and then falls through into the code that follows, with no return of its own.
- `apply_bitmask_to_buffer_3`: Calculates a destination pointer based on input registers and a global variable, then enters a loop that performs bitwise AND and OR operations on specific memory locations using values from a source table.
- `check_bitmask_overlap`: Calculates two source and destination pointers based on input values and loops fifteen times, checking if a bitwise AND between a value from the first source and a value from the second source (with bit 15 set) is non-zero.
- `apply_bitmask_to_table`: Calculates two source and destination pointers and loops fifteen times, performing bitwise AND operations between the bitwise NOT of values from the first source and specific offsets of the second source.
- `validate_and_update_data_structure`: Iterates through a data structure, comparing values against a table to perform bounds checking and conditional updates.
- `process_data_command_stream_loop`: Iterates through a data structure, performing bounds checks and conditional logic based on values in a table, then calls process_data_command_stream to update the structure or decrement a counter.
- `process_data_command_stream`: Reads a command byte from a register and performs conditional operations on a structure in a2, such as clearing a value, incrementing a counter at offset 6, or updating a byte at offset 13.
- `frag_move_andi_bne_rts`: Short code fragment that copies the memory at an offset from a0 to d3, then copies d3 to d2, then masks d3 with 56, then copies the memory at an offset from a0 to d4, then masks d4 with 240, then branches if the last result was not zero, then returns.
- `update_structure_and_call`: Adds a value retrieved from a table at an offset determined by a byte in a structure to a value pointed to by a register, then sets bytes at offsets 1, 2, and 32 of that structure before calling another routine.
- `frag_move_movea_clr_adda_dbra_rts`: Short code fragment that copies 3 to d0, then copies 15420 to a1, then clears the memory at an offset from a1, then adds 10 to a1, then loops back while counting down d0, then returns.
- `frag_move_movea_bsr_adda_dbra_rts`: Short code fragment that copies 3 to d1, then copies 15420 to a1, then copies d1 to the stack, then copies a1 to the stack, then calls another routine, then copies the top of the stack to a1, then copies the top of the stack to d1, then adds 10 to a1, then loops back while counting down d1, then returns.
- `update_structure_bitmasks_via_loop`: Increments a word at offset 2 of a structure in a1 and, if the value is below a threshold, enters a loop that performs bitwise AND and OR operations to update specific offsets within a structure in a1 using data from a structure in a0.
- `update_entity_state_and_attributes`: Checks a status value within a structure pointed to by a2 and executes different logic branches based on that value, including updating byte values at specific offsets, incrementing a 16-bit field by 5 or 500, and calling another routine multiple times.

### logged disk load from Disk.1

- `dispatch_entity_command`: Reads a 16-bit value from offset 8 of a structure in a1 and performs a series of conditional branches based on its value.
- `modify_memory_via_pointer`: Calls another routine, stores the returned byte at offset 3 of a structure in a2, sets a 16-bit value at offset 8 of a structure in a1 to zero, and increments a byte at the start of the structure in a2 by 250.
- `process_table_entries`: Iterates through a table, checking for a specific byte value and performing various memory writes and pointer updates if the value is found.
- `check_status_and_call`: Checks if bits 0, 1, and 7 of a global variable are clear, and if so, performs several memory writes and calls another routine if a value at a specific address has bit 13 clear and is non-zero.
- `filter_and_call_routine`: Loops through a table of 18 words, calling another routine if specific bits are not set and the lower bits are less than 209.
- `filter_status_bits`: Checks if bits 0, 1, and 7 of a global variable are clear, and if so, calls another routine.
- `filter_and_call_routine_alt`: Loops through a table of 18 words, calling another routine if bit 14 is set, bit 13 is clear, and the lower bits are less than 205.
- `update_structure_fields`: Checks bit 7 of a byte at an offset, performs conditional writes to a structure, and decrements two 16-bit values in a table, setting a bit if they fall below zero.
- `update_structure_fields_alt`: Checks bit 15 of a word, performs conditional writes to a structure, and decrements two 16-bit values at an offset from a pointer, setting a bit if they fall below zero.
- `execute_recursive_data_sequence`: Calls another routine, executes a specific routine three times, calls another routine twice, and then performs a series of writes to a global variable.
- `update_global_variables`: Updates multiple global variables with specific constant values and stores bytes from registers into memory locations relative to pointers, then calls a routine that calculates and writes a buffer offset.
- `frag_bsr_move_movea_jmp`: Short code fragment that calls execute_sequential_subroutines_2, then copies 24552 to a fixed memory address, then copies 67538 to a fixed memory address, then copies 67762 to a fixed memory address, then copies 68406 to a fixed memory address, then copies 16204 to a fixed memory address, then copies 67522 to a0, then calls another routine, then copies 14856 to a2, then jumps to another point in the code.
- `execute_sequential_subroutines_2`: Calls three different routines in sequence, then calls itself twice, and finally calls another routine before returning.
- `swap_and_store_words`: Loops 2047 times, reading two 32-bit words from a location, swapping their high and low words, and writing the results back to the same location.
- `transform_table_data`: Performs a bitwise NOT on two 16-bit values at a memory location, then rearranges and stores several 16-bit and 32-bit values from that location into a new order using swaps and pointer increments within a loop that runs 219 times.
- `execute_sequential_subroutines`: Calls three different routines in sequence, then calls itself twice, and finally calls another routine before returning.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then copies a fixed memory address to a fixed memory address, then calls another routine (2 times in a row), then returns.
- `update_global_counter`: Adds 682 to a global variable, calls another routine, adds 682 to the same global variable again, calls another routine, and finally restores the global variable to its original value before returning.
- `frag_movea_bsr`: Short code fragment that copies 14914 to a2, then copies 14648 to a3, then calls another routine, then copies 15180 to a2.
- `process_pixel_data`: Uses two nested loops to read values from two source tables, performs bitwise operations to extract and shift bits, and writes the resulting values into a destination table at specific offsets.
- `toggle_global_value`: Loads a value into d0, sets two global variables to 1 and 29 respectively, calls another routine, sets the second global variable to 3, decrements a 32-bit value at offset 7774 by 40, calls another routine, and then increments that same value by 40.
- `frag_clr_cmp_bgt_sub_addq_bra_move_rts`: Short code fragment that clears d5, then compares d1 with d0, then branches if the comparison was greater, then subtracts d1 from d0, then adds 1 to d5, then jumps to another point in the code, then clears d0, then copies d5 to d0, then returns.
- `frag_move_bra`: Short code fragment that copies 16 to d6, then jumps to another point in the code.
- `accumulate_returned_values`: Runs a loop five times, calling another routine and then another routine, and uses the results to decrement a value in a register through a loop.
- `scan_string_for_underscore`: Loops through a string starting at offset 15562, decrementing a counter from 70 each iteration, and returns the high byte of a value combined with a byte from the string if an underscore is encountered or the string ends.
- `update_status_flags`: Calls another routine, copies a byte from one location to another, and then sets various bits in a destination byte based on the contents of several different memory locations.
- `frag_addq_subq_move_tst_beq_lea_jsr_rts`: Short code fragment that adds 1 to a fixed memory address, then subtracts 1 from a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_movem_bsr_bra`: Short code fragment that saves registers on the stack, then calls another routine (2 times in a row), then restores saved registers from the stack, then jumps to another point in the code.
- `traverse_table_index`: Checks a global variable and, if it is between 0 and 5, loads a new value from a table using the current value as an index multiplied by 4, decrements the global variable, and returns.
- `decrement_and_wrap_counters`: Decrements a 16-bit counter in a global variable and wraps it using a bitmask of 31; if the result is not zero, it increments another global variable.
- `iterate_and_call_data_handlers`: Reads a 16-bit value from a global variable and uses it as a loop count to call another routine, or if the value is negative, negates it and uses it as a loop count to call a different routine.
- `update_counters_and_process_data_list`: Increments and wraps two 16-bit counters in global variables using a bitmask, decrements two other global counters, and if a condition is met, iterates through a table of data to update a buffer using values read from the table.
- `clear_global_variable`: Stores the value from a register into a global variable and then sets that global variable to zero.

### logged disk load from Disk.1

- `frag_beq_clr_adda_dbra_move_jmp`: Short code fragment that branches if the last result was zero, then clears the memory at an offset from a0, then adds 40 to a0, then loops back while counting down d0, then copies 1872 to d0, then jumps to another point in the code.
- `frag_movea_tst_beq_rts`: Short code fragment that copies a fixed memory address to a0, then tests the memory at a0, then branches if the last result was zero, then returns.
- `parse_command_and_update_table`: Parses a command byte in d0 to extract parameters from a pointer in a0, then iterates through a table to update structure members with values derived from the command data.
- `frag_move_subq_cmp_blt_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then compares d0 with 65532, then branches if the comparison was less, then copies d0 to a fixed memory address, then returns.
- `frag_move_addq_cmp_bgt_rts`: Short code fragment that copies a fixed memory address to d0, then adds 2 to d0, then compares d0 with 4, then branches if the comparison was greater, then copies d0 to a fixed memory address, then returns.
- `frag_move_addq_cmp_bgt_rts_2`: Short code fragment that copies a fixed memory address to d0, then adds 3 to d0, then compares d0 with 6, then branches if the comparison was greater, then copies d0 to a fixed memory address, then returns.
- `frag_move_subq_cmp_blt_rts_2`: Short code fragment that copies a fixed memory address to d0, then subtracts 3 from d0, then compares d0 with 65530, then branches if the comparison was less, then copies d0 to a fixed memory address, then returns.
- `frag_move_subq_cmp_blt_rts_3`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then compares d0 with 65532, then branches if the comparison was less, then copies d0 to a fixed memory address, then returns.
- `frag_move_addq_cmp_bgt_rts_3`: Short code fragment that copies a fixed memory address to d0, then adds 2 to d0, then compares d0 with 4, then branches if the comparison was greater, then copies d0 to a fixed memory address, then returns.
- `frag_move_addq_cmp_bgt_rts_4`: Short code fragment that copies a fixed memory address to d0, then adds 3 to d0, then compares d0 with 6, then branches if the comparison was greater, then copies d0 to a fixed memory address, then returns.
- `frag_move_subq_cmp_blt_rts_4`: Short code fragment that copies a fixed memory address to d0, then subtracts 3 from d0, then compares d0 with 65530, then branches if the comparison was less, then copies d0 to a fixed memory address, then returns.
- `frag_movea_jsr_move_addi_rts`: Short code fragment that copies 7490 to a0, then calls another routine, then copies a fixed memory address to d0, then adds 2568 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_movea_jmp`: Short code fragment that copies 33550 to a0, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies the status register to a fixed memory address, then copies 9984 to the status register, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to the status register, then returns.
- `update_global_state_and_execute`: Sets a global variable to zero, calls several subroutines, and performs a series of conditional checks where it repeatedly calls other routines and updates a global variable with a sequence of values.
- `process_memory_buffer_and_copy_data`: Performs complex conditional logic involving recursive calls and global variable updates, including filling a memory block with a constant value and copying data between memory locations.
- `clamp_and_dispatch_subroutines_2`: Sums two 16-bit values from global memory, clamps the result between 0 and 203, and stores the clamped value back into one of the source locations.
- `clamp_and_dispatch_subroutines`: Clamps the sum of two global variables between 30 and 136, then uses bits 0 through 3 of a byte from a global variable to conditionally call four different subroutines.
- `clamp_and_update_counter`: Adds a value from a global variable to another global variable, clamps the result between zero and 203, and updates the second global variable with this clamped value.
- `manage_recursive_counter_and_memory_fill`: Decrements or increments a global variable through recursive calls and conditional logic, and performs a loop to fill a memory block with a constant value before copying it to another location.
- `copy_long_word_list`: Runs a loop 15 times that reads two long words from a source list and writes each word to both a destination address and an offset of 32768.
- `copy_memory_blocks`: Performs a nested loop that calls another routine to copy data from one memory location to another, incrementing the source pointer by two and the destination pointer by 478 after each inner loop completion.
- `duplicate_long_words`: Runs a loop 15 times that reads two long words from a source list and writes each word to both a destination address and an offset of 32768 bytes before that destination address.
- `frag_move_addq_adda_dbra_rts`: Short code fragment that copies 15 to d0, then adds 2 to a0, then copies the memory at a0 (advancing a0) to d2, then copies d2 to the memory at a1 (advancing a1), then copies the memory at a0 (advancing a0) to d2, then copies d2 to the memory at a1 (advancing a1), then adds 152 to a1, then loops back while counting down d0, then returns.
- `frag_addq_move_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 0 to the memory at an offset from a5 (4 times in a row), then copies 15 to the memory at an offset from a5, then returns.

### logged disk load from Disk.1

- `frag_move_lea_addi_dbra_rts`: Short code fragment that copies 0 to the memory at an offset from a5 (4 times in a row), then loads the address of a fixed memory address into a0, then copies 2591 to d0, then adds 128 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_moveq_lea_bsr_rts`: Short code fragment that loads 0 into d1, then loads the address of a fixed memory address into a6, then calls another routine, then loads 1 into d1, then loads the address of a fixed memory address into a6, then calls another routine, then returns.
- `dispatch_indexed_function_pointer`: Checks if a global 16-bit value is non-zero and matches a value in a table; if so, it clears the global value, updates a function pointer at offset 2 of the stack frame using an entry from a table, and calls that function.
- `update_structure_fields_2`: Checks a value in a global variable; if it is negative, it clears a field at offset 200 of a structure, sets a function pointer at offset 160, and updates several other fields; otherwise, it increments a value and updates a field at offset 166, potentially clearing several fields if a second global variable reaches zero.
- `update_global_counter_and_pointer`: Clears a register, checks a word at a memory location, and if it is not negative, adds 25 to a global variable, moves the updated value to an offset of a structure in a5, decrements a global variable by 2, and branches to another routine; otherwise, it moves the global variable to an offset of the structure in a5 and returns.
- `frag_move_clr_rts_2`: Short code fragment that copies 0 to the memory at an offset from a5, then copies 150 to a fixed memory address, then copies 64 to a fixed memory address, then copies 52602 to the memory at an offset from a5, then copies 8 to the memory at an offset from a5, then copies 64 to the memory at an offset from a5, then clears the memory at a6, then returns.
- `decrement_and_update_structure`: Decrements a 16-bit value in a global variable and, if the result is non-negative, updates several fields in a structure pointed to by a6 using values from other global variables; otherwise, it resets the global variable to zero and initializes the structure with specific constant values.
- `frag_move_tst_bmi_bne_cmpi_bge_addq_bra`: Short code fragment that copies the memory at a6 to d0, then tests d0, then branches if the last result was negative, then branches if the last result was not zero, then compares a fixed memory address with 128, then branches if the comparison was greater or equal, then adds 2 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 64 to a fixed memory address, then copies 1 to the memory at a6, then jumps to another point in the code.
- `decrement_and_pop_table_entry`: Decrements a counter in a global variable and increments two other global counters; if the decremented counter is positive, it copies a short value and three long/short values from a table into a structure pointed to by a5 and increments the table pointers, otherwise it writes several values to the structure and returns.
- `frag_move_clr_rts_3`: Short code fragment that copies 52252 to a fixed memory address (2 times in a row), then copies 50 to the memory at an offset from a5, then copies 40 to the memory at an offset from a5, then clears a fixed memory address, then copies 150 to a fixed memory address, then copies 200 to a fixed memory address, then clears the memory at a6, then returns.
- `update_entity_state_and_pointers`: If a global variable is negative, it initializes several global values and a structure at offset 180 of a5 with specific constants and function pointers, then clears the global variable.
- `update_indexed_table_entry`: Decrements a global counter and, if non-zero, updates a structure in a5 with values from a table using the counter as an index, incrementing the table pointers and decrementing two other global values with a bitmask.
- `update_structure_counters`: Increments two 16-bit values and decrements a third in a global structure, then copies these updated values and two 32-bit pointers into a structure pointed to by a5; if the third value reaches zero, it resets the structure values to specific constants and returns.
- `update_structure_fields_from_table`: Decrements a 16-bit value in a global variable and, if non-negative, copies several 16-bit and 32-bit values from a table into a structure pointed to by a5 at specific offsets.
- `update_fragment_coordinates`: Decrements a global 16-bit counter and, if non-negative, updates a structure in a5 with new 32-bit and 16-bit values from global variables and increments two global 16-bit values by 10; otherwise, it resets the structure and global variables to fixed values.
- `update_sprite_animation_state`: Decrements a counter in a global variable and, if non-zero, increments two index values, updates a structure in a5 with new frame offsets and pointers, and advances the pointer addresses and index values by fixed increments.
- `update_animation_frame_data`: If a global counter is negative, it initializes several values in a structure pointed to by a5 and resets the global counter; otherwise, it decrements a global countdown, increments two global counters, and updates a structure in a5 with new animation frame offsets, function pointers, and timing values derived from the global counters.

### logged disk load from Disk.1

- `process_and_reset_hardware`: Searches through a data block to find a specific byte value, then uses that value to calculate an address for a loop that clears 30 long words and stores the resulting pointers in a table; finally, it sets a bit in a hardware register, writes to several global variables, and clears four audio volume registers and several other memory locations.
- `frag_andi_subq_add_lea_move_clr_rts`: Short code fragment that masks d0 with 255, then subtracts 1 from d0, then adds d0 to d0, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a fixed memory address (2 times in a row), then copies a fixed memory address to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_global_and_hardware`: Increments a global variable and, if it is zero, enters a loop that performs several calls, decrements a counter, sets a bit in the DMA control register, and writes multiple 16-bit and 32-bit values to offsets of a structure pointed to by register a5.
- `calculate_table_index`: Loads a byte from a global variable, divides it by 3, and swaps the high and low bytes of the result.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_with_loop`: Asl shifts register d0 left by one, then enters a loop that uses d0 as an offset into a table to load a value into d2, compares it with a value from a memory location at offset 16 of a6, and either branches or continues the loop based on the comparison.
- `write_register_via_offset`: Stores a 16-bit value from register d2 into a memory location calculated by adding 6 to the sum of register a5 and the signed word in register d5, then returns.
- `update_dma_control_parameters`: Parses a data structure to update a DMA configuration table and writes to the DMACON register.

### logged disk load from Disk.1

- `update_pointers_and_counter`: Decrements a loop counter 300 times, writes four pairs of long and word values to offsets of a structure pointed to by a5, increments a global word by 16, and if that word reaches 1024, clears it and a global byte before performing a conditional update to another global byte.
- `frag_move_andi_clr_cmp_beq_bge_rts`: Short code fragment that copies the memory at a6 to d2, then masks d2 with 4095, then copies d2 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then clears the memory at an offset from a6, then compares d2 with d0, then branches if the last result was zero, then branches if the comparison was greater or equal, then copies 1 to the memory at an offset from a6, then returns.
- `modify_structure_field`: Clears a 16-bit value at offset 24 of a structure in a6 and returns.
- `update_structure_field_via_command`: Reads a command byte from offset 2 of a structure in a6 and performs different arithmetic or data movement operations on a 16-bit value at offset 16 based on that command.
- `dispatch_command_byte`: Reads a byte from an offset of two in a structure, masks the lower four bits, and executes different actions based on the result: it toggles a global byte, decrements and toggles a value into a global variable, writes a byte to a table at an offset of eight plus a register-indexed value, or clears and writes a masked byte to a global variable.
- `configure_hardware_and_copy`: Sets a value at offset 448 of a structure pointed to by a5, writes to hardware registers, and calls another routine with a pointer to a buffer in a0.
- `frag_move_bra_4`: Short code fragment that copies 1792 to the memory at an offset from a5, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `call_multiple_routines`: Calls four different routines and then performs conditional branches based on a global byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
