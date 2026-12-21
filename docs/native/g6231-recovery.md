# Game 6231 (future bike simulator (1990)(hitec software)[cr pdx][t +4 pdx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06231). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905760 top-level bytes in 27 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 21 of 21 units identical (bytes and relocations), 1238 raw-word lines |
| Functions named and described | pass, 251 of 251 named (0 author symbols), 251 of 251 described (85 by rule, 143 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2813 of 2813 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6947 of 6947 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 389196 |
| code | 27680 |
| data | 326378 |
| padding | 7882 |
| unused | 154624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:01 | 1 | 244 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:02 | 1 | 2 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:04 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:05 | 1 | 260 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:06 | 1 | 2 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:08 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:09 | 1 | 244 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:10 | 1 | 4 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:12 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:13 | 1 | 244 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:14 | 1 | 4 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:16 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:17 | 1 | 240 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:18 | 1 | 2 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:20 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro | 2 | 165 | 3 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:future_bike | 2 | 4259 | 205 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 233 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 247 | 9 |

## Cases handled

- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 134 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 228 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- future bike simulator (1990)(hitec software)[cr pdx][t +4 pdx]/Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro: emu (own depacker stub) stream found by ancient scan (22544 -> 65605 bytes) but only 1 of 16 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate, 1 jump target
- future bike simulator (1990)(hitec software)[cr pdx][t +4 pdx]/Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro

## Copy protection found

- none found

## Functions


### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:01

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:02

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:04

- `contains_non_executable_data`: This region is not valid executable code; it consists of raw data bytes that the disassembler misinterprets as repeated ori.b instructions writing to registers a3 and a4 and performing no-op ORs on data registers d0 through d7.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:05

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:06

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:08

- `or_immediate_to_pointers`: ORs the value 10 into bytes pointed to by a3 and a4 in repeated groups, then ORs zero into data registers d0 through d7 in descending order.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:09

- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:10

- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:12

- `or_immediate_to_pointers_2`: ORs the value 10 into bytes pointed to by a3 and a4 in repeated groups, then ORs zero into data registers d0 through d7 in descending order.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:13

- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:14

- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:16

- `or_immediate_into_memory_targets`: ORs the value 10 into a byte pointed to by a3 eight times, then into a byte pointed to by a4 eight times, and again into the a3-target eight times.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:17

- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:18

- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:20

- `or_immediate_into_memory_targets_2`: ORs the value 10 into a byte pointed to by a3 eight times, then into a byte pointed to by a4 eight times, and again into the a3-target eight times.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro

- `decode_run_length_bitstream`: Copies a block of bytes forward from a global source table into chip RAM, then decodes a run-length bitstream by repeatedly reading bits (calling a helper routine to refill when exhausted) and selecting offsets from the source table with constants 0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 14, 72, 136 and 272.
- `shift_and_copy_single_word`: Pops a long from the stack into d0, copies its low byte to d7, stores that word at the address in a5, sets bit 4 of the condition code register, rotates d0 right by one bit through the extend flag, and returns.
- `shift_count_and_copy_bytes`: Loops over a count in d1, shifting d0 right by one bit each iteration and calling another routine when the shifted value reaches zero.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:future_bike

- `frag_lea_movea_adda_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a2, then adds an address to a0, then loads the address of a fixed memory address into a1, then copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then compares a2 with a0, then branches if the last result was not zero, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_not_bra`: Short code fragment that inverts a fixed memory address, then jumps to another point in the code.
- `initialize_game_startup_state`: Raises the interrupt priority to level 7, then clears chip RAM from address 128 up to 96224 by writing zeros in a loop.
- `frag_move_not_add_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then inverts d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `compute_bitwise_global_values`: Reads two global words, applies rotate-right and arithmetic operations including subtraction of a hardware register value at chip memory offset 6, right-shift by 4, bitwise complement, XOR with another global word, and stores the results into two consecutive global variables; conditionally swaps d0 based on bit 4 of the first global word before returning.
- `initialize_blitter_registers_twice`: Sets up the custom chip blitter registers at chip memory base twice in succession: clears offset 66, writes 8 to offsets 100 and 102, stores an adjusted a0 pointer into offsets 80 and 84, writes 2304 to offset 64, and writes 15892 to offset 88; the second pass uses a pointer offset by 14976 from the first.
- `populate_coordinate_table_entries`: Writes coordinate data into a table of 8-byte entries using a loop controlled by d7; selects between two modes based on comparisons against global variables, writing either the input d0 incremented by 48 per entry or a fixed base value of 14304 incremented by 8000 per entry, storing each as two 16-bit halves at offsets 2 and 6 within each entry.
- `frag_movem_bsr_addq_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then adds 1 to a fixed memory address, then copies 16 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `frag_movem_bsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then copies 4 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `iterate_table_calling_subroutine`: Reads a pointer from a global table; if not negative-one, extracts a word from the pointed-to structure, then loops four times calling another routine with each nibble of that word while advancing through a second table of pointers; branches back to reload the pointer after completing the inner loop.
- `frag_lea_asl_adda_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a4, then shifts d0 left by 3, then adds d0 to a4, then copies 7 to d6, then copies the memory at a4 (advancing a4) to the memory at a3, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d6, then returns.
- `handle_keyboard_interrupt`: Checks CIAA interrupt request bit 3 for a keyboard event, reads and inverts the serial data register into a global variable, toggles bit 6 of the command register to latch data, restores the command register, disables CIA keyboard interrupts by clearing bit 7 of the control register then re-enabling it with bits 3 and 7 set, and writes 8 to the disk command register.
- `read_joystick_directions`: Reads the CIAA parallel register, extracts and cross-swaps bits from two joystick ports (bits 0/1 and 8/9) into a combined value in d1, then stores one into each of four consecutive global bytes starting at offset 5cb84 if the corresponding bit is set; finally reads bit 7 of the disk status register into a fifth global byte.
- `compute_and_fill_display_values`: Loops 16 times, decrementing a timer by a speed value and wrapping it with a reset to 30 when negative, then divides a scaled global by the timer plus one, adds 175, and stores the result as a byte pair into two parallel display buffers (clamping to 254/201 if over 253).
- `frag_move_adda_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1, then adds d0 to a1, then loops back while counting down d1, then returns.
- `frag_move_moveq_dbra_rts`: Short code fragment that copies 9599 to d7, then loads 0 into d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `configure_blitter_from_global_word`: Reads a global word, extracts bits to compute a blitter control value by shifting, inverting, and OR-ing with 2544; writes this to chip register offset 64, clears offsets 66, 100, and 102, stores a fixed address at offset 80, computes a source pointer from a global base minus the extracted bits into offset 84, and writes 4120 to offset 88.
- `process_sprite_data_to_blitter`: Loops over sprite entries indexed by a counter, reading position data from two coordinate tables and a pointer table; performs signed division to scale positions, combines them with chip memory base into a blitter destination address, reads per-sprite descriptors including offsets and dimensions, and writes computed values into custom chip blitter registers at offsets 64 through 102 for each valid entry.
- `transfer_memory_blocks_with_clear`: Calls a decompression routine with a source address and destination at 37E0, then copies 256 blocks of 10 longwords each from 37E0 to D3E8 while clearing the source entries.
- `update_counter_values`: Checks a global byte against two constants; if it equals 49, increments three consecutive words in a table and masks each with 63 via a loop; if it equals 32, increments three consecutive longwords in another table via a separate loop.
- `initialize_buffer_pattern`: Decrements a global counter, then fills six interleaved byte planes (spaced 192 bytes apart) starting from a computed offset: writes -1 to a number of rows derived from a global variable, writes one row loaded from a small lookup table at the next position selected by bits 1-3, then zero-fills remaining rows until reaching a limit pointer four bytes past the start.
- `iterate_with_shift_calling_subroutine`: Decrements a global counter, loads a global longword and rotates it left by 4 bits, then loops seven times calling another routine with each successive nibble of the rotated value while advancing a destination pointer by one byte per iteration.
- `decrement_counter_and_call_twice`: Decrements a 16-bit global variable by one, then extracts the low and high nibbles from another global word into d0 and d1.
- `frag_subq_movea_lea_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a2, then copies a location in the code to d1, then jumps to another point in the code.
- `frag_subq_movea_lea_move_bra_2`: Short code fragment that subtracts 1 from a fixed memory address, then copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a2, then copies a location in the code to d1, then jumps to another point in the code.
- `update_bitwise_flags_in_loop`: Loads a base pointer from a global variable, adds offset 1450, then loops 33 times calling another routine that computes bitwise values.
- `initialize_display_structure_fields`: Decrements a global counter, computes an address from a base pointer plus offset 1546, and stores it along with a fixed address into fields at offsets 80 and 84 of the structure at chip memory.
- `setup_graphics_rendering_parameters`: Calls a large block copy routine, then increments two global counters.
- `copy_large_memory_blocks_bidirectional`: Calls a decompression routine with a source address and destination at 37E0, then copies 799 blocks of 10 longwords each from 37E0 to D3E8 without clearing the source.
- `copy_word_data_blocks`: Copies word-sized data from four separate source tables into a contiguous destination buffer starting at a global address.
- `frag_bsr_cmp_bcs_addq_rts`: Short code fragment that calls another routine, then compares d3 with 63, then branches if the carry flag is set, then adds 1 to a fixed memory address, then returns.
- `decrement_nibble_tables_in_pairs`: Loops 15 times over two parallel tables at PC-relative offsets, reading each 16-bit word, calling another routine that decrements three nibble fields at bit positions 0, 4, and 8, then storing the result back.
- `decrement_nibbles_and_or`: Extracts three nibble fields from d0 at bit positions 0, 4, and 8, decrementing each nonzero field by one.
- `frag_bsr_cmp_bcs_addq_rts_2`: Short code fragment that calls another routine, then compares d3 with 32, then branches if the carry flag is set, then adds 1 to a fixed memory address, then returns.
- `increment_nibbles_against_reference`: Loops 15 times over two parallel tables at PC-relative offsets, reading a reference word from a third table via a2 and calling another routine that compares three nibble fields against the reference in d4, incrementing each field of d0 when it differs from 15.
- `compare_nibbles_and_increment`: Compares three nibble fields extracted from d0 against corresponding nibbles from d4, incrementing each field of d0 by one when it differs from the matching field of d4.
- `decrement_nibbles_and_check_counter`: Loops 15 times over two parallel tables at PC-relative offsets, reading each 16-bit word and calling another routine that decrements three nibble fields at bit positions 0, 4, and 8.
- `increment_nibbles_across_four_tables`: Processes four separate tables sequentially: the first for 15 entries with stride 4, the second for 15 entries with stride 4, the third for 14 entries with stride 8, and the fourth for 15 entries with stride 12.
- `compute_address_and_set_structure`: Computes an address by adding offset 8 to a base pointer, then adds a row offset derived from multiplying a global word by 192 and a column offset from shifting another global word right by 3.
- `compute_address_set_start_fields`: Computes an address from a base pointer plus row and column offsets derived from two global words, then stores it at offset 80 of the structure at chip memory.
- `compute_address_set_end_fields`: Computes an address from a base pointer plus row and column offsets derived from two global words, then stores it at offset 84 of the structure at chip memory.
- `iterate_nibbles_call_with_bounds`: Loads a global long value, rotates it left by 4 bits repeatedly to extract nibbles, and calls another routine for each nonzero nibble while incrementing a pointer.
- `frag_asl_lea_movea_move_addi_clr`: Short code fragment that shifts d7 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a0, then copies a location in the code to d1, then adds 4340 to d1, then clears d0.
- `parse_bytes_until_marker`: Reads bytes from a buffer pointed to by a0 in a loop, stopping when it encounters the value 255.
- `copy_pattern_data_to_buffer`: Loads a base pointer from a global variable, adds offset 1953, and decrements a counter in another global.
- `clear_memory_blocks_and_zero_fill`: Calls a helper routine and ANDs its result into successive longwords of a memory block pointed to by a0, nested in loops of 47, 199, and 15 iterations with two additional calls per outer iteration.
- `copy_and_process_buffers`: Calls a decompression routine, then copies 159 rows of 8 words each from one memory region to another using nested loops with pointer increments.
- `frag_bsr_cmp_bcs_addq_move_rts`: Short code fragment that calls another routine, then compares d3 with 32, then branches if the carry flag is set, then adds 1 to a fixed memory address, then copies 500 to a fixed memory address, then returns.
- `initialize_state_and_copy_memory`: Tests a byte at chip memory offset a fixed address; if nonzero it stores 4 to a global word and returns immediately.
- `transfer_word_values_loop`: Stores a word from a global into another global, sets a third global to 2, then loops 15 times reading words from a fixed memory area at a fixed address and writing each word to two separate destination tables advanced by 4 bytes per iteration.
- `reset_tables_and_blitter_registers`: Copies a global word to another address, then checks whether a state variable equals 27136; if so it clears 16 pairs of 16-bit words in two parallel tables and writes values 96 to two chip memory blitter registers, sets the state variable to 12800 and another global to 24.
- `initialize_globals_and_call_routines`: Stores the value 144 into two consecutive hardware registers, stores 16896 and 65535 into two global variables, then calls five other routines in sequence.
- `increment_nibbles_with_indexed_tables`: Processes four tables sequentially using a global index shifted left by 5 to select sub-tables.
- `frag_move_cmp_beq_lea_asl_movea_bra_rts`: Short code fragment that copies a location in the code to d0, then compares d0 with a location in the code, then branches if the last result was zero, then copies d0 to a fixed memory address, then loads the address of a location in the code into a1, then shifts d0 left by 2, then copies an indexed entry from a1 to a0, then jumps to another point in the code, then returns.
- `frag_bsr_subq_addq_rts`: Short code fragment that calls another routine, then subtracts 1 from a fixed memory address, then adds 1 to a fixed memory address, then returns.
- `format_digits_and_compute_value`: Calls a buffer-copy routine, decrements a global counter, converts a 16-bit value to an ASCII digit by adding 48 and stores it.
- `frag_bsr_cmp_bcs_addq_rts_3`: Short code fragment that calls another routine, then compares d3 with 32, then branches if the carry flag is set, then adds 1 to a fixed memory address, then returns.
- `frag_addq_cmpi_beq_bsr_rts`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was zero, then calls another routine (2 times in a row), then adds 1 to a fixed memory address, then returns.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `process_tables_and_update_counters`: Loads two PC-relative table addresses into pointer registers, sets a loop counter to 15, and calls a processing routine.
- `frag_bsr_cmp_bcs_st_rts`: Short code fragment that calls another routine, then compares d3 with 63, then branches if the carry flag is set, then sets a fixed memory address to all ones, then returns.
- `compute_positions_and_render_bitmaps`: Loops 31 times computing screen positions using division by a depth-derived divisor and multiplication by 192, with clamping of horizontal offsets.
- `frag_bsr_addq_rts`: Short code fragment that calls another routine, then adds 1 to a fixed memory address, then returns.
- `update_display_strings_and_increment`: Calls a buffer-copy routine, then three times loads a destination address and a computed source address from a PC-relative table before calling another routine to process each string.
- `frag_bsr_cmp_bcs_addq_rts_4`: Short code fragment that calls another routine, then compares d3 with 32, then branches if the carry flag is set, then adds 1 to a fixed memory address, then returns.
- `update_frame_counters_with_reset`: Tests a global byte flag; if zero it returns immediately.
- `frag_bsr_addq_rts_2`: Short code fragment that calls another routine, then adds 1 to a fixed memory address, then returns.
- `process_frame_and_reset_state`: Checks a state variable for value 27136; if set it decrements a countdown word and when negative performs a full reset: calls two routines, writes values to chip memory blitter registers, clears two parallel tables of 16 words each, copies initialization data into those tables from source arrays, and copies 15 words at 12-byte spacing from another table.
- `calculate_interpolated_values`: Loops over a count from a global variable, reading pairs of input values from three source tables.
- `clamp_and_transform_vectors`: Clamps three global angle values to the range minus 360 through 360, resetting out-of-range values to zero and calling a normalization subroutine for each in-range value.
- `lookup_and_adjust_value`: Tests whether d0 is negative; if so, adds 360 to normalize it.
- `build_display_list_entries`: Checks a global flag; if nonzero, selects one of two base pointers.
- `write_hardware_register_entries`: Selects a base pointer based on a global flag bit, then loops up to 95 times reading 32-bit entries from consecutive 6-byte-spaced records.
- `decrement_countdown_load_next_track`: Decrements a global countdown word; when it reaches zero, reads a track descriptor pointer from a table and checks its first long.
- `initialize_game_parameters`: Stores a sequence of constant values into consecutive global variables starting at offset 5F432, including counters set to 6, 0, -2, 20, 125, 180, and 4.
- `copy_data_and_update_counters`: Copies records of 6 bytes from a source table to a destination buffer in a loop controlled by a count loaded from a global.
- `frag_move_cmp_beq_rts`: Short code fragment that copies 0 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the last result was zero, then returns.
- `update_collision_grid_entries`: Iterates over entries indexed by a doubled counter from a global, reading coordinate values from three separate tables with bounds checks against constants 210, 184, and 255.
- `copy_chip_memory_to_firmware`: Calls two setup routines, then loops 83 times copying 1504 longwords from chip memory at address a fixed address into successive blocks starting at a fixed address, incrementing a global counter each iteration.
- `update_coordinate_data`: Tests a global variable's sign, calls another routine if negative, then divides the result by 6144 to compute a quotient and remainder.
- `transfer_disk_data_to_buffer`: Checks a global variable for a magic signature; if absent it unpacks interleaved bit-packed 16-bit words from a source buffer into a destination at address a fixed address using mask 21845 and shift-left-one over 3072 iterations, then checks CIAB bit 2.
- `drive_cia_bit_two`: Loops comparing a global variable against half its value, calling one of two sub-routines depending on whether the halved value is less than or greater than the original, until they are equal.
- `frag_move_bclr_bsr_rts`: Short code fragment that copies 255 to a fixed memory address, then clears bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_bclr_rts`: Short code fragment that sets bit 3 of a fixed memory address, then sets bit 7 of a fixed memory address, then clears bit 3 of a fixed memory address, then sets bit 3 of a fixed memory address, then returns.
- `frag_bset_btst_beq_bsr_bra_clr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then clears a fixed memory address, then calls another routine, then returns.
- `frag_bset_subq_bclr_bsr_rts`: Short code fragment that sets bit 1 of a fixed memory address, then subtracts 1 from a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then returns.
- `frag_bclr_addq_bra`: Short code fragment that clears bit 1 of a fixed memory address, then adds 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bclr_rts_bset`: Short code fragment that clears bit 2 of a fixed memory address, then returns, then sets bit 2 of a fixed memory address, then returns.
- `frag_bchg_rts`: Short code fragment that flips bit 2 of a fixed memory address, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `configure_audio_and_check_bit`: Writes several 16-bit constants (7500, 9500, 4000, 52800 in decimal) and a 32-bit value to hardware registers at offsets 158, 158, 36, 32, 126, 36, 36, and 2 of the audio chip register block, then calls a nearby routine.
- `frag_move_subq_bne_rts`: Short code fragment that copies d7 to the stack, then copies 10240 to d7, then subtracts 1 from d7, then branches if the last result was not zero, then copies the top of the stack to d7, then returns.
- `run_main_game_loop_dispatch`: Sets the stack pointer to 7FFF8 and calls an initialization routine, then clears a global word.
- `update_bike_simulation_frame`: Reads a global frame counter and conditionally increments it based on two sign flags in separate globals, storing the result.
- `frag_tst_beq_movea_move_bra_rts`: Short code fragment that tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to a1, then copies the memory at a0 (advancing a0) to the memory at a1, then jumps to another point in the code, then returns.
- `populate_slot_assignment_table`: Loops over a count loaded from global offset 5D6C2, reading word entries from a table at 5D9C4 and using each as an index shifted left by 4 into a second table at 5DA64.
- `update_camera_and_spawn_entities`: Adjusts a camera position by four units based on two conditional flags, sets a direction value and calls decrease or increase coordinate tables accordingly, then spawns up to nine entities into parallel arrays of positions and type codes using offsets from a base position, optionally allocating audio channels via a sound allocation routine.
- `decrease_coordinate_tables`: Subtracts 12 from two global words, then subtracts 12 from each of nine longwords at offsets 0 through 32 of a table starting at 5de6a, four longwords at a second table starting at 5def8, and eight from four longwords at a third table starting at 5df42; if a global word equals 3, it loops 31 times subtracting 8 from each successive longword at a fourth table starting at 5e00c.
- `increase_coordinate_tables`: Adds 12 to two global words, then adds 12 to each of nine longwords at offsets 0 through 32 of a table starting at 5de6a, four longwords at a second table starting at 5def8, and subtracts 8 from four longwords at a third table starting at 5df42; if a global word equals 3, it loops 31 times subtracting 8 from each successive longword at a fourth table starting at 5e00c.
- `process_object_stream_data`: Reads records from a linked data structure pointed to by global offset 5CAFA, comparing each record's position against a threshold at 5CAF8 and filtering by a vertical range check against constants -500 and 500.
- `update_rendering_buffer_pointers`: Computes array offsets from a global counter at 5D6C2 and advances pointers into four parallel buffers at 5D6C4, 5D7C4, 5D9C4, and 5D8C4.
- `increment_and_check_counters`: Loops 8 times over word entries starting at 5DED6, incrementing each non-negative entry by 4 and setting it to -1 if it exceeds 63.
- `initialize_level_buffers_and_tables`: Uses a global index at 5CB22 to look up values from several PC-relative tables, copying 15 words into a buffer at 5C886 and clearing 1311 longwords starting at 5CB84.
- `frag_bsr_move_lea_clr_dbra_rts`: Short code fragment that calls another routine, then copies 64 to a fixed memory address, then copies 3 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 7 to d7, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_move_cmp_bcs_bsr_bcc_rts`: Short code fragment that copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the carry flag is set, then calls another routine, then copies 2 to a fixed memory address, then compares d1 with a fixed memory address, then branches if the carry flag is clear, then calls another routine, then copies 0 to a fixed memory address, then returns.
- `check_entity_collisions_and_triggers`: Loops over active entities comparing each entity's position (with a horizontal half-width of 20 and vertical half-height of 10) against nearby objects from a table at a fixed address, using an object type word where bit 7 indicates an extended width.
- `set_flag_and_adjust_tables`: Sets a global word variable to one and compares it against the value in d6, branching if d6 is greater or equal.
- `sync_coordinate_table_direction`: Stores 2 into a global variable, then compares it against a value pointed to by a0.
- `add_four_byte_bcd_values`: Stores two into a global word, then performs binary-coded decimal addition of four byte pairs from a source structure at offset 0 into a destination structure at offset 4 using abcd instructions with carry propagation.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `subtract_four_byte_bcd_values`: Performs binary-coded decimal subtraction of four byte pairs from a source structure at offset 0 into a destination structure at offset 4 using sbcd instructions with borrow propagation.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `add_two_byte_bcd_values`: Performs binary-coded decimal addition of two byte pairs from a source structure at offset 0 into a destination structure at offset 4 using abcd instructions with carry propagation.
- `subtract_two_byte_bcd_values`: Performs binary-coded decimal subtraction of two byte pairs from a source structure at offset 0 into a destination structure at offset 4 using sbcd instructions with borrow propagation.
- `update_entity_display_slots`: Loops up to four times over parallel source tables at fixed addresses, copying 32-bit values, 16-bit values, and a word from offset 14 of each entity structure into destination arrays indexed by a global counter.
- `update_bike_positions`: Updates four bike position entries by decrementing each positive value at a table of four words by a global speed variable, then iterates through them calling a hardware register routine to read control bits.
- `compute_offset_deltas_from_table`: Loops four times reading 16-bit entries from a table pointed to by a global pointer, adding one global offset value and subtracting another to compute deltas.
- `update_racer_positions_and_collisions`: Loops up to four times over parallel arrays of positions, velocities, and entity data indexed by a global counter, advancing each entity's position using velocity plus an acceleration value from a lookup table selected by bits 4-5 of a word, adjusting a per-entity offset by four when the computed position exceeds or falls below a stored target.
- `update_position_coordinates`: Loops four times over a table of words starting at a global address, subtracting a global counter value from each entry when it is below 64 and the paired word exceeds 18.
- `manage_game_state`: Reads a global counter, uses it as an index into a table at a fixed address to copy a longword into a global variable and conditionally into a structure pointed to by another global pointer.
- `check_bounds_against_table`: Loops up to ten times over a table of four-word entries starting at a fixed address, comparing two global coordinate values against each entry's bounding box (minimum x, minimum y, maximum x, maximum y).
- `clear_buffers_and_set_globals`: Calls a decompression routine twice with two different source addresses to clear memory regions.
- `adjust_two_values_with_bounds`: Conditionally decrements or increments two 16-bit global variables by three and two respectively, each gated by a separate flag byte.
- `update_frame_counter_and_dispatch`: Calls three subroutines, then tests a word in d7 for sign; if negative it sets the value to 11 and stores it into a global variable.
- `process_event_dispatch`: Calls two subroutines, then reads a longword from a table indexed by a global value.
- `frag_bsr_subq_bpl_rts`: Short code fragment that calls another routine (4 times in a row), then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then subtracts 2 from a fixed memory address, then returns.
- `frag_cmpi_bcc_move_bsr_rts`: Short code fragment that compares a fixed memory address with 153, then branches if the carry flag is clear, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `frag_tst_bne_st_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_st_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `frag_cmpi_bcc_move_rts`: Short code fragment that compares a fixed memory address with 128, then branches if the carry flag is clear, then copies 128 to a fixed memory address, then returns.
- `frag_cmpi_bcc_move_rts_2`: Short code fragment that compares a fixed memory address with 256, then branches if the carry flag is clear, then copies 256 to a fixed memory address, then returns.
- `frag_tst_beq_bne_st_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `frag_tst_bne_st_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then returns.
- `frag_cmpi_bcc_move_rts_3`: Short code fragment that compares a fixed memory address with 64, then branches if the carry flag is clear, then copies 64 to a fixed memory address, then returns.
- `frag_tst_bne_st_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then copies 2 to a fixed memory address, then returns.
- `frag_cmpi_bcc_move_bsr_rts_2`: Short code fragment that compares a fixed memory address with 153, then branches if the carry flag is clear, then copies 1 to a fixed memory address, then calls another routine, then returns.
- `frag_cmpi_bcc_addq_rts`: Short code fragment that compares a fixed memory address with 3, then branches if the carry flag is clear, then adds 1 to a fixed memory address, then returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d7, then returns.
- `process_input_data`: Loops eight times over a structure array advancing by 4 bytes each iteration, reading a type field from a parallel word array.
- `check_bounds_and_update_counter`: Loops four times over a structure array checking each entry's type field against a mask in d2 and its index at offset 34 against threshold 19.
- `check_exact_bounds_update_counter`: Loops four times over a structure array checking each entry's type field against a mask in d2 and requiring its index at offset 34 to equal exactly 17.
- `decompress_run_length_data`: Reads a four-byte length header from the source pointer in a0 into d7, then reads a control byte into d6 and a data byte into d0.
- `frag_tst_bne_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_subq_bmi_tst_bne_addq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_move_clr_rts_lea_asl_movea_jsr_bra`: Short code fragment that copies 65535 to a fixed memory address (2 times in a row), then clears a fixed memory address, then returns, then loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `process_input_sequence_and_dispatch`: Calls a subroutine, then checks a global flag; if zero it increments a global counter.
- `adjust_position_with_thresholds`: Loops four times reading a word from one array and comparing it against threshold pairs loaded from two tables indexed by the value shifted right by 3 and masked to even values.
- `frag_clr_st_move_bsr_addq_cmpi_bcs_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then sets a fixed memory address to all ones, then copies 1 to a fixed memory address, then calls another routine, then adds 8 to a fixed memory address, then compares a fixed memory address with 63, then branches if the carry flag is set, then adds 1 to a fixed memory address, then returns.
- `store_processed_data`: Loops 31 times calling a random number generator four times per iteration.
- `initialize_audio_channels`: Clears four longwords at offsets 160, 176, 192, and 208 of the hardware audio registers in a6, then writes 1 as a word to each corresponding offset plus 4.
- `initialize_structure_fields`: Sets up a data structure pointed to by a0 by writing constants at various offsets: stores 64 at offset 8, clears the longword at offset 0, sets words of one at offsets 6 and 16, copies a long from the source in a1 to offsets 44 and 40, stores two address constants at offsets 30 and 18, duplicates the value at offset 30 into offset 34, and clears fields at offsets 12, 38, 50, 26, and sets a word of one at offset 28.
- `update_display_entries_in_loop`: Increments a counter and compares it against a limit; if below the limit it jumps ahead, otherwise it calls another routine, clears two global words, loads three into d7, sets a5 to a data table and a6 to chip memory at address an address.
- `advance_display_entry_pointer`: Compares the word at offset 28 of the structure in a5 against negative one; if equal it returns immediately.
- `set_bit_fifteen_and_clear_sprite_slots`: Reads a 16-bit value from a global variable, sets bit 15, and stores the result at offset 150 of a structure pointed to by a register loaded with an absolute base address.
- `rotate_word_and_call_loop`: Loads a word from a PC-relative location into a global variable at offset 5afc2, sets d7 to 3, loads two pointers (a5 and a6) from PC-relative addresses, then enters a loop that rotates the global word right by one bit; if carry is clear it branches forward past a subroutine call, otherwise it calls another routine via bsr.
- `frag_subq_bmi_rts`: Short code fragment that subtracts 1 from the memory at an offset from a5, then branches if the last result was negative, then returns.
- `advance_bytecode_frame`: Decrements a 16-bit countdown at offset 38 of the structure in a5; if still positive, copies a saved pointer from offset 34 to offset 30 and branches back.
- `copy_descriptor_from_table`: Reads a byte index from the stream in a4, uses it to look up a 16-byte entry in a table, and copies fields (longwords and words at offsets 0, 6, 8, 12, 16) into the structure pointed to by a5.
- `copy_entity_data_to_chip`: Takes an index in d0, multiplies it by 16, and uses it as an offset into a table at a fixed address to copy a 32-bit value, two 16-bit values, and a word from d1 into consecutive fields at offsets 208 through 214 of the structure pointed to by a6 (base a fixed address).
- `frag_move_bra_2`: Short code fragment that copies the memory at a4 (advancing a4) to a fixed memory address, then copies a4 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_rts_neg_subq_andi_lea_asl_mov`: Short code fragment that copies the memory at a4 (advancing a4) to the memory at an offset from a5, then copies a4 to the memory at an offset from a5, then returns, then negates d0, then subtracts 1 from d0, then masks d0 with 255, then loads the address of a location in the code into a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_andi_subq_sub_bra`: Short code fragment that copies a4 to d1, then copies the memory at a4 (advancing a4) to d0, then masks d0 with 255, then subtracts 1 from d1, then subtracts d0 from d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_lea_and_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to d0, then copies a location in the code to d1, then masks d1 with d0, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `hash_and_match_display_data`: Saves registers d2-d3 and a0-a1, stores parameters from d0, a0, and a1 into global variables, then clears an accumulator.
- `frag_move_bra`: Short code fragment that copies 496 to d3, then jumps to another point in the code.
- `copy_bytes_to_output_buffer`: Checks that the long at offset 508 of a structure in a0 equals negative three, then loads a byte count from offset 16 and calls another routine.
- `frag_moveq_move_btst_nop_movem_rts`: Short code fragment that loads 0 into d0, then copies 253 to a fixed memory address, then copies 245 to a fixed memory address, then tests bit 5 of a fixed memory address, then pauses for one no-operation step, then copies a location in the code to d1, then restores saved registers from the stack, then returns.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bcs_bhi_subi_rts`: Short code fragment that compares d0 with 97, then branches if the carry flag is set, then compares d0 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d0, then returns.
- `save_registers_configure_hardware`: Saves all data and address registers on the stack, then divides an unsigned value by 11 and compares the quotient against a byte from a table, branching to another routine if they match.
- `frag_clr_move_bclr_cmp_beq_bcs_bsr_addq`: Short code fragment that clears the memory at a1, then copies d0 to d1, then clears bit 0 of d1, then clears bit 0 of the memory at a1, then compares d1 with the memory at a1, then branches if the last result was zero, then branches if the carry flag is set, then calls another routine, then adds 2 to the memory at a1, then jumps to another point in the code.
- `frag_bsr_subq_bra`: Short code fragment that calls another routine, then subtracts 2 from the memory at a1, then jumps to another point in the code.
- `check_bit_set_return`: Tests bit 0 of d0, returning if clear; otherwise increments a byte at (a1), clears bit 2 at (a5), sets d3 to 11, and tests bit 5 of (a4).
- `frag_bsr_move_swap_cmp_beq_st_bra`: Short code fragment that calls another routine, then copies d5 to d4, then swaps the halves of d4, then compares d4 with the memory at a1, then branches if the last result was zero, then sets the memory at a1 to all ones, then jumps to another point in the code.
- `process_display_data_blocks`: Shifts and scales a value in d5, checks it against 44, then calls another routine and stores a pointer into a table indexed by that value.
- `frag_swap_lsl_movea_moveq_move_dbra_mov`: Short code fragment that swaps the halves of d0, then shifts d0 left by 2, then copies an indexed entry from a2 to a2, then loads 127 into d0, then copies the memory at a2 (advancing a2) to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a5, then jumps to another point in the code.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5, then copies 3328 to d3, then loops back while counting down d3, then returns.
- `initialize_chip_memory_and_wait`: Disables DMA, zeroes chip RAM regions at an address and an address, fills a 64-entry table via random-number calls, installs a custom coprocessor list, saves the original vector and handler pointer, then polls CIAA port A bit 6 in a loop while checking vertical blank.
- `reset_coprocessor_and_decrement_counter`: Loads the Exec base from absolute location 4, follows offset 156 to get a library pointer, writes the value at offset 38 of that structure to the COP1JMP hardware register.
- `update_bitmask_entries_from_table`: Loops 64 times over records of six words each at chip RAM offset an address, dividing the first two values by a scale factor read from the third word and adding fixed offsets to produce screen coordinates clamped to a 320-by-256 range.
- `frag_move_mulu_not_rts`: Short code fragment that copies a fixed memory address to d0, then multiplies d0 by 0 (unsigned), then inverts d0, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a4, then calls another routine, then copies d0 to the memory at an offset from a4, then copies 768 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_lea_bset_bra`: Short code fragment that loads the address of a fixed memory address into a1, then sets bit d7 of an indexed entry from a1, then jumps to another point in the code.
- `frag_lea_tst_beq_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_2`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_3`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_lea_bra`: Short code fragment that copies 1 to the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_clr_lea_bra`: Short code fragment that clears the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_cmpi_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 5, then branches if the last result was not zero, then returns.
- `frag_addq_cmpi_bne_move_lea_bra`: Short code fragment that adds 1 to a fixed memory address (2 times in a row), then compares a fixed memory address with 58, then branches if the last result was not zero, then copies 48 to a fixed memory address, then adds 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_cmpi_bne_rts_2`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `decrement_timer_and_refresh_sprites`: Decrements a 16-bit global counter at an absolute address.
- `poll_keyboard_scancode_dispatch`: Saves all registers, calls a helper routine, reads one byte from the CIA-A serial data register (keyboard), and increments a global byte counter; when that counter reaches 10 it resets to zero and dispatches to one of five sub-handlers based on the scancode value (95, 93, 91, 233, or 231).
- `increment_counter_and_check_limit`: Increments a word counter at an absolute address by one and compares it to four; if equal, clears the counter and checks a signed byte at a table pointed to by a0, branching forward when positive or storing the constant decimal 1678 into a word at offset 462 of the structure in a4.
- `configure_blitter_for_sprite_copy`: Calls another routine with a3 pointing to offset 2140 of the structure in a5.
- `clear_sprite_slot_rows_in_loop`: Clears d0 and loads a character data pointer into a0, then runs a nested loop: the outer loop counts five rows and the inner loop runs 32 iterations per row.
- `copy_char_row_to_sprite_slots`: Reads a single byte from the pointer in a0, subtracts 32 to form an index, and uses it to locate one of eight-byte rows in a global character table (each row spaced 8 bytes apart).
- `copy_block_and_patch_vectors`: Copies a block of bytes backward from chip RAM down to address 30000 into a destination buffer starting at 7D0A6, then conditionally patches several trap and jump vectors in the low memory area with NOP or RTS opcodes based on flags at 7FE00 through 7FE02, copies a word from 7FE04 to offset 59ACA, installs an exception handler address into vector 20, and transfers control to another routine.
- `frag_move_lea_cmpa_bne_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_code_to_chip_memory`: Copies three blocks of bytes from chip RAM source addresses into destination areas starting at offsets an address, an address and an address respectively, calling a routine at the first destination after the first block finishes and jumping to the third destination after the last block finishes.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_code_to_chip_ram`: Copies three blocks of code byte-by-byte from chip RAM source addresses into destination addresses at a fixed address, a fixed address, and a fixed address, calling the first copied block via JSR after it finishes loading.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_chip_memory_and_coprocessor`: Disables DMA via DMACON, clears a large block of chip memory at address a fixed address (8192 words), fills 64 records at chip memory a fixed address by calling a helper routine three times per record to store two coordinate words and a masked value, then clears another block at a fixed address.
- `transform_and_set_bitplane_bits`: Loops 64 times over records at chip memory a fixed address, dividing each record's two coordinates by a scale factor from the third field (decremented by 8), adding offsets of 160 and 128, bounds-checking against maxima 319 and 255, then computing a bitplane offset as row times 40 plus column divided by 8.
- `read_vposr_and_scale_result`: Reads the vertical beam position word from the VHPOSR hardware register, multiplies it by a constant factor, negates the product with a bitwise NOT, and stores the result into a global variable.
- `frag_lea_tst_beq_bra_4`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_5`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_6`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_lea_bra_2`: Short code fragment that copies 1 to the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_clr_lea_bra_2`: Short code fragment that clears the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_cmpi_bne_rts_3`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 5, then branches if the last result was not zero, then returns.
- `increment_counters_and_reset_digit`: Increments a 16-bit global counter at one address and a byte counter at another, then compares that byte against decimal 58.
- `frag_lea_cmpi_bne_rts_4`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `decrement_timer_and_copy_char_rows`: Decrements a 16-bit global counter, then decrements a byte at offset 2 of the same structure; if that byte reaches decimal 48 it is reset to decimal 58 and the byte at offset 3 is also decremented.
- `poll_keyboard_scancode_periodically`: Saves all registers, calls a helper routine, reads one byte from the CIAA keyboard serial data register, and increments a global byte counter.
- `increment_timer_and_check_limit`: Increments a 16-bit global counter and compares it against decimal 4.
- `initialize_blt_after_dma_check`: Calls another routine with a source structure at offset 2140 of the frame base, then tests bit 6 of the DMA configuration read register and returns if set.
- `fill_grid_of_char_records`: Clears a data register, loads a character source pointer from a local table and a destination pointer at offset 87 of the frame base, then uses nested loops to call another routine in an inner loop of decimal 32 iterations repeated decimal 5 times.
- `copy_seven_byte_records_from_table`: Reads a character code from the byte at a0, subtracts 32, multiplies by 8 to index into a global table at base plus that offset, then copies seven consecutive bytes from that table entry into the buffer pointed to by a3, advancing the destination pointer by 42 bytes between each of the seven copies.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_read_disk`: After ten NOP instructions for timing delay, loads the addresses of CIAA, CIAB, and chip memory registers into a4, a5, and a6 respectively.
- `read_disk_sector_data`: Computes a sector offset by summing bytes from a buffer multiplied by 13 modulo 2048, divides by 72 to index into a table of disk entries.
- `frag_cmpi_bcs_bhi_subi_rts_2`: Short code fragment that compares d0 with 97, then branches if the carry flag is set, then compares d0 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d0, then returns.
- `seek_track_and_read_disk_sector`: Divides a track number by 11 and compares it with a global variable; if they match, copies 128 longs from a table entry to the buffer in a0.
- `frag_move_and_lsl_or_rts_2`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns.
- `frag_bset_bra_2`: Short code fragment that sets bit 1 of the memory at a5, then jumps to another point in the code.
- `frag_bclr_bset_move_dbra_rts_2`: Short code fragment that clears bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5, then copies 3328 to d3, then loops back while counting down d3, then returns.
- `copy_blocks_and_patch_vectors`: Copies bytes backward from a source address down to chip memory at 30000.
- `copy_blocks_and_jump`: Raises the supervisor state to level 4, then copies longwords from a source block starting at chip memory offset a fixed address into a destination at a fixed address until the source pointer reaches a fixed address.
