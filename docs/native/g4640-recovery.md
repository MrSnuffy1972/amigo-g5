# Game 4640 (paperboy (1989)(elite)[cr band][t +2 band]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04640). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907142 top-level bytes in 37 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 38 of 38 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 105 of 105 named (0 author symbols), 105 of 105 described (69 by rule, 36 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 336 of 336 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1358 of 1358 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 3980 |
| data | 3128 |
| padding | 962 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Paperboy (1989)(Elite)[cr Band][t +2 Band].adf:bootblock | 1 | 8 | 1 |
| logged disk load from Paperboy (1989)(Elite)[cr Band][t +2 Band].adf boot-block load | 1 | 99 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 522 | 40 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 59 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 74 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 33 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 20 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 55 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 23 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 52 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 10 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |

## Cases handled

- paperboy (1989)(elite)[cr band][t +2 band]/Paperboy (1989)(Elite)[cr Band][t +2 Band].adf: the boot block reads 29184 bytes from disk offset 421376 to an address (found statically); recovered as a unit
- runtime segment an address: 336 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- paperboy (1989)(elite)[cr band][t +2 band]/Paperboy (1989)(Elite)[cr Band][t +2 Band].adf: 1 logged loads cover 0 bytes of the image
- RAMSCAN: 35 confirmed routine segment(s) from the run-end RAM image, 4118 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_audio` (runtime segment an address): Sets up audio registers with predefined values, configures DMA and interrupt control registers, initializes a global variable, and performs a loop that updates memory locations until a condition is met. Kind: disk hardware check. Pass path: The routine initializes audio registers and sets up ADKCON, which suggests a disk drive synchronization or hardware verification check. The call to u2__sub_0180() and the loop that waits for a bit in the status register (likely related to d.

## Functions


### Paperboy (1989)(Elite)[cr Band][t +2 Band].adf:bootblock

- `frag_move_movea_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 29184 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then jumps to another point in the code.

### logged disk load from Paperboy (1989)(Elite)[cr Band][t +2 Band].adf boot-block load

