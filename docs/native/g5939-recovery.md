# Game 5939 (thunderstrike (1990)(millennium)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05939). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (914232 top-level bytes in 8 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 117 of 117 named (0 author symbols), 117 of 117 described (58 by rule, 47 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 459 of 459 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 43520 bytes, 26 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1657 of 1657 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3616 |
| code | 5788 |
| data | 890484 |
| padding | 8 |
| unused | 14336 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Thunderstrike (1990)(Millennium)[cr].adf:bootblock | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 974 | 55 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 338 | 24 |
| Thunderstrike (1990)(Millennium)[cr].adf bytes 41472-69120 (code never loaded by a reference run) | 1 | 266 | 25 |
| Thunderstrike (1990)(Millennium)[cr].adf bytes 71680-87552 (code never loaded by a reference run) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 4 |

## Cases handled

- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: custom-format (non-DOS) disk, 1730 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 229 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 230 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: bytes 41472-69120 look like code no run loaded: recovered position-independently (load address unknown)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: bytes 71680-87552 look like code no run loaded: recovered position-independently (load address unknown)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: 2 logged loads cover 43520 bytes of the image
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: 1 track-loaded blocks found in recovered runtime segments and classified through them
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 2-73 (bytes 1024-37888) outside the filesystem hold data, not code (opcode density 0.057, entropy 6.06)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 172-1369 (bytes 88064-701440) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.70)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 1374-1382 (bytes 703488-708096) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.05)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 1385-1539 (bytes 709120-788480) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.75)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 1545-1561 (bytes 791040-799744) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.59)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 1565-1572 (bytes 801280-805376) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.93)
- thunderstrike (1990)(millennium)[cr]/Thunderstrike (1990)(Millennium)[cr].adf: blocks 1575-1759 (bytes 806400-901120) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.51)
- RAMSCAN: 5 confirmed routine segment(s) from the run-end RAM image, 216 bytes, added as run-time units
- 2 never-loaded region(s), 43520 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Thunderstrike (1990)(Millennium)[cr].adf:bootblock

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `detect_fire_button_transitions`: Calls another routine to accumulate joystick deltas, then reads CIAA_PRA bit 6 and a global word bit 10 to detect fire button press and release transitions for two buttons, setting corresponding global flag bytes to 255 on each detected edge.
- `accumulate_joystick_deltas`: Reads the JOY0DAT register, computes the horizontal and vertical byte-wise differences from a stored previous value, and accumulates each delta into a global position variable.
- `frag_cmp_beq_rts`: Short code fragment that compares d0 with a fixed memory address, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was zero, then compares d0 with a fixed memory address, then returns.
- `compare_byte_against_table`: Pushes the current value of a0 onto the stack, loads a pointer to a four-byte lookup table, and compares the low byte of d0 against each entry in sequence.
- `frag_move_bsr_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then returns.
- `calculate_bitmask`: Performs bitwise operations on a global variable to generate a new word value.
- `frag_clr_move_bsr_bne_ori_bra`: Short code fragment that clears d1, then copies 50 to d0, then calls another routine, then branches if the last result was not zero, then merges 1 into d1, then jumps to another point in the code.
- `build_input_bitmask_from_tests`: Calls another routine four times with byte values 49, 39, 24, and 64 in d0.
- `handle_vblank_interrupt`: Clears the VBlank interrupt request, increments three global byte counters, calls a sub-routine and detects fire button transitions via another routine.
- `frag_move_andi_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 16374, then copies d0 to a fixed memory address (2 times in a row), then copies the top of the stack to d0, then returns from the exception.
- `store_values_into_indexed_tables`: Uses the low byte of a0 as an index and stores three 16-bit values into separate global tables: the value from d4 into one table, the value from d1 into a second table, and the high byte of a0 (extracted via mask and shift) into a third table.
- `compute_triangle_vertices_and_draw`: Calls another routine three times with d0 set to 0, 100, and negative 100, storing the resulting coordinate pairs from d4 and d5 into six global variables.
- `frag_sub_addi_jsr_moveq_asr_rts`: Short code fragment that subtracts a location in the code from d0, then adds 128 to d0, then calls another routine, then loads 11 into d0, then shifts d4 right by d0, then shifts d5 right by d0, then adds 224 to d4, then adds 48 to d5, then returns.
- `select_parameters_by_flags`: Loads default values of 124 into d4 and 1 into d1.
- `frag_move_beq_tst_addi_moveq_lea_bra`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then adds 48 to d0, then copies d0 to a fixed memory address, then copies 639 to d4, then loads 10 into d1, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `draw_four_corner_rectangles`: Calls an initialization routine with d6 set to 3, then draws four rectangles by calling a graphics routine four times with corner coordinates derived from base values 212 and 236 offset by plus or minus 24 in each axis; afterward it reads a counter from a global word and conditionally adjusts a position using two byte offsets from a table.
- `increment_counter_and_compute_offsets`: Increments a counter in d6 by one, clamping it to negative 40 if it drops below that threshold.
- `draw_cockpit_instrument_panel`: Reads a difficulty or mode byte from a global variable and, for each of three possible values (less than zero, equal to zero, greater than or equal to one), draws a different set of cockpit instrument shapes by calling a sprite-drawing routine with computed screen coordinates.
- `check_and_set_flag_word`: Tests bit 0 of d0, then compares two PC-relative global words for equality and checks that a third global byte is below decimal 16; if both conditions hold and a flag byte at offset 0 in chip RAM is zero, it loads another global word, adds decimal 32, masks with decimal 192, calls a subroutine, and if the result is nonzero stores it into a second chip-RAM word and sets the flag byte to 1 while clearing a global word.
- `frag_tst_beq_bne_jsr_clr_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then clears a fixed memory address, then copies 256 to a fixed memory address, then returns.
- `conditionally_negate_and_xor_value`: Reads a word from a PC-relative address, branches if zero, then loads another word into d1; if the first value is negative it negates d1 and adds it to d0, XORs the result into d2, and conditionally shifts a longword at an absolute address right by one bit.
- `frag_moveq_move_lsr_rts`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address, then copies d0 to d7, then shifts d7 right by 8, then copies d7 to a fixed memory address, then returns.
- `frag_move_rol_andi_and_rts`: Short code fragment that copies d0 to d1, then rotates d1 left by 2, then masks d1 with 3, then copies a location in the code to d1, then masks d1 with a location in the code, then returns.
- `rotate_and_apply_bitplane_masks`: Calls another routine, masks the lower four bits of d0, rotates a constant value of 65280 right by that amount to produce a mask and its complement.
- `loop_apply_bitplane_masks_rows`: Calls another routine, masks the lower four bits of d0, then shifts 32768 right by that amount to produce a single-bit mask and its complement.
- `compute_indexed_element_address`: Masks d0 with 240, shifts right by 3 to get an index, then multiplies d1 by 7 and shifts left by 3.
- `update_scroll_position_variables`: Reads a signed byte from a global variable, clamps it to zero if negative, and stores derived values into several globals including doubling another global and conditionally setting a value to 4 based on bit 0 of a hardware register.
- `frag_move_andi_add_addi_lsl_rts`: Short code fragment that copies d1 to a fixed memory address, then masks d1 with 65535, then adds d1 to a fixed memory address, then adds 32 to a fixed memory address, then shifts d1 left by d2, then copies d1 to a fixed memory address, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 0 into d0, then copies 44 to d7, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `accumulate_deltas_into_totals`: Adds six pairs of 32-bit global delta values into corresponding accumulator globals at two separate sets of offsets, then clears all six source delta variables to zero.
- `conditionally_reset_accumulators`: Reads a 16-bit global variable and divides it by 10 unsigned; if the remainder is zero (checked via the swapped quotient), clears six 32-bit accumulator globals at offsets starting from the ones used in the accumulation routine.
- `compute_normalized_ratios_for_pairs`: Repeatedly loads pairs of long values from consecutive global variables starting at offset 5840, sometimes adding earlier pairs to later ones, calls another routine with each pair in d0 and d1 while loading a format string address into a1, then stores the resulting word from d4 into successive output locations from offset 5848 through 5928; performs nine such load-compute-store cycles before returning.
- `normalize_ratio_and_format`: Checks that both d0 and d1 are positive and non-zero, then doubles both values in a loop until either becomes negative to normalize the ratio.
- `format_number_with_padding`: Writes two spaces and two '0' characters into the buffer pointed to by a1, then converts the 16-bit value in d4 into up to four ASCII digit characters using repeated division by decreasing powers of ten.
- `frag_addi_cmpi_bne_addq_move_clr_swap_d`: Short code fragment that adds 48 to d0, then compares the memory at a1 with 46, then branches if the last result was not zero, then adds 1 to a1, then copies d0 to the memory at a1 (advancing a1), then clears d0, then swaps the halves of d0, then divides d1 by 10 (unsigned), then loops back while counting down d5, then returns.
- `format_number_right_aligned`: Writes three spaces and one '0' character into the buffer at a1, then converts the 16-bit value in d4 into up to four ASCII digit characters by repeated division by decreasing powers of ten.
- `frag_addi_move_clr_swap_divu_dbra_rts`: Short code fragment that adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then clears d0, then swaps the halves of d0, then divides d1 by 10 (unsigned), then loops back while counting down d5, then returns.
- `poll_status_bytes_until_nonzero`: Reads a 16-bit count from d0, multiplies it by 50 minus one to get an iteration count, then loops calling another routine and checks three consecutive global status bytes for nonzero values.
- `frag_andi_move_rts`: Short code fragment that masks d0 with 7967, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (clr.l) and then falls through into the code that follows, with no return of its own.
- `frag_move_bra`: Short code fragment that copies a location in the code to d2, then jumps to another point in the code.
- `convert_number_and_parse_lines`: Converts a 32-bit value in d0 into a four-digit decimal ASCII string at a fixed buffer address by repeatedly dividing by decreasing powers of ten, then calls another routine and stores the result.
- `parse_text_buffer_line_by_line`: Reads bytes from the buffer in a0 in a loop, setting a global flag to indicate non-null data.
- `frag_bsr_addq_dbra_rts`: Short code fragment that calls another routine, then adds 1 to a fixed memory address, then loops back while counting down d5, then returns.
- `clear_bitmap_rows_from_pattern`: Computes a source address by subtracting 32 from d0, shifting left by 5, and adding to a base table address.
- `frag_move_btst_bne_clr_bra`: Short code fragment that copies d1 to the memory at a2, then tests bit 1 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_2`: Short code fragment that copies d1 to the memory at an offset from a2, then tests bit 2 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_3`: Short code fragment that copies d1 to the memory at an offset from a2, then tests bit 3 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_4`: Short code fragment that copies d1 to the memory at an offset from a2, then tests bit 4 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lea_dbra_rts`: Short code fragment that copies d1 to the memory at an offset from a2, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d3, then loads the address of the memory at an offset from a2 into a2, then returns.
- `parse_buffer_into_two_tables`: Calls another routine to set up a base address, stores an absolute address into a global pointer, pushes the buffer pointer and a counter onto the stack, calls a line-parsing routine with those arguments, restores the counter and writes it back to two global words, then calls the setup routine again with a second absolute address and adjusts the pointer by the offset returned in d2.
- `parse_buffer_lines_with_counter`: Reads bytes from a buffer pointed to by a0 in a loop controlled by d5.
- `blend_bitmap_rows_with_pattern`: Computes a source address from d0 by subtracting 32, shifting left by 5, and adding to a base table.
- `mask_and_store_coordinate_pair`: Masks d0 with 7967 to keep only the low 5 bits of each half-word and stores the result into a global variable, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_audio_channel_periods`: Sets interrupt enable mask to 1920, then loops over four audio channels calling update_audio_channel_period for each with stride 44 bytes, and conditionally calls process_channel_command_byte on a second set of channels when a carry flag is set from an accumulator at offset 182.
- `step_channel_countdown_table`: Decrements a per-channel countdown byte; when it reaches zero it reads the next duration from a table, ending the step if that value is zero.
- `update_audio_channel_period`: Computes a frequency divisor for an audio channel by combining base period values with vibrato and glide offsets, then writes the resulting 16-bit value to the channel's hardware period register at offset 6 in the custom chip registers.
- `reset_audio_dma_channels`: Clears five specific memory locations that track channel states at offsets 40, 84, 128, 172 from a base address and one nearby location, then writes control values to the ADKCON and DMACON hardware registers to disable multiple DMA channels and reset audio settings.
- `advance_pattern_sequence_index`: Reads a byte from offset 1 of the structure in a0, adds decimal 2, and compares it against the byte at offset 6; if they differ it branches away, otherwise it reads the byte at offset 7 and the word at offset 4, sums them to index into a table via a3, stores the original byte back to offset 1, and branches to a shared exit path.
- `frag_move_bra_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 5 of the memory at a0, then sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bset_bra_2`: Short code fragment that sets bit 5 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_clr_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then sets bit 2 of the memory at a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_add_bset_bra`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then adds d0 to d0, then copies d0 to the memory at an offset from a0, then sets bit 6 of the memory at a0, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bset_bra_3`: Short code fragment that sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at a0, then jumps to another point in the code.
- `frag_move_ext_andi_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then sign-extends d1, then masks d1 with 32895, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `process_channel_command_byte`: Decrements a countdown byte at offset 19 of the structure in a0 and returns if nonzero; otherwise masks the flags byte with decimal 80, reads successive command bytes from a data buffer indexed by a word offset at offset 2, and dispatches each byte through a jump table to store values into fields such as offsets 15, 20, or 27 while updating the buffer pointer and countdown.
- `frag_move_bra_5`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code.
- `frag_subq_beq_movea_adda_bra_suba_move`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was zero, then copies a3 to a1, then adds the memory at an offset from a0 to a1, then jumps to another point in the code, then subtracts a3 from a1, then copies a1 to the memory at an offset from a0, then adds a3 to a1, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 2 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a3, then jumps to another point in the code, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `update_channel_state_flags`: Tests bit 5 of the byte at offset 40 of the structure in a0 and, if clear, sets byte 41 to 2, writes byte 43 to the DMACON register, copies byte 20 to offset 19, stores the difference between a1 and a3 as a word at offset 2, then returns; otherwise it tests bits 3 and 7 of the structure in a0 to increment or decrement the byte at offset 22.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a2, then copies an indexed entry from a2 to d0, then copies an indexed entry from a2 to d1, then copies d0 to the memory at an offset from a0, then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then returns.
- `update_channel_sample_pointer_length`: For a channel whose start delay is running, it counts the delay down, clamps a negative offset to zero on expiry, and writes the sample pointer and word length into the channel's audio hardware slot, then writes a DMA control value.

### Thunderstrike (1990)(Millennium)[cr].adf bytes 41472-69120 (code never loaded by a reference run)

- `check_four_global_bytes`: Compares d0 against four consecutive bytes in global memory starting at an absolute address, branching to another routine if any match is found, otherwise returning without action.
- `tiny_st_movea_rts`: Small routine of 3 instructions that sets -(a0) to all ones, then copies (a7)+ to a0, then returns.
- `calculate_bitmask_2`: Performs bitwise operations on a global variable to generate a new word value.
- `build_input_bitmask_from_tests_2`: Calls another routine four times with byte values decimal 49, 39, 24, and 64 in d0; each time that call returns zero a different bit (1, 2, 3, or 4) is set in d1 via ori, and after all four tests bit 4 is unconditionally set with bset before the final mask is moved to d0 and returned.
- `store_word_to_three_tables`: Extracts the low byte of a0 as an index and stores d4 into one table, d1 into a second table, and the high byte of a0 into a third table, each indexed by that same low-byte value.
- `frag_move_rol_andi_and_rts_2`: Short code fragment that copies d0 to d1, then rotates d1 left by 2, then masks d1 with 3, then copies a location in the code to d1, then masks d1 with a location in the code, then returns.
- `frag_or_and_lea_dbra_rts`: Short code fragment that merges d1 into the memory at a3 (advancing a3), then merges d1 into the memory at an offset from a3, then masks the memory at an offset from a3 with d0 (2 times in a row), then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d4, then returns.
- `compute_indexed_element_address_2`: Masks d0 with 240 and shifts right by 3 to form a base offset, computes d1 multiplied by 9 then shifted left by 3 as a secondary offset, adds them together, and loads the resulting address from a5 plus that combined index into a3.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `normalize_ratio_and_format_2`: Validates that the denominator in d1 is positive and the numerator in d0 is non-negative, then doubles both values until either overflows into the sign bit.
- `format_integer_with_leading_zeros`: Initializes a five-character buffer at a1 with two spaces followed by ASCII zeros, then converts the unsigned 16-bit value in d4 into decimal digits by repeatedly dividing by decreasing powers of ten.
- `format_digit_pair_to_buffer`: Adds decimal 48 to d0 to convert it to an ASCII digit, checks whether the byte at a1 is a period (decimal 46) and if so advances a1 by one before storing the digit; then clears d0, divides d1 unsigned by 10 using divu, and loops back via dbra on d5 to process additional digits.
- `frag_divu_tst_beq_or_bne_addq_bra`: Short code fragment that divides d0 by d1 (unsigned), then tests d5, then branches if the last result was zero, then merges d0 into d2, then branches if the last result was not zero, then adds 1 to a1, then jumps to another point in the code.
- `frag_addi_move_clr_swap_divu_dbra_rts_2`: Short code fragment that adds 48 to d0, then copies d0 to the memory at a1 (advancing a1), then clears d0, then swaps the halves of d0, then divides d1 by 10 (unsigned), then loops back while counting down d5, then returns.
- `frag_move_or_not_btst_bne_clr_bra`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then merges the memory at a3 (advancing a3) into d1 (3 times in a row), then copies d1 to d0, then inverts d0, then tests bit 0 of d4, then branches if the last result was not zero, then clears the memory at a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_5`: Short code fragment that copies d1 to the memory at a2, then tests bit 1 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_6`: Short code fragment that copies d1 to the memory at an offset from a2, then tests bit 2 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_7`: Short code fragment that copies d1 to the memory at an offset from a2, then tests bit 3 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_btst_bne_clr_bra_8`: Short code fragment that copies d1 to the memory at an offset from a2, then tests bit 4 of d4, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lea_dbra_rts_2`: Short code fragment that copies d1 to the memory at an offset from a2, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d3, then loads the address of the memory at an offset from a2 into a2, then returns.
- `fill_bitmask_pattern_via_callback`: Computes a source address in a5 using row and column offsets derived from d0 and d1, loads a bitmask word from a lookup table indexed by the low nibble of d0, then loops calling the function at a6 repeatedly while rotating the mask right and testing its carry bit to decide whether each call is made; handles special cases when either dimension difference is zero or negative.
- `call_function_per_iteration_loop`: Loops d3 minus 1 times, calling the function at the address in a6 on each iteration while advancing a3 by 2 and then by an additional offset from d7; it conditionally rotates d5 right and adjusts a loop counter based on carry flags derived from d3 and d2.
- `frag_move_sub_bpl_neg_jsr_adda_dbra_rts`: Short code fragment that copies d5 to d6, then subtracts d1 from d3, then branches if the last result was not negative, then copies 65494 to d7, then negates d3, then calls the routine whose address is in a6, then adds d7 to a3, then loops back while counting down d3, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_ror_bcc_jsr_moveq_or_dbra_jmp`: Short code fragment that rotates d5 right by 1, then branches if the carry flag is clear, then calls the routine whose address is in a6, then loads 0 into d6, then merges d5 into d6, then loops back while counting down d2, then jumps to the address in a6.

### Thunderstrike (1990)(Millennium)[cr].adf bytes 71680-87552 (code never loaded by a reference run)

- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then copies 2 to the memory at an offset from a0, then clears the memory at an offset from a4, then copies the memory at an offset from a0 to d0, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_structure_values`: Writes the word 2 to offset 156 of the structure in a0, writes the word 16384 to offset 36 of the structure in a0, and returns with d0 set to 0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_interleave_data_block`: Calls a subroutine to process data from two source pointers, then copies the resulting longwords into a destination buffer pointed to by a field at offset 2 of the structure in a6, updating the pointer and remaining count fields at offsets 2 and 10 after completion.
- `frag_rol_move_subq_bne_rts`: Short code fragment that rotates d0 left by 8, then copies d0 to the memory at a5 (advancing a5), then subtracts 1 from d5, then branches if the last result was not zero, then returns.
- `interleave_bits`: Reads a longword from each of two source pointers, masks every other bit of each, shifts the first result left by one, and combines them into a single interleaved longword.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_move_bset_rts`: Short code fragment that clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then sets bit d7 of d0, then copies d0 to the memory at an offset from a1, then copies 0 to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `read_frame_word_by_index`: Returns a 16-bit word from a frame array whose index comes from a data register offset by minus three.
- `write_frame_word_by_index`: Writes the data register word into a frame array slot whose index comes from a data register offset by minus three, then returns.
- `increment_frame_word_by_index`: Adds one to a 16-bit frame array slot whose index comes from a data register offset by minus three, then returns the data register value.
- `frag_move_subq_add_cmp_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then compares d6 with an indexed entry from a6, then returns.
