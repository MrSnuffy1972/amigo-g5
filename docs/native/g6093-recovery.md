# Game 6093 (burger man (1991)(byte back)[cr qtx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06093). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (904464 top-level bytes in 37 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 18 raw-word lines |
| Functions named and described | pass, 320 of 320 named (0 author symbols), 320 of 320 described (114 by rule, 176 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1021 of 1021 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 13810 bytes, 15 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6549 of 6550 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 365488 |
| code | 25076 |
| data | 58057 |
| padding | 7843 |
| unused | 448000 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Burger Man (1991)(Byte Back)[cr QTX].adf:preload | 2 | 85 | 3 |
| Burger Man (1991)(Byte Back)[cr QTX].adf:burger | 1 | 5145 | 279 |
| Burger Man (1991)(Byte Back)[cr QTX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 287 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 363 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| Burger Man (1991)(Byte Back)[cr QTX].adf:preload#unpacked | 1 | 651 | 15 |

## Cases handled

- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-rs-m1500-unpk01): 269 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500-unpk01): 334 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- burger man (1991)(byte back)[cr qtx]/Burger Man (1991)(Byte Back)[cr QTX].adf:preload: crunched executable unpacked with ancient scan (ByteKiller 1.3 (xfd), 9116 -> 13810 bytes), 7 of 7 windows confirmed in reference RAM, loaded at an address: recovered as u6
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+displacement, 1 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Burger Man (1991)(Byte Back)[cr QTX].adf:preload

- `depack_packed_stream_backward`: Decodes a packed stream by reading control bits via the bit-reader refill and multi-bit read routines, copying literal bytes and back-reference runs backwards into memory at chip RAM. When decoding ends it verifies a checksum, then clears all sixteen hardware color registers to zero before jumping to the entry point stored at chip RAM address a fixed address.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### Burger Man (1991)(Byte Back)[cr QTX].adf:burger