- `shift_and_branch_2`: Performs a bitwise right shift operation on a value, stores the result in a global variable, and recursively calls itself while handling conditional branches.
- `shift_and_branch`: Performs bitwise right shift operations on a value, decrements a counter, and recursively calls itself while handling conditional branches based on comparison results.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_move_rts`: Short code fragment that copies an address to a5, then copies 15 to the memory at an offset from a5, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `initialize_audio_2`: Configures audio hardware registers by setting specific values, enables DMA channels and interrupts through control registers, and initializes a global variable.
- `initialize_audio`: Sets up audio registers with predefined values, configures DMA and interrupt control registers, initializes a global variable, and performs a loop that updates memory locations until a condition is met.
- `frag_move_rts`: Short code fragment that copies 32 to the memory at an offset from a0, then copies 15 to the memory at an offset from a0, then returns.
- `handle_interrupts`: Reads interrupt status registers and clears pending interrupts, then increments a counter and calls another routine when a specific bit is set.
- `frag_add_jmp`: Short code fragment that adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `update_game_objects`: Updates game object data structures by calculating memory addresses, setting object properties, clearing status flags, and managing object positioning based on input parameters.
- `process_input_buffer_2`: Processes input commands from a buffer, updates global variables based on command types, handles conditional logic, and manages status flags for input processing.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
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
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `process_input_command`: Reads commands from a buffer and updates global variables based on command types, including handling conditional logic and updating status flags.
- `frag_st_clr_move_bra`: Short code fragment that sets the memory at an offset from a5 to all ones, then clears d1, then copies the memory at a0 (advancing a0) to d1, then copies d1 to the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then jumps to another point in the code.
- `process_input_buffer`: Reads commands from a buffer and updates global variables based on command types, including handling conditional logic and updating status flags.
- `wait_fire_button_then_decompress`: Sets the background color from d6, waits for fire button 1 on port 1 to be released then pressed with a fixed delay loop between each wait, then decompresses RLE-encoded data into chip memory at address a fixed address using a bitstream that encodes literal bytes and run-length repeats.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fill_chip_memory_with_pointers`: Writes a long-word pointer to a table entry repeatedly into Chip RAM starting at address 8 for 127 iterations using a counted loop, then saves the old supervisor stack pointer, switches to stack address 128, pushes seven long values onto the new stack, and restores the original stack pointer.
- `frag_movea_move_moveq_rts`: Short code fragment that copies an address to a5, then copies an address to the memory at an offset from a5, then loads 254 into d0, then copies d0 to the memory at an offset from a5 (2 times in a row), then copies a location in the code to the memory at an offset from a5 (4 times in a row), then returns.
- `copy_display_data_to_buffers`: Reads destination pointers from a table via a3 and copies word pairs interleaved with zeros or other table data in three nested loops (seven iterations, three iterations, three long-word iterations) into each buffer, appending a sentinel value of negative two, repeating for four destination buffers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `populate_sprite_entry_table`: Iterates over an outer loop controlled by d4 and an inner loop of 22 iterations, reading word entries from a data table at base address a fixed address indexed via d5, looking up offsets in two lookup tables pointed to by a3 and a4, and writing sprite position and attribute fields (at offsets 80, 84, and 88) into a structure pointed to by a5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompose_number_into_bcd_digits`: Reads a 16-bit value from a global variable and decomposes it into four BCD digits (thousands, hundreds, tens, units) using successive unsigned divisions by 1000, 100, and 10.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_sprite_entries_into_buffer`: Repeatedly checks a signed counter at offset 72 of the structure pointed to by a5 for non-positivity, then stores five words (a0, a1, a2, a0, and d4) into that structure via a3.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_position_and_compute_score_delta`: Stores the value in a6 at offset 80 of the structure pointed to by a5 and d4 at offset 88, then advances a6 by d7.
- `queue_blt_transfers_with_modulo_2`: Writes two control words to a local buffer, reads an index from a global variable, computes a source pointer into chip memory at base a fixed address using a table lookup, then pops entries from a stack of BltPairs.
- `queue_blt_transfers_with_modulo`: Waits for the blt to be idle, sets BLTAMOD to minus one and BLTCON0 to a fixed address, then pops entries from a stack pointed to by a4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `queue_blt_transfers_from_table`: Waits for the blt to be idle, sets BLTAFWM to minus one, clears BLTDMOD, and writes BLTCON0 as a fixed address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_move_clr_rts`: Short code fragment that loads 255 into d0, then copies d0 to the memory at an offset from a5, then clears the memory at an offset from a5, then copies an address to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then copies a0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then returns.
- `queue_blit_from_indexed_table`: Reads a word from a local table, XORs it with 4, adds another word to get an index, and uses that to fetch a source address from the table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmp_beq_dbra_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a location in the code, then branches if the last result was zero, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_sprite_data_to_buffers`: Clears a word at a0, stores d6 at offset 130 of the structure in a5, then tests and conditionally sets the word at a0 to 1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_rte`: Small routine of 1 instruction that returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_rts`: Short code fragment that sets bit 6 of the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_bpl_tst_bmi_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 to d1, then copies d0 to the memory at a0, then branches if the last result was not negative, then tests d1, then branches if the last result was negative, then returns.
- `swap_adjacent_byte_flags`: Loads two consecutive bytes from a global location into d0 and d1, stores d0 back over the first byte.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_bitplane_display`: Clears a global flag at offset 68, sets a value at offset 64 and a counter at offset 100, then loops over a grid of 16 rows by 22 columns to compute bitplane addresses from two lookup tables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a location in the code to the memory at a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_entries_and_set_flags`: Loops over indices starting at 38 down to 0 in steps of 2.
- `frag_move_subq_bpl_rts`: Short code fragment that copies an indexed entry from a4 to an indexed entry from a1 (2 times in a row), then copies 1 to an indexed entry from a6, then subtracts 2 from d0, then branches if the last result was not negative, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_st_move_rts`: Short code fragment that loads the address of a location in the code into a0, then sets the memory at a0 to all ones, then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then returns.
- `append_record_to_list_buffer`: Reads two words from global variables, subtracts 4 from the first and adds 4 to the second.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `check_bounds_and_set_flag`: Sets d4 to 0, then tests a word at an indexed location in a3; if zero it returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmp_beq_bne_move_rts`: Short code fragment that compares d0 with 68, then branches if the last result was zero, then compares d0 with 70, then branches if the last result was not zero, then copies an address to an indexed entry from a3, then copies a location in the code to d4, then copies a location in the code to d6, then returns.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_movem_move_clr_rts`: Short code fragment that loads 0 into d0, then restores saved registers from the stack, then copies a location in the code to d6, then clears an indexed entry from a3, then returns.
- `increment_state_and_call_helper`: Saves a1 on the stack, loads a table address into a1, reads an index from a global variable into d4, and compares a word at that table offset to 2.
- `add_bcd_digits_from_pointer`: Loads a table address into a4, zeroes d0, then performs three BCD addition cycles reading bytes from below the pointer in a0 and adding them to consecutive words of a global BCD accumulator starting at offset 6511.
- `conditionally_add_bcd_pair`: Reads a global word and branches away if nonzero; otherwise loads a table address into a4, zeroes d0, and performs two BCD addition cycles adding bytes from below the pointer in a0 to a pair of global BCD accumulator words.
- `add_bcd_accumulators_in_place`: Loads two nearby table addresses into a1 and a2, zeroes d0, then performs three BCD addition cycles adding each byte from the first accumulator region to the corresponding byte of the second accumulator region.
- `add_bcd_pair_and_clear_byte`: Loads two table addresses into a1 and a2, zeroes d0, performs two BCD addition cycles between the two regions, then reloads a pointer to the first region and clears a long word at that address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `compute_aligned_offset_from_inputs`: Reads a global word and subtracts 4; if negative it masks d1 with 7, otherwise with 15, adds the result to d0, subtracts 8 or 16 respectively, aligns d0 down to a multiple of 8 or 16, increments by 1, sets the low nibble of d1, and stores either 121 or 91 into a global byte.
- `frag_moveq_and_add_subq_andi_addq_ori_m`: Short code fragment that loads 7 into d2, then masks d2 with d1, then adds d2 to d0, then subtracts 8 from d0, then masks d0 with 65528, then adds 1 to d0, then merges 7 into d1, then copies 91 to the memory at a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_add_rts`: Short code fragment that loads the address of a location in the code into a2, then copies 1 to an indexed entry from a2, then adds d1 to d1, then copies a location in the code to an indexed entry from a1, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a1, then loads the address of a location in the code into a2, then copies 1 to the memory at an offset from a2, then copies a location in the code to the memory at an offset from a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `lookup_bitplane_pixel_value`: Masks d1 with 15 and adds it to d0, computes a bit index from shifted and masked inputs, looks up a word offset from a table indexed by the row, reads a word from Chip RAM at address 61440 plus that offset, branches if negative, scales the value by four, then reads a word from Chip RAM at address 58624 plus the scaled index, shifts right by 6 and adds 1 to produce the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_rts_3`: Short code fragment that loads the address of a location in the code into a4, then copies d2 to the memory at a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmp_bne_lea_subq_move_rts`: Short code fragment that compares d0 with 3, then branches if the last result was not zero, then loads the address of a location in the code into a0, then subtracts 1 from the memory at a0, then copies 1 to an indexed entry from a1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scan_table_for_nonzero_entry`: Reads a global word into d0 and branches if zero; otherwise reads another global word, compares it to 40, and if greater than 40 starts at index 4 in a local table, looping downward by 2 while the entry is nonzero until a zero is found or the index goes negative.
- `frag_bsr_lea_subq_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then subtracts 1 from the memory at a0, then returns.
- `initialize_entry_from_globals`: Stores 1 as a word at the address in a0 plus offset d0, reads a global value doubled and used to index a table to fetch another word stored into a second table at offset d0, then writes two more global bytes into a third table indexed by d0 doubled, adding 28 to the first of those.
- `check_sprite_type_match`: Reads a global counter, divides it by four, and exits with d3 clear unless the result equals 91.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_adda_move_moveq_and_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds the memory at a0 to a1, then copies an address to d0, then loads 18 into d1, then masks the memory at a1 (advancing a1) with d0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_cmp_blt_bgt_lea_rts`: Short code fragment that copies d1 to the memory at a0, then copies a location in the code to d0, then compares d0 with 5, then branches if the comparison was less, then compares d0 with 14, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies 6 to the memory at a0, then returns.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_cmp_bne_clr_addq_rts`: Short code fragment that compares d3 with an indexed entry from a6, then branches if the last result was not zero, then clears an indexed entry from a6, then adds 6 to an indexed entry from a3, then returns.