- `initialize_game_and_run_loop`: Opens required libraries, allocates chip memory, sets custom registers at offsets 140 and 144 to zero, initializes game state variables including a timer to one hundred and a counter to three, then enters a main loop that calls multiple subroutines for input, logic updates, and drawing until a specific condition is met.
- `run_frame_loop_with_cia_check`: Initializes a scroll counter to -20, a position variable to 120, and clears two globals, then loops calling ten subroutines followed by a blit routine until the scroll counter reaches 80.
- `frag_subi_bra`: Short code fragment that subtracts 15 from a fixed memory address, then jumps to another point in the code.
- `advance_scroll_position_counter`: Compares a global word at offset 37386 against 80; if equal it subtracts 6 from that global, if less than 80 it adds 10 to it, then loads the word at offset 37384 into d2 and the updated counter into d1, sets d4 to 15 and d7 to 4, loads a fixed address into a1, calls another routine, and returns.
- `frag_move_subi_beq_btst_cmp_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was zero, then copies a fixed memory address to d1, then tests bit 7 of d1, then branches if the last result was zero, then compares d0 with 0, then branches if the last result was not zero, then returns.
- `frag_move_cmp_beq_rts`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies the top of the stack to d0, then returns.
- `frag_clr_cmpi_beq_rts`: Short code fragment that clears a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `pulse_ciab_port_bits`: Sets bit 7 of the CIAB Port B data register, then toggles bit 3 by setting it, clearing it, and setting it again, with three NOP delays between each operation.
- `frag_movea_lea_move_jsr_adda_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a fixed memory address into a1, then copies 0 to d0, then calls another routine, then copies d0 to a fixed memory address, then copies d0 to a0, then adds 50 to a0, then copies 128 to a fixed memory address, then copies 10988 to the memory at a0, then copies 32896 to a fixed memory address, then returns.
- `frag_move_jsr_eori_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then calls another routine, then exclusive-ors 32768 into d0, then copies d0 to a fixed memory address, then returns.
- `update_coordinate_globals_from_pointer`: Reads a 32-bit value from a global variable, stores its upper 16 bits into four separate global word variables, then stores its lower 16 bits and that value plus offsets of 8192, 16384, and 24576 into four more globals.
- `open_graphics_library_and_set_dmacon`: Calls OldOpenLibrary with a name string to open the graphics library, stores the returned pointer in a global variable, writes that pointer plus offset 50 back into the library structure, and sets DMACON to disable then re-enable DMA.
- `frag_movem_move_add_cmp_bne_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then adds d0 to d1, then compares d1 with a fixed memory address, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_move_cmpi_beq_subi_bne_addi_rts`: Short code fragment that copies 32 to a fixed memory address, then compares a fixed memory address with 0, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then adds 1 to a fixed memory address (2 times in a row), then copies 0 to d0, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 2038 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 2180 to a fixed memory address, then returns.
- `handle_blitter_interrupt_countdown`: Checks if bit 14 of INTENA and bit 5 of INTREQR are both set; if so, calls another routine, decrements a global counter, and when it reaches zero sets DMACON to value 2, writes 32896 to INTENA, clears a global word, and increments another global by one.
- `read_cia_keyboard_with_delay`: If bit 3 of CIAA ICR is set, reads the serial data register, acknowledges the interrupt, sets bit 6 of CRA, clears SDR, loops 100 times calling a subroutine each iteration, then clears bit 6 of CRA and re-acknowledges the interrupt.
- `frag_move_rts_2`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_clr_move_btst_beq_andi_bra`: Short code fragment that clears d1, then copies the memory at a1 to d1, then tests bit 0 of d1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then copies d1 to d2, then branches if the last result was zero, then masks d2 with 255, then copies d2 to a fixed memory address, then jumps to another point in the code.
- `blit_bitwise_or_tiles`: Computes a destination address from a base pointer in a global variable using offsets derived from d1 and d2, then loops over rows and columns reading 16-bit words from the source at a1, shifting each word right and left by a bit offset from d2, and OR-ing the results into consecutive destination words with stride adjustments between rows.
- `blit_two_masked_tile_blocks`: Sets up registers d1 to 10, d4 to 15, d7 to 5, loads a base address into a1, then calls a blit routine.
- `blit_masked_tiles_from_base`: Computes a destination address from a global base pointer using offsets from d1 and d2, then for each block of four source words ORs them together to form a mask, shifts each source word by the bit offset in d2, ANDs with the inverted shifted mask and ORs with the shifted data into two consecutive destination words per source word.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies a fixed memory address to d0, then jumps to another point in the code.
- `blit_masked_tiles_from_register`: Similar to the previous blit routine but takes the destination base from d0 instead of a global pointer; ORs four source words to form a mask, then for each word applies AND with the inverted shifted mask and OR with the shifted source word to two consecutive destination words, looping over rows and columns.
- `frag_movea_move_adda_asl_dbra_rts`: Short code fragment that copies 29562 to a1, then copies 15 to d0, then adds 2 to a1, then copies the memory at a0 (advancing a0) to d1, then shifts d1 left by 1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `decrement_bcd_table_entries`: Loops 16 times over 16 entries in a global table starting at offset 2 of a structure; for each entry it masks the lower 12 bits, then subtracts 256 if bit 8 is set, subtracts 16 if bit 4 is set, and subtracts 1 unconditionally, storing the result back; calls another routine after each row.
- `increment_bcd_table_from_word_source`: Loops 16 times over 16 entries in a global table while reading 16-bit words from the pointer in a0; for each entry it compares shifted source nibbles against the table value and adds 256, 16, or 1 when they do not match, then calls another routine after each row.
- `decrement_large_bcd_table_entries`: Loops 32 times over 32 entries in a global table starting at offset 745A; for each 12-bit value it conditionally subtracts 256, 16, and 1 based on whether the high nibble, middle nibble, and low nibble are nonzero respectively, then calls another routine after each row of 32 entries.
- `increment_large_bcd_table_from_bytes`: Loops 16 times over 32 entries in a global table at offset 745A while reading bytes from the pointer in a0; it extracts nibbles via shift and mask operations, compares them against the table value's nibbles, and adds 256, 16, or 1 on mismatch, then calls another routine after each row.
- `frag_move_dbra_rts_2`: Short code fragment that copies 32767 to d0, then loops back while counting down d0, then returns.
- `frag_move_movea_clr_dbra_rts`: Short code fragment that copies 8191 to d0, then copies an address to a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then copies 8191 to d0, then copies an address to a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_move_movea_clr_dbra_rts_2`: Short code fragment that copies 10239 to d0, then copies an address to a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_jsr_bsr_movea_move_rts`: Short code fragment that calls another routine (3 times in a row), then copies an address to a0, then calls another routine, then copies 500 to d0, then calls another routine (3 times in a row), then returns.
- `update_frame_with_hardware_sync`: Calls a hardware routine, then decrements entries in a 16-entry BCD table, unpacks bitpacked data into a bitmap using a source pointer, clears a large memory region, and polls the CIA port for a signal.
- `unpack_rle_data_to_chip_memory`: Reads run-length-encoded data from a source buffer starting at offset A956 and writes decoded bytes into chip memory at address 76000; negative count bytes indicate repeated fill values while non-negative counts indicate literal byte copies, with each block of 4 rows advancing the destination by 8192 bytes across 199 outer iterations.
- `frag_move_movea_bra`: Short code fragment that copies 3999 to d0, then copies an address to a0, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_move_movea_bra_2`: Short code fragment that copies 3999 to d0, then copies an address to a0, then copies a fixed memory address to a1, then jumps to another point in the code.
- `copy_words_to_four_planes`: Loops 8191 times copying words from a source pointer loaded from a global variable into four separate chip memory planes at offsets 0, 8192, 16384, and 24576 from a destination pointer loaded from another global variable.
- `copy_memory_block`: Copies a block of memory from the address in a0 to the address in a1 one longword at a time, using a dbra loop counter, and returns.
- `poll_cia_bit_with_timeout`: Clears a 16-bit global flag, then loops up to 65537 times calling another routine with argument 1 each iteration while reading a byte from the CIA and testing its most significant bit.
- `retry_subroutines_until_flag_set`: Clears a global word at offset 9ACE and a status word at offset 9206, then calls three subroutines in sequence, clearing the status word before each call.
- `frag_movea_move_bsr_jsr_rts`: Short code fragment that copies 16792 to a0, then copies an address to a fixed memory address, then calls another routine, then copies 16668 to a0, then copies 3868 to a1, then calls another routine, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies 15 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `run_frame_update_sequence`: Calls a routine, copies a global word from one address to another, then calls four more sub-routines in sequence.
- `frag_move_jsr_dbra_rts`: Short code fragment that copies 250 to d5, then copies 1 to d6, then calls another routine, then loops back while counting down d5, then returns.
- `frag_btst_bne_cmpi_beq_bcs_rts`: Short code fragment that tests bit 7 of a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 57, then branches if the last result was zero, then compares a fixed memory address with 250, then branches if the carry flag is set, then returns.
- `frag_move_rts_3`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_movea_dbra_rts_2`: Short code fragment that copies a0 to the stack, then copies 7999 to d0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies the top of the stack to a0, then returns.
- `frag_move_movea_dbra_rts_3`: Short code fragment that copies 7999 to d0, then copies a fixed memory address to a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `check_scroll_collision_and_apply_effect`: Checks whether a scroll position at offset 8C54 minus 4 matches a global at offset 91DA and whether another coordinate at offset 91D8 minus 4 falls within a range relative to offset 8C52.
- `tick_countdown_and_spawn_entry`: Decrements a global word counter at offset 91DC when nonzero, otherwise reads a value from d7 masked to 6 bits and if zero loads an index from a global word, shifts it left by 2 and decrements, then compares against the lower 4 bits of d7.
- `conditionally_blit_tile_block`: Checks two global words at 37342 and 37340; if either is zero it branches away.
- `frag_clr_move_subq_lsl_addi_movea_rts`: Short code fragment that clears d3, then copies a fixed memory address to d3, then subtracts 1 from d3, then shifts d3 left by 2, then adds 4570 to d3, then copies d3 to a1, then copies the memory at a1 to a1, then returns.
- `frag_btst_andi`: Short code fragment that tests bit d0 of d1 (3 times in a row), then tests bit d0 of d2, then masks d2 with 2, then masks d4 with 3.
- `test_entity_proximity_to_position`: Returns immediately if a global flag at offset 91CC is zero.
- `frag_move_bsr_jsr_rts`: Short code fragment that copies 9 to the memory at an offset from a1, then copies 5 to d0, then calls another routine (2 times in a row), then returns.
- `adjust_position_by_direction_state`: Checks a direction state variable at offset 91CC; if it equals 2 it adds 6 to a position value at offset 91C8 when that value is below 320, and if it equals 4 it subtracts 6 from the position when above -25; in both cases reaching the boundary clears the direction state and a second global variable at offset 91CE.
- `frag_cmpi_beq_move_bsr_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then copies a fixed memory address to d2, then copies a fixed memory address to d1, then copies 11 to d4, then copies 0 to d7, then calls another routine (2 times in a row), then returns.
- `lookup_pointer_from_index_table`: Tests a direction state variable at offset 91CC and an index variable at offset 91CE; if the index is nonzero it computes a table entry address by subtracting 1, shifting left by 2, and adding to a base address (either 137E or 136E depending on the direction state), then loads the pointer stored at that table slot into a1.
- `select_zone_and_advance_level`: Compares a level number at offset 91B8 against thresholds 10, 22, and 41 to store one of four zone identifiers (3 through 6) into offset 91BC and returns.
- `compute_level_score_and_draw_hud`: Checks a level number at offset 91B8 against zero; if nonzero it draws multiple text labels and tile graphics at fixed screen positions, computes a score by multiplying globals at offsets 91B0 and 91E0 by 1000 with overflow clamping to 50000, adds bonuses from offsets 91AE times 2000 and 91D0 times 500, stores the total into offsets 91E2 and 91E4, then calls display-update routines.
- `frag_move_andi_bne_movea_bsr_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then copies 84 to d0, then copies 6132 to a0, then calls another routine, then returns.
- `iterate_score_hundred_chunks`: Reads a global word at offset 91E4 into 91B2, divides it by 100, subtracts 1, and pushes the result as a loop counter.
- `select_zone_by_level_number`: Compares a level number in a global variable at offset 91B8 against thresholds 10, 22, and 41 to select one of four zone identifiers (values 1, 2, 3, or 5) stored at offset 91E0, and loads the address of the corresponding zone name string into a0.
- `read_hardware_registers_in_loop`: Loops 8 times reading a byte from consecutive addresses starting at global offset 91A2, passing each byte along with a value in d0 that increments by 9 and a counter in d1 that decrements, to another routine via bsr.
- `frag_move_bsr_rts_2`: Short code fragment that copies 150 to d1, then copies d0 to d2, then calls another routine, then returns.
- `draw_two_tile_rows_with_wrap`: Copies a global word at offset 91B0 to offset 91B2 as a backup, then calls a draw-and-wrap routine twice: first with divisor 10, column 57, row 70; second with divisor 1, column 66, row 70.
- `draw_five_digit_counter_row_70`: Backs up a global word at offset 91E2 into 91B2, then calls a divide-and-draw routine five times with divisors 10000, 1000, 100, 10, and 1 at columns 274, 283, 292, 301, and 310 respectively, all on row 70.
- `draw_five_digit_counter_row_90`: Backs up a global word at offset 91E2 into 91B2, then calls a divide-and-draw routine five times with divisors 10000, 1000, 100, 10, and 1 at columns 274, 283, 292, 301, and 310 respectively, all on row 90.
- `draw_five_digit_counter_row_110`: Backs up a global word at offset 91E2 into 91B2, then calls a divide-and-draw routine five times with divisors 10000, 1000, 100, 10, and 1 at columns 274, 283, 292, 301, and 310 respectively, all on row 110.
- `draw_five_digit_score_display`: Backs up a global word at offset 91E2 into 91B2, then calls a divide-and-draw routine five times with divisors 10000, 1000, 100, 10, and 1 at screen rows 274, 283, 292, 301, and 310 respectively, all using color value 130.
- `frag_cmpi_beq_clr_bsr_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then clears a fixed memory address, then calls another routine, then returns.
- `cycle_two_digit_counters`: Reads a word from offset 91D2, adds 10 if below 130 or subtracts 7 if equal to 130, stores the result back, loads a pointer into a1, and calls another routine.
- `run_transition_state_handler`: Sets a countdown at offset 91B6 to 10 and clears a state variable, then calls multiple sub-routines in sequence.
- `frag_move_subq_bsr_rts`: Short code fragment that copies a fixed memory address to d2, then copies a fixed memory address to d1, then subtracts 5 from d1, then subtracts 4 from d2, then copies 23 to d4, then copies 0 to d7, then calls another routine (2 times in a row), then returns.
- `lookup_pointer_from_index_table_2`: Tests an index variable at offset 91B6; if nonzero it computes a table entry address by subtracting 1, shifting left by 2, and adding to base address 1C80, then loads the pointer stored at that slot into a1, otherwise it loads the first entry from the same table directly.
- `decrement_timer_select_sprite`: Checks a global word counter; if nonzero it decrements it and returns.
- `test_entity_proximity_to_scroll`: Returns immediately if a global flag at offset 91B4 is nonzero.
- `run_forward_and_reverse_passes`: Calls a setup routine, clears three global words, sets a counter at offset 91AC to 1, then enters a forward loop that clears a status word at offset 394, calls seven subroutines, checks whether the status is below 4, and increments the counter.
- `draw_two_blit_layers_with_offset`: Calls a helper routine, then reads a global counter at offset 8C52 and subtracts 4 for the x-coordinate.
- `prepare_blit_params_and_call`: Calls a helper routine, then reads a global word and subtracts 4 into d2, reads another global word, shifts it left by 3 and subtracts 30 into d1, sets d4 to 36 and d7 to 1, loads address a fixed address into a1, and calls a blit routine that uses a global counter at 37292 to compute an initial y-offset.
- `loop_blit_rows_with_decrementing_offset`: Reads a global counter at 37292 into d0 and computes an initial y-offset by subtracting 1 from the counter and shifting left by 3.
- `run_forward_reverse_with_saved_coords`: Calls a setup routine, clears two global words and one at offset 8C5A, stores 2 into offset 8C5C, copies globals at offsets 8C52 and 8C54 into offsets 8C56 and 8C58, then sets a counter at offset 91AC to 1.
- `draw_two_blit_layers_alternate`: Calls a helper routine, then reads a global counter at offset 8C52 and subtracts 4 for the x-coordinate.
- `setup_blit_params_and_call`: Calls a helper routine, then reads a global word at offset 35670 and subtracts 4 into d2, reads another global word at offset 37292, shifts it left by 3 and subtracts 30 into d1.
- `render_bitplane_entry_array`: Loops 16 times over an array of 8-byte entries starting at a global address, skipping entries whose word at offset 6 is zero.
- `select_pointer_by_index_and_type`: Compares the word at offset 4 of the structure in a0 with 1, then selects one of two pointer tables based on that comparison.
- `decrement_timers_and_advance_frame`: Loops over 16 entries of an 8-byte structure starting at a global array.
- `spawn_object_in_free_slot`: Loops over 16 entries of an 8-byte structure starting at a global array, looking for the first entry whose word at offset 6 is zero.
- `frag_move_movea_clr_dbra_rts_4`: Short code fragment that copies 15 to d2, then copies 35946 to a0, then clears the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d2, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `check_and_process_active_entries`: Reads a global count, multiplies it by 4 minus 1 to get the loop bound, then iterates over parallel arrays: a 4-byte-per-entry array in a2 and a 16-byte-per-entry structure array in a3.
- `check_proximity_and_activate_nearby`: Loops over entries of a 16-byte structure starting at a global array.
- `frag_cmpi_beq_move_bsr_rts_2`: Short code fragment that compares the memory at an offset from a1 with 2, then branches if the last result was zero, then copies 9 to the memory at an offset from a1, then copies 2 to d0, then calls another routine, then returns.
- `check_vertical_alignment_and_activate`: Loops over entries of a 16-byte structure starting at a global array.
- `frag_cmpi_beq_move_addq_rts`: Short code fragment that compares the memory at an offset from a1 with 2, then branches if the last result was zero, then copies 1 to the memory at an offset from a1, then adds 4 to the memory at an offset from a1, then adds 1 to d0, then returns.
- `iterate_sprite_entries_and_dispatch`: Reads a count from a global variable, decrements it by one, then loops over an array of 16-byte entries.
- `frag_clr_move_subq_lsl_addi_movea_rts_2`: Short code fragment that clears d6, then copies the memory at an offset from a0 to d6, then subtracts 1 from d6, then shifts d6 left by 2, then adds 12548 to d6, then copies d6 to a6, then copies the memory at a6 to a1, then returns.
- `branch_on_type_and_subtype`: Compares the word at offset 6 of the structure in a0 against 2, then compares the word at offset 4 against values 1 through 4, branching to one of several distinct code paths based on which combination matches.
- `lookup_pointer_from_direction_table`: Selects one of four pointer table bases based on a preceding condition (reached via branch), then reads a word at offset 14 of the structure in a0, masks it with 3, shifts left by 2 to form an index, adds it to the chosen table base, and loads a long pointer from that computed address into a1 before returning.
- `clear_all_entry_structures`: Loops over entries of a 16-byte structure starting at a global array, with the count read from a global variable minus 1.
- `update_entity_states_and_spawn`: Loops over an array of 16-byte entities, decrementing a countdown field at offset 8 or resetting fields at offsets 4 and 8 when it reaches one, and checking grid alignment via offset 2 to adjust position.
- `count_active_entries_and_set_state`: Loops over a global array of 16-byte entries counting how many have word at offset 4 nonzero and word at offset 6 equal to 2.
- `frag_bsr_andi_cmp_bcc_adda_move_subq_rt`: Short code fragment that calls another routine, then masks d7 with 7, then compares d7 with d0, then branches if the carry flag is clear, then adds d7 to a1, then copies the memory at a1 to d0, then subtracts 2 from d0, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares the memory at an offset from a0 with 1, then branches if the last result was zero, then copies 2 to a fixed memory address, then returns, then copies a fixed memory address to a fixed memory address, then returns.
- `resolve_entity_grid_collision`: Dispatches on the direction field at offset 4 of the entity structure in a0 (values 1 through 4) to resolve sub-tile grid alignment collisions.
- `resolve_entity_direction_nonnegative_x`: Reads two words from offsets 0 and 2 of the structure in a0, exits if the first word is negative, otherwise shifts both right by 3 bits, adds 1 to d0 and 2 to d1, and stores the word at offset 4 into a global at offset 9196.
- `resolve_entity_direction_below_threshold`: Reads two words from offsets 0 and 2 of the structure in a0, exits if the first word is at or above 313, otherwise shifts both right by 3 bits, subtracts 1 from d0 and adds 2 to d1, and stores the word at offset 4 into a global at offset 9196.
- `check_collision_near_top_boundary`: Reads two words from the structure in a0 (offsets 0 and 2), shifts each right by 3, stores the word at offset 4 into a global variable, then compares the shifted second value against 2.
- `check_collision_near_bottom_boundary`: Reads two words from the structure in a0 (offsets 0 and 2), shifts each right by 3, adds 3 to the shifted second value, stores the word at offset 4 into a global variable, then compares that adjusted value against 19.
- `read_tile_at_positive_position`: Reads two words from offsets 0 and 2 of the structure in a0 as x and y coordinates.
- `read_tile_at_alternate_position`: Reads two words from offsets 0 and 2 of the structure in a0 as x and y coordinates.
- `frag_move_lsr_cmp_bcs_bsr_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then shifts d0 right by 3, then shifts d1 right by 3, then compares d1 with 2, then branches if the carry flag is set, then calls another routine, then copies the memory at a1 to d0, then returns.
- `frag_move_lsr_addq_cmp_bcc_bsr_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then shifts d0 right by 3, then shifts d1 right by 3, then adds 3 to d1, then compares d1 with 25, then branches if the carry flag is clear, then calls another routine, then copies the memory at a1 to d0, then returns.
- `read_tile_data_at_grid_position`: Reads two global coordinates, shifts each right by 3 to convert to grid units, adds 3 to the y grid value, and compares it with 25.
- `check_collision_and_restore_direction`: Calls a collision-check routine, masks d7 with 1, and if the result is zero branches away.
- `update_entity_direction_from_collisions`: Calls a routine that returns a value in d7, then tests bit 0 to decide between two paths.
- `check_horizontal_collision_for_turning`: Compares a global x coordinate against the word at offset 0 of the structure in a0, branching based on carry.
- `determine_direction_from_tile_checks`: Compares a global y coordinate with the word at offset 2 of the structure in a0 to choose between two paths.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `initialize_sprite_entries_from_source`: Reads a count from a global variable, shifts it left by 2 and subtracts 1 to form a loop bound.
- `update_active_tile_states`: Loops over parallel tables of 4-byte and 10-byte entries checking byte 13 for value 1 and bits 0-2 of offset 2 for zero, then looks up tile type via a coordinate conversion routine.
- `reset_matching_table_entries`: Loops over a table of 16-byte entries starting at a global address, iterating one less than the count stored in a global variable.
- `sum_twelve_bytes_into_register`: Clears d7 then adds each of the 12 consecutive bytes pointed to by a1 (offsets 0 through 11) into d7, producing an 8-bit sum of those bytes.
- `copy_sprite_blocks_to_destination`: Calls an external routine, then two local subroutines to set up state.
- `scan_and_update_scroll_region`: Returns unless a scroll position at offset 8C54 has its low three bits clear.
- `frag_bsr_move_subq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d2, then copies a fixed memory address to d1, then subtracts 5 from d1, then subtracts 4 from d2, then copies 20 to d4, then copies 0 to d7, then calls another routine, then returns.
- `select_pointer_by_game_state`: Checks a global flag; if nonzero it only handles one specific state value.
- `increment_wrapped_global_counter`: If a global flag at one address is nonzero, increments a global counter word and masks it to two bits (values 0–3), storing the result back; otherwise returns the current counter masked to two bits without modifying it.
- `process_joystick_movement_direction`: Reads the joystick port register and determines a movement direction (1 through 4) based on which bits are set, storing it in a global variable after saving the previous direction.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `blit_bitplane_from_pointer_table`: Reads a global count, multiplies by 4 minus 1 for the loop bound, then iterates over an array of 4-byte entries in a0 and a parallel pointer table in a1.
- `parse_level_data_and_initialize`: Reads sequential level parameters from a data stream via pointer, initializes tile grids by writing type values (1 through 4) into bitplane buffers using nested loops with pixel-coordinate scaling, sets scroll boundaries and camera position globals, then calls three sub-initialization routines and conditionally overrides a difficulty or timer global if a level counter exceeds 17.
- `frag_clr_move_subq_andi_lsl_addi_movea`: Short code fragment that clears d0, then copies a fixed memory address to d0, then subtracts 1 from d0, then masks d0 with 15, then shifts d0 left by 2, then adds 37660 to d0, then copies d0 to a0, then copies the memory at a0 to a0, then returns.
- `frag_movea_move_bsr_rts`: Short code fragment that copies 37242 to a2, then copies 39 to d0, then calls another routine, then copies d7 to a fixed memory address, then copies 37226 to a2, then copies 0 to d0, then calls another routine, then copies d7 to a fixed memory address, then returns.
- `scan_entries_and_store_indices`: Clears a counter in d1, saves d0-d1 on the stack, calls another routine to set up a pointer in a1, then loops 25 times checking if the byte at a1 equals 1; when it does, it increments a second counter in d7, stores the current index from d1 as a byte into the buffer pointed to by a2, advances a1 by 40 bytes each iteration, and exits when the counter reaches 25.
- `copy_two_memory_blocks`: Copies 400 longwords from a source at address a fixed address to a destination at a fixed address using post-increment pointers, then copies 32 longwords from a second source at 35154 to a second destination at 35282 in the same manner.
- `process_four_sub_entries_per_group`: Calls an initialization routine, then loads a global count minus 1 as the loop bound.
- `clear_sprite_entry_records`: Computes a pointer into a table by multiplying d1 by 160 and adding an offset derived from bits 4–15 of d2 shifted left by 3, then zeroes six consecutive longwords (24 bytes) at that location.
- `frag_movem_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies an address to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies an address to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_bsr_rts_3`: Short code fragment that saves registers on the stack, then copies an address to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_movea_bsr_rts_4`: Short code fragment that saves registers on the stack, then copies an address to a2, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_repeated_table_entries`: Loops 11 times, saving registers d0–d2 and a2 on the stack each iteration, setting d0 to 11, d7 to 0, and copying a2 into a1 before calling another routine at 16732.
- `frag_movea_move_lsl_subq_clr_dbra_rts`: Short code fragment that copies 35410 to a0, then copies a fixed memory address to d0, then shifts d0 left by 6, then subtracts 1 from d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_mulu_add_movea_adda_rts`: Short code fragment that saves registers on the stack, then multiplies d1 by 40 (unsigned), then adds d0 to d1, then copies 34148 to a1, then adds d1 to a1, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then copies a fixed memory address to a0, then copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `copy_words_to_bitplane_memory`: Copies 4000 iterations of four consecutive words from a source table at a fixed address into chip RAM starting at the address stored in global variable 21936, writing each word at offsets 0, 8192, 16384, and 24576 from a running pointer that advances by 2 bytes per iteration.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `blit_screen_from_bitmaps`: Enables DMA and sets the blitter mask to all-ones, then performs fifteen identical blit operations copying 2530-by-800-pixel regions from a source bitmap at chip address a fixed address plus an offset into a destination buffer pointed to by a global variable.
- `blit_four_bitplane_pairs`: Enables DMA, then configures the blitter to copy four pairs of bitplanes (source from a0, destination from a global pointer) with a size of 50 lines and mode word 6, calling another routine to wait for completion after each pair.
- `deinterleave_bitplane_rows`: Copies 4000 rows of four interleaved words from a global source buffer into a contiguous destination buffer at a fixed address.
- `load_three_files_copy_data`: Calls an open-read-close routine three times, each time setting d6 to a different global data address (offsets an address, an address, and an address from a base), d1 to a buffer address (from offsets 16630, 16642, and 16654), and d3 to 32128.
- `frag_move_jsr_rts_3`: Short code fragment that copies 16664 to d1, then copies an address to d6, then copies 26780 to d3, then calls another routine, then returns.
- `frag_move_jsr_rts_4`: Short code fragment that copies 16676 to d1, then copies an address to d6, then copies 32128 to d3, then calls another routine, then returns.
- `frag_movea_bra`: Short code fragment that copies a7 to a5, then copies an address to a6, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies a7 to a5, then copies an address to a6, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies a7 to a5, then copies an address to a6, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies a7 to a5, then copies an address to a6, then jumps to another point in the code.
- `frag_movea_bra_5`: Short code fragment that copies a7 to a5, then copies an address to a6, then jumps to another point in the code.
- `open_read_and_close_file`: Opens a file using the DOS library with mode 1005 (read) and access key 32066, stores the returned file handle in a global variable, reads from that handle into a buffer pointed to by a1, then closes the file.
- `frag_jsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `create_rename_and_delete_file`: Issues three supervisor trap calls: first creates a file (trap 61) with name and protection arguments from globals, storing the returned handle; then renames it (trap 63) using a second global as the new name; finally deletes the original file entry (trap 62) using the stored handle.
- `frag_move_add_cmp_bne_rts`: Short code fragment that copies a fixed memory address to d1, then adds d0 to d1, then compares d1 with a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies d0 to the stack, then copies d6 to d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_movea_bra_6`: Short code fragment that copies an address to a2, then jumps to another point in the code.
- `shift_and_blend_bitplane_block`: Computes a destination address in a planar buffer by combining row and column indices, then for each of d4 blocks iterates over d7 rows of four words from a source block.
- `shift_or_blend_bitplane_block`: Processes d4 blocks of planar data, each containing d7 rows of four source words.
- `xor_shift_bitplane_block`: Contains two code paths that XOR shifted source data into a planar destination buffer.
- `frag_movea_bra_7`: Short code fragment that copies an address to a2, then jumps to another point in the code.
- `mask_and_or_bitplane_block`: Contains two code paths that blend source data into a planar buffer by ANDing with an inverted OR-mask and then ORing in the source words.
- `clear_globals_and_dispatch`: Clears two global words at offsets 22058 and 22056, calls two subroutines, then checks if the word at offset 22056 equals 1 to branch away; if not, checks if the word at offset 22058 equals 1 to branch elsewhere, otherwise branches to another address; as a fallback it stores 1 into the global at offset 22056 and returns.
- `validate_grid_index_bounds`: Checks whether the sum of d1 and d4 falls within a valid range, branching to three different paths based on whether the result is negative, below 200, or at least 199.
- `frag_cmp_bmi_move_addq_lsl_add_bcc_rts`: Short code fragment that compares d2 with 0, then branches if the last result was negative, then copies d7 to d6, then adds 1 to d6, then shifts d6 left by 4, then adds d2 to d6, then compares d6 with 320, then branches if the carry flag is clear, then returns.
- `copy_blocks_to_table`: Copies d4 blocks of 8 longwords each from consecutive source records pointed to by a1 (each record spaced 160 bytes apart) into a destination table at a fixed global address, using d7 as the inner loop counter for the number of longword pairs copied per block.
- `frag_move_movea_bsr_dbra_rts`: Short code fragment that copies d4 to d5, then copies 21164 to a2, then copies 29164 to a3, then calls another routine, then loops back while counting down d5, then returns.
- `bitwise_and_mask_loop`: ANDs pairs of 32-bit words from the table at a3 into the corresponding words at a2, looping d7+1 times with post-increment pointers.
- `fill_buffer_with_table_data`: Fills a global buffer starting at a fixed address with 32-bit sentinel values (-1) in steps of 8 bytes while a counter in d2 is less than 320, then if the counter reaches or exceeds 320 it computes an offset into a word table and overwrites the last four words written in the buffer with four consecutive words read from that table.
- `fill_buffer_from_table`: Takes a signed value in d2 and writes to a buffer at a fixed global address.
- `frag_move_movea_clr_dbra_rts_3`: Short code fragment that copies d7 to the stack, then copies 29164 to a0, then clears the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_move_movea_dbra_rts`: Short code fragment that copies d7 to the stack, then copies 29164 to a0, then copies an address to the memory at a0 (advancing a0) (2 times in a row), then loops back while counting down d7, then copies the top of the stack to d7, then returns.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies 34148 to a0, then copies 999 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_bsr_move_dbra_rts`: Short code fragment that copies an address to a0, then calls another routine, then copies an address to a0, then copies an address to a1, then copies 7999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_bra_8`: Short code fragment that copies a fixed memory address to a0, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (movea.l) and then falls through into the code that follows, with no return of its own.
- `clear_memory_block`: Clears a block of memory (8192 longwords, from the count loaded into d0) starting at the address in a0 one longword at a time, using a dbra loop counter, and returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (or.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_ror_rts`: Short code fragment that copies a fixed memory address to d7, then rotates d7 right by 2, then returns.
- `frag_move_movea_bra_3`: Short code fragment that copies a0 to the stack, then copies 37285 to a0, then jumps to another point in the code.
- `frag_move_movea_bra_4`: Short code fragment that copies a0 to the stack, then copies 37286 to a0, then jumps to another point in the code.
- `frag_move_movea_bra_5`: Short code fragment that copies a0 to the stack, then copies 37287 to a0, then jumps to another point in the code.
- `frag_move_movea_bra_6`: Short code fragment that copies a0 to the stack, then copies 37288 to a0, then jumps to another point in the code.
- `add_byte_with_carry_chain`: Adds the low byte of d0 to a global byte at a fixed address.
- `refresh_display_tiles_and_scroll_state`: Loops 7 times reading a byte from a table at a global address into d7, then calls a tile-copy routine with incrementing source offsets of 9 bytes each.
- `frag_cmp_bcs_move_rts`: Short code fragment that compares d7 with 9, then branches if the carry flag is set, then copies 9 to d7, then returns.
- `frag_cmp_bcs_move_rts_2`: Short code fragment that compares d0 with 64, then branches if the carry flag is set, then copies 64 to d0, then returns.
- `copy_sprite_tiles_to_bitplane`: Reads a global index, calls another routine to transform it, computes a source address from a tile data table based on the result, then copies four rows of sixteen words each into a bitplane destination at offsets 0, 8192, 16384, and 24576.
- `frag_move_movea_bsr_rts`: Short code fragment that copies 224 to d2, then copies 1 to d1, then copies 7 to d4, then copies 5 to d7, then copies an address to a1, then calls another routine, then returns.
- `wrap_counter_and_draw_tiles`: Divides a global counter by the value in d7 using unsigned division, stores the quotient back into the global as a 16-bit word, and if the remainder is zero calls another routine then draws tiles via a blit routine with eight columns.
- `wrap_second_counter_draw_tiles`: Performs the same divide-and-wrap logic on a different global counter using unsigned division by d7, storing the quotient back and checking the remainder.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 1 to d1, then copies d0 to d2, then copies 8 to d4, then copies 0 to d7, then calls another routine, then returns.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 8 to d4, then copies 0 to d7, then calls another routine, then returns.
- `frag_clr_move_cmp_beq_movem_bsr_addi_br`: Short code fragment that clears d7, then copies the memory at a0 (advancing a0) to d7, then compares d7 with 0, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 9 to d0, then jumps to another point in the code.
- `dispatch_on_character_code`: Compares d7 against several constant values (32, 95, 163, 36) and branches to different handlers for each match; if d7 is at most 57 it subtracts 48 from d7, otherwise it subtracts 55, then loops back to re-dispatch; for other values above 57 it sets d7 to 36, 37, or 38 and loops back; one path calls another routine, copies d0 to d2, sets d4 to 8, clears d7, and calls a third routine before returning.
- `frag_move_movem_bsr_addi_addq_dbra_rts`: Short code fragment that copies 15 to d7, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 9 to d0, then adds 1 to a0, then loops back while counting down d7, then returns.
- `parse_byte_and_convert_digit`: Clears d7, loads a byte from the address in a0 into d7, then compares it against 32 and branches if equal.
- `frag_move_movem_bsr_addi_addq_dbra_rts_2`: Short code fragment that copies 7 to d7, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 9 to d0, then adds 1 to a0, then loops back while counting down d7, then returns.
- `frag_clr_move_bsr_rts`: Short code fragment that clears d7, then copies the memory at a0 to d7, then calls another routine, then copies d0 to d2, then copies 8 to d4, then clears d7, then calls another routine, then returns.
- `loop_read_bytes_until_null`: Clears d7, loads a byte from the address in a0 with post-increment into d7, then checks if it is zero and branches away if so; otherwise it saves registers on the stack, calls another routine, restores registers, adds 9 to d0, and branches back to repeat the loop.
- `frag_cmp_beq_bls_bra`: Short code fragment that compares d7 with 32, then branches if the last result was zero, then compares d7 with 57, then branches if the comparison was lower or same (unsigned), then jumps to another point in the code.
- `frag_bsr_move_clr_rts`: Short code fragment that calls another routine, then copies d0 to d2, then copies 8 to d4, then clears d7, then calls another routine, then returns.
- `frag_subi_bra_2`: Short code fragment that subtracts 48 from d7, then jumps to another point in the code.
- `frag_subi_bra_3`: Short code fragment that subtracts 55 from d7, then jumps to another point in the code.
- `frag_clr_move_lsl_addi_movea_rts`: Short code fragment that clears d5, then copies d7 to d5, then shifts d5 left by 2, then adds 19110 to d5, then copies d5 to a1, then copies the memory at a1 to a1, then returns.
- `draw_two_tile_blocks`: Calls a tile blit routine twice: first with destination offset 64, column 10, 15 rows, and 5 blocks from one source address, then with destination offset 176, column 10, 15 rows, and 4 blocks from a different source address.
- `draw_tiles_and_display_text`: Calls the tile blit routine twice with the same parameters as another routine (offsets 64 and 176), then calls a text display routine twice: first to render a string at position x=84, y=32, and second to render another string at position x=30, y=50.
- `compare_and_sort_name_entries`: Clears a global flag at offset 91EA, then loops 9 times comparing bytes from two eight-byte entry tables starting at offsets 9214 and 91A2.
- `handle_keyboard_input_for_text_entry`: Clears a 16-byte buffer to spaces and two counters, then reads the CIA joystick data register twice.
- `compute_offset_call_blit_twice`: Reads a 16-bit global value into d2, multiplies it by 9 and adds 30 to form an offset, sets d1 to 49, d4 to 10, clears d7, loads a source pointer into a1, then calls the masked-tile blit routine.
- `clear_screen_row_block`: Checks a global flag; if it equals 1, branches to another routine.
- `frag_move_movea_movem_bsr_adda_dbra_rts`: Short code fragment that copies 9 to d0, then copies 37484 to a0, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 16 to a0, then loops back while counting down d0, then returns.
- `compare_strings_and_copy_name`: Compares bytes from two pointers in a loop of 7 iterations; if they differ it stores the difference-derived value into a global, then copies 8 bytes from one global buffer to another via a precomputed source address.
- `frag_move_movea_movem_bsr_addq_dbra_rts`: Short code fragment that copies 9 to d1, then copies 37396 to a0, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then adds 8 to a0, then loops back while counting down d1, then returns.
- `frag_move_sub_mulu_addi_bsr_rts`: Short code fragment that copies 54 to d0, then copies 9 to d2, then subtracts d1 from d2, then multiplies d2 by 10 (unsigned), then copies d2 to d1, then adds 80 to d1, then calls another routine, then returns.
- `load_sound_samples_from_file`: Calls a file-reading subroutine twenty times in sequence, each time passing a different destination buffer address, source offset into the data, and byte count.
- `open_read_close_file`: Calls three DOS library functions through the graphics library base pointer: first opens a file using a handle value of 1006 in d2, saves the returned file handle to a global variable, then reads data into memory using that handle, and finally closes the file.
- `frag_move_dbra_bclr_rts`: Short code fragment that copies 50 to a fixed memory address, then copies 2 to a fixed memory address, then copies 500 to d0, then loops back while counting down d0, then clears bit 0 of a fixed memory address, then returns.
- `frag_move_jsr_rts_5`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies an address to a fixed memory address, then copies 64 to a fixed memory address, then copies 640 to a fixed memory address, then copies 447 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 4 to a fixed memory address, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_rts_6`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 61348 to a fixed memory address, then copies 64 to a fixed memory address, then copies 1536 to a fixed memory address, then copies 221 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 4 to a fixed memory address, then returns.
- `frag_move_jsr_rts_7`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 64420 to a fixed memory address, then copies 64 to a fixed memory address, then copies 768 to a fixed memory address, then copies 560 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 4 to a fixed memory address, then returns.
- `frag_move_jsr_rts_8`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 66020 to a fixed memory address, then copies 64 to a fixed memory address, then copies 5760 to a fixed memory address, then copies 221 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 24 to a fixed memory address, then returns.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_jsr_rts_9`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 77620 to a fixed memory address, then copies 64 to a fixed memory address, then copies 2688 to a fixed memory address, then copies 221 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 4 to a fixed memory address, then returns.
- `frag_move_jsr_rts_10`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 83020 to a fixed memory address, then copies 64 to a fixed memory address, then copies 6528 to a fixed memory address, then copies 447 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 90 to a fixed memory address, then returns.
- `frag_move_jsr_rts_11`: Short code fragment that copies 1 to a fixed memory address, then calls another routine, then copies 96120 to a fixed memory address, then copies 64 to a fixed memory address, then copies 6656 to a fixed memory address, then copies 447 to a fixed memory address, then copies 33026 to a fixed memory address, then copies 90 to a fixed memory address, then returns.
- `frag_move_jsr_rts`: Short code fragment that copies 91192 to a fixed memory address, then copies 32148 to a fixed memory address, then calls another routine, then returns.
- `frag_move_jsr_rts_2`: Short code fragment that copies 91192 to a fixed memory address, then copies 32148 to a fixed memory address, then calls another routine, then returns.
- `frag_btst_bne_jsr_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `initialize_audio_dma_channels`: Calls a setup subroutine, disables DMA via DMACON, sets all four audio channel period registers to 12, writes interrupt enable and request masks with bit 15 set, initializes per-channel length globals to 288 and counter globals to zero, copies a pointer from one global to another, re-enables DMA with bit 15 set, reads a byte through a global pointer into another global, and sets bit 0 of a status byte.
- `install_interrupt_handler_vectors`: Writes 1920 to the INTENA register to enable specific interrupt bits, then calls exec SetIntVector four times to install handlers for interrupt slots 7 through 10 (Blitter, Audio CPU, Disk DMA, and Software level 1), each pointing to a separate handler routine in memory.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `frag_btst_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_tst_beq_jsr_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `update_audio_channel_registers`: Reads a pointer to a 16-byte channel descriptor structure from a global variable, validates all four 16-bit entries are not -1, then for each of the four Amiga audio channels checks whether the volume byte is zero or 254 and skips accordingly.
- `frag_clr_move_bclr_bra`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address (2 times in a row), then clears bit 0 of a fixed memory address, then jumps to another point in the code.
- `frag_move_movea_bra_7`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies a fixed memory address to a1, then jumps to another point in the code.
- `frag_move_btst_beq_clr_bset_rts`: Short code fragment that copies 128 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `frag_move_btst_beq_clr_bset_rts_2`: Short code fragment that copies 256 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `frag_move_btst_beq_clr_bset_rts_3`: Short code fragment that copies 512 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `frag_move_btst_beq_clr_bset_rts_4`: Short code fragment that copies 1024 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then sets bit 0 of a fixed memory address, then returns.
- `frag_move_dbra_rts_3`: Short code fragment that copies 336 to d0, then loops back while counting down d0, then returns.
- `parse_audio_channel_zero_parameters`: Calls another routine first, then clears bit 0 of a global byte.
- `parse_audio_channel_one_parameters`: Calls another routine first, then clears bit 1 of a global byte.
- `parse_audio_channel_two_parameters`: Calls another routine first, then clears bit 2 of a global byte.
- `parse_audio_channel_three_parameters`: Calls another routine to set up d0, clears bit 3 of a global flag byte, then reads two bytes from the buffer at a1 offset 6 and 7.
- `check_byte_mask_and_exit`: Initializes d3 to zero and d0 to one, then advances a3 by eight bytes and reads a byte from it masked with 63 into d3.
- `extract_volume_from_buffer`: Reads the byte at offset 1 from a3, masks its low nibble minus 1 doubled as an index into a word table to load a volume value into d7.
- `frag_asl_move_movea_muls_rts`: Short code fragment that shifts d7 left by 1, then copies a0 to the stack, then copies a fixed memory address to a0, then copies the memory at a0 to d3, then copies the top of the stack to a0, then multiplies d0 by d3 (signed), then returns.
- `compute_audio_sample_division`: Calls a table-scanning routine that returns a nonzero count in d0; if zero it exits immediately.
- `compute_channel_zero_audio_timing`: Loads a pointer from offset 10 of a1 into a3, calls a table-scanning routine, and exits if the returned count in d0 is zero.
- `compute_audio_sample_division_2`: Loads a pointer from offset 12 of a1 into a3, calls a table-scanning routine, and if the returned count in d0 is nonzero sets bit 2 of a global status byte and stores one into a global timer word.
- `compute_channel_two_audio_timing`: Loads a pointer from offset 14 of a1 into a3, calls a table-scanning routine, and exits if the returned count in d0 is zero.
- `update_active_audio_channels`: Tests bits 0 through 3 of a global status byte and conditionally calls one of four audio period update subroutines for each channel.
- `update_audio_channel_zero_period`: Adds a delta from a global word to the period accumulator for audio channel zero, then adds an increment to a running total.
- `update_audio_channel_one_period`: Adds a delta from a global word to the period accumulator for audio channel one, then adds an increment to a running total.
- `update_audio_channel_two_period`: Adds a delta from a global word to the period accumulator for audio channel two, then adds an increment to a running total.
- `update_audio_channel_three_period`: Adds a delta from a global word to the period accumulator for audio channel three, then adds an increment to a running total.
- `conditionally_enable_audio_interrupt_zero`: Writes 32896 to INTENA enabling interrupts for bits 7 and 15, calls another routine, then extracts a bit index from byte offset 1 of the structure in a1 by masking with 240 and shifting right four bits twice.
- `conditionally_enable_audio_interrupt_one`: Writes 33024 to INTENA enabling interrupts for bits 8 and 15, calls another routine, then extracts a bit index from byte offset 3 of the structure in a1 by masking with 240 and shifting right four bits twice.
- `conditionally_enable_audio_interrupt_two`: Writes 33280 to INTENA enabling interrupts for bits 9 and 15, calls another routine, then extracts a bit index from byte offset 5 of the structure in a1 by masking with 240 and shifting right four bits twice.
- `frag_move_jsr_andi_lsr_btst_beq_rts`: Short code fragment that copies 33792 to a fixed memory address, then calls another routine, then copies the memory at an offset from a1 to d7, then masks d7 with 240, then shifts d7 right by 2, then copies a fixed memory address to d0, then tests bit d7 of d0, then branches if the last result was zero, then copies 1024 to a fixed memory address, then returns.
- `build_offset_table_from_widths`: Loops sixteen times, reading 16-bit width values from a source table pointed to by a1 and writing cumulative offset entries into a destination buffer at a global address.
- `frag_move_bra_3`: Short code fragment that copies 50 to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 0 of a fixed memory address, then copies 15 to a fixed memory address, then copies 1920 to a fixed memory address, then returns.

### Burger Man (1991)(Byte Back)[cr QTX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_exception_vector_and_trap`: Loads the address of a routine from a fixed location into an absolute memory address at offset 80 decimal, then executes a software trap number 0 and returns.
- `initialize_graphics_and_wait_for_input`: Calls multiple initialization subroutines for graphics hardware, disables and re-enables interrupts and DMA, clears a large block of chip memory starting at address 38000 by writing zero long-words in a loop, sets up coprocessor lists, then repeatedly polls CIAA_PRA bit 6 waiting for it to clear before calling another routine.
- `handle_interrupt_request_timing`: Checks a flag in a global variable; if set, decrements a counter and when it reaches zero clears the flag.
- `compute_transform_matrix_coefficients`: Copies six words from two source tables into a local buffer, then performs a series of fixed-point multiplications (multiply, shift left by six, swap, sign-extend) on pairs of those values to compute cross-product and dot-product terms.
- `project_vertices_with_matrix`: Loops over groups of three 16-bit vertex coordinates from a source buffer, multiplying each group by nine transform coefficients using fixed-point multiply and accumulate.
- `disable_interrupts_and_save_state`: Calls exec.Forbid to prevent task switching, then writes three bytes to the CIAA PRB port register.
- `initialize_graphics_system`: Initializes graphics hardware registers by setting interrupt and DMA control bits, opens a library using system calls, and configures coprocessor pointers for graphics operations.
- `initialize_bitplane_display_lists`: Writes initial header words to two chip-memory buffers, then loops one hundred thirty-nine times filling each with identical long-word display data.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with 15168, then branches if the last result was not zero, then returns.
- `compute_transform_matrix_and_copy_bitmap`: Initializes a scale factor of 64 and computes nine transform coefficients through repeated halving and fixed-point multiplication by 130, calling projection subroutines three times per iteration.
- `frag_move_add_asr_rts`: Short code fragment that copies the memory at a2 to d4, then adds the memory at a3 to d4, then shifts d4 right by 1, then adds d0 to d4, then copies d4 to the memory at a1, then returns.
- `frag_move_beq_mulu_lsr_rts`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then multiplies d0 by a fixed memory address (unsigned), then shifts d0 right by 8, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns, then copies 17747 to a fixed memory address, then returns.
- `compute_clamped_negated_value`: Calls another routine twice, masking the first result to 12 bits and saving it in d1.
- `initialize_coordinate_and_color_tables`: Builds a 64-by-64 grid of three-word entries at chip RAM address a fixed address by reading source words from a fixed address, dividing each by 6, clamping to a minimum of -100, adding -500, and writing x/y pairs with incrementing coordinates.
- `clear_blt_buffer_and_process_entries`: Clears a block of chip memory starting at address 38000 by writing zero long-words in a loop of 3072 iterations, then loads seven words from a global area into registers d0 through d6.
- `validate_and_set_collision_parameters`: Reads two pairs of coordinates from a pointer in a2 indexed into a table via a3, validates each coordinate against range bounds (x: 15 to 628, y: 4 to 143), then computes the bounding box difference between the two objects.
- `render_character_sprite_from_font_data`: Reads a pointer to a string descriptor from a global variable, then loops up to 75 times copying one byte per iteration into eight planar bitmaps at offsets 0, 80, 160, 240, 320, 400, 480, and 560 of the current character cell.
- `frag_movea_cmpi_bne_move_rts`: Short code fragment that copies a fixed memory address to a1, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then returns.
- `clear_sprite_cell_planes`: Loops 75 times, clearing eight bytes at offsets 0, 80, 160, 240, 320, 400, 480, and 560 from the address in a1, then increments a1 by 1 each iteration.
- `parse_string_table_into_descriptors`: Initializes a source pointer to a fixed address and a destination pointer to a fixed address, then loops up to 16 times.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### Burger Man (1991)(Byte Back)[cr QTX].adf:preload#unpacked

- `initialize_game_and_install_handlers`: Installs a trap-14 handler by storing its address into the vector at offset 128 of the custom chip register base, then calls an initialization routine.
- `compute_affine_transform_matrix`: Copies six words from two source tables into a local buffer, then performs a 2D affine transformation by multiplying pairs of these values together using muls with intermediate shifts and sign extensions.
- `transform_vertices_and_configure_display`: Loops through triples of 16-bit coordinates from a source table, applies a 3x3 matrix multiplication using coefficients from a separate table, divides by a computed scale factor, and writes two transformed 16-bit results to an output buffer.
- `initialize_blitter_coprocessor_lists`: Writes fixed 32-bit control words to two chip RAM buffers at a fixed address and a fixed address, forming blitter instruction lists with header values, repeated fill patterns of a fixed address and a fixed address over 139 iterations, and terminator words.
- `frag_lea_clr_cmpa_bne_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then compares a0 with 15168, then branches if the last result was not zero, then returns.
- `build_recursive_subdivision_pattern`: Initializes a global to 4095 and d5 to 64, then enters a loop that halves d5 each iteration while calling two subroutines three times per pass with computed offsets derived from d5 and small constants.
- `frag_move_add_asr_rts_2`: Short code fragment that copies the memory at a2 to d4, then adds the memory at a3 to d4, then shifts d4 right by 1, then adds d0 to d4, then copies d4 to the memory at a1, then returns.
- `update_vertical_scroll_speed`: Reads the VHPOSR register in a loop until it is nonzero, then multiplies it by a global 16-bit value and shifts right by 8.
- `compute_clamped_scroll_offset`: Saves d1 on the stack, calls a vertical scroll speed routine twice to get two values, masks the first result to 12 bits and stores it in d1.
- `generate_tile_coordinate_tables`: Builds a 64-by-64 grid of three-word entries at chip address a fixed address by reading source words from a fixed address, dividing each by 6, clamping the result to a minimum of -100, and adding an offset of -500; terminates each row with sentinel value 30583.
- `clear_bitplane_and_init_blt`: Clears 3072 longwords at chip memory a fixed address, then loads seven words from a global data table into registers d0 through d6 and initializes the blitter: sets BLTAFWM to -1, BLTCMOD and BLTDMOD each to 80, and writes -32768 as a longword at offset 114 of the custom chip register block.
- `validate_and_compute_collision_direction`: Reads two pairs of 16-bit coordinates from tables indexed via pointers in a2 and a3, validates each coordinate against range bounds (y between 4 and 143, x between 15 and 627), returns early if any check fails.
- `decode_character_string_to_planar_bitmap`: Reads a pointer and length from a global descriptor; if the pointer equals a specific sentinel value it writes 450 to a global and returns.
- `clear_bitmap_rows_or_reset_pointers`: Checks a global flag at a fixed address; if it equals 1, resets two global pointers to fixed addresses (a fixed address and a fixed address) and returns.
- `measure_string_lengths_into_table`: Resets two global pointers to fixed addresses (a fixed address and a fixed address), then loops up to 16 times.
