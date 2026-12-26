# Game 5843 (Elite v2.0 (1988)(Firebird)[0811]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05843). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2870109 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 108 of 108 named (0 author symbols), 108 of 108 described (25 by rule, 37 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 509 of 509 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 78848 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2580 of 2580 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1285777 |
| code | 19166 |
| data | 1558489 |
| padding | 21 |
| unused | 6656 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Elite v2.0 (1988)(Firebird)[0811].adf:bootblock | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1993 | 81 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 561 | 25 |
| Elite v2.0 (1988)(Firebird)[0811].adf bytes 124416-203264 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].ipf: IPF taken as a container (oddisk): every formatted sector read (102 tracks, 100 of them with extra sector-header bytes that only the IPF keeps; 58 unformatted); the same image lies beside it as Elite v2.0 (1988)(Firebird)[0811].adf
- runtime segment an address: 291 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 218 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: bytes 124416-203264 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: 1 logged loads cover 78848 bytes of the image
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: 37 track-loaded blocks found in recovered runtime segments and classified through them
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 2-119 (bytes 1024-61440) outside the filesystem hold data, not code (opcode density 0.032, entropy 6.56)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.18)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 133-133 (bytes 68096-68608) outside the filesystem hold data, not code (opcode density 0.027, entropy 4.38)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.66)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 164-224 (bytes 83968-115200) outside the filesystem hold data, not code (opcode density 0.053, entropy 7.00)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 231-241 (bytes 118272-123904) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.67)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 407-528 (bytes 208384-270848) outside the filesystem hold data, not code (opcode density 0.049, entropy 6.37)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 538-1283 (bytes 275456-657408) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.18)
- Elite v2.0 (1988)(Firebird)[0811]/Elite v2.0 (1988)(Firebird)[0811].adf: blocks 1287-1759 (bytes 658944-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.24)
- 1 never-loaded region(s), 78848 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Elite v2.0 (1988)(Firebird)[0811].adf:bootblock

- `initialize_hardware_and_boot`: Disables DMA and interrupts by writing to custom chip registers at offsets 154, 150, and 384 from the chip base, then writes a value to two CIA interrupt control registers.
- `frag_move_bset_rte`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a7 to d0, then sets bit 13 of d0, then copies d0 to the memory at an offset from a7, then copies the top of the stack to d0, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `assign_command_to_slot`: Checks two guard conditions in the state structure at a6 and returns early if either fails.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_panel_slot_arrays`: Fills four bytes at offset 6564 from A6 with 255, clears four bytes in a local table and four bytes at offset 6568 to zero using loops.
- `frag_tst_bpl_move_jsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 6 to d0, then calls another routine, then returns.
- `clear_first_joystick_active_flag`: Tests the byte at offset 6574 in a6 for a negative value and returns if set; otherwise uses its unsigned value as an index to clear the corresponding byte in a global table and in the active-flag array at offset 6568, then stores -1 back into offset 6574 to mark the slot inactive.
- `frag_tst_bpl_move_jsr_rts_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 11 to d0, then calls another routine, then returns.
- `clear_second_joystick_active_flag`: Tests the byte at offset 6576 in a6 for a negative value and returns if set; otherwise uses its unsigned value as an index to clear the corresponding byte in a global table and in the active-flag array at offset 6568, then stores -1 back into offset 6576 to mark that slot inactive.
- `initialize_audio_channels_and_check_flags`: Saves all data and address registers, calls a helper routine, then loops three times (indices 3 down to 1) storing each index doubled into a global word.
- `start_audio_channel`: The routine copies a set of bytes from a table entry indexed by the value in D0 to a per-channel structure pointed to by D1, sets up audio hardware registers AUD0LCH and AUD0LEN via a base address taken from the channel data, writes DMACON to enable DMA, and updates a few control flags in the channel structure.
- `update_audio_channel_state`: Clears a bit in a global bitmask for the channel indexed by d1, then reads two 16-bit values from tables indexed through pointers stored in globals.
- `reset_audio_channel`: The routine clears the low channel register for audio channel 0 and writes zero to a second audio register derived from a byte in a structure pointed to by A1.
- `configure_audio_channels`: The routine writes values from a table and a global variable to the four audio period and volume registers, and updates a global variable with a masked and inverted value.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `frag_clr_lea_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then loads the address of a fixed memory address into a5, then clears the memory at a5, then clears the memory at an offset from a5 (3 times in a row), then returns.
- `initialize_event_script_state`: Calls a subroutine, reads a global byte, stores it into a state variable at offset 12 of a structure, then for values of 2 or greater copies 16 bytes from a template table into the structure and clears three flag bytes across four entries in a loop.
- `process_event_script_byte_stream`: Reads bytes sequentially from a data table indexed by a cursor stored at offset 12 of the structure in a0, dispatching on each byte value to configure fields such as audio sample index (offset 76), sound effect (offset 80), screen page (offset 16), and event flags (offsets 24, 28, 36, 44, 48).
- `clear_game_state_flags`: The routine clears a set of memory locations to zero.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `copy_masked_table_entries`: Reads a byte from offset 4 of the structure in a0 as a destination index, then loops up to 8 times copying bytes from a source table into the destination table at incrementing offsets whenever bit 0 of a global bitmask is set, shifting the mask right each iteration.
- `compute_difference_and_average`: Compares two index values to select a direction flag, reads two word-sized entries from a table indexed by those values, stores one entry into an output buffer via a pointer, computes the difference between the two entries into a global variable, then divides that difference by a count read from another global byte using a loop.
- `copy_commodity_fields`: The routine reads a byte from an input structure and uses it as an index into a global table to obtain a pointer, then copies several word fields from a table entry into fixed offsets of the input structure.
- `set_audio_channel_sample`: Reads a sample index from offset 76 of the structure in a0, uses it to look up a pointer and length from a table, selects the length based on a flag at offset 120 (either a single value or the sum of two values), then writes the halved length to the audio channel length register and the sample pointer longword to both the hardware audio channel pointer register and a global variable.
- `copy_word_to_two_offsets`: Reads a 16-bit value from a table indexed by the byte at offset 8 of the structure in a0 shifted left by one, then writes that same word to two separate global offsets addressed through a pointer variable.
- `configure_audio_channels_without_save`: Writes four 16-bit period values from a table to the audio period registers at offsets 0, 16, 32, and 48 from hardware base address a fixed address.
- `frag_moveq_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then loads 0 into d5, then loads 0 into d6, then loads 0 into d7, then returns.
- `handle_cia_timer_interrupt`: Checks bit 3 of the custom interrupt request register; if set, reads the CIAA interrupt control register and if its bit 3 is also set, calls a keyboard-read-and-set-timer routine.
- `handle_interrupt_flags`: The routine inspects a global variable and branches based on its bits.
- `frag_movem_movea_move_moveq_btst_beq_as`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then loads 7 into d1, then tests bit d1 of d0, then branches if the last result was zero, then loads 1 into d0, then shifts d0 left by d1, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmp_bls_movem_rte`: Short code fragment that adds 1 to d1, then compares d1 with 10, then branches if the comparison was lower or same (unsigned), then restores saved registers from the stack, then returns from the exception.
- `frag_movem_lea_move_btst_beq_rte`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d0, then tests bit 11 of d0, then branches if the last result was zero, then copies 2048 to the memory at an offset from a0, then restores saved registers from the stack, then returns from the exception.
- `process_cia_interrupt`: Processes CIA interrupt by checking interrupt status, clearing specific flag bits, and setting audio interrupt request.
- `update_ship_weapon_state`: The routine checks a short value in a global variable.
- `reset_state_and_tick_game`: The routine clears a byte in a global variable, increments a global counter, clears another byte, and calls several other routines to read input, update timers and HUD, handle player and station logic, and dispatch input.
- `set_cia_timer_and_flags`: Reads the keyboard serial data register, inverts and rotates it to derive a value, sets bit 6 of the CIAA control register, and conditionally calls another routine if the derived value is below 249.
- `set_or_clear_table_flag`: If the index in d1 is negative, masks off bit 7 and stores zero at that offset in a table at offset 5402 from a6; otherwise stores 255 at the given offset and calls another routine if a corresponding byte in a global table at the same index is nonzero.
- `build_target_mask`: The routine builds a bit mask from a signed-short terminated table in a pointer.
- `tick_date_and_display_status`: Decrements a countdown word at offset 5268 in the state structure and reloads it with 50 when it reaches zero.
- `frag_movea_move_clr_jmp`: Short code fragment that copies the top of the stack to a0, then copies the memory at an offset from a6 to the stack, then clears the memory at an offset from a6, then jumps to the address in a0.
- `process_input_and_update_state`: If a flag at offset 554 is nonzero, reads input via a table-driven routine, applies directional modifiers to four state fields using a rotating bitmask over 4 iterations with a countdown timer at offset 556, then clamps two velocity-like values at offsets 5972 and 5974 within bounds, processes a joystick button press through helper calls, and manages a multi-step input sequence counter at offset 11250.
- `frag_tst_bne_move_asl_lea_movea_jmp`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `check_bit_and_wrap_counter`: Tests bit 0 of a byte at offset 5269 in the state structure and branches away if set.
- `frag_sub_cmp_bne_not_move_lea_rts`: Short code fragment that subtracts 512 from d0, then compares d0 with 1024, then branches if the last result was not zero, then inverts the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0, then returns.
- `increment_hud_timer`: The routine increments a short counter stored in a global variable and resets it when it reaches a threshold.
- `rotate_and_copy_color_registers`: Tests bit 0 of a byte at offset 5269 in the state structure and returns if clear.
- `read_joystick_and_pot_inputs`: Reads JOY0DAT and JOY1DAT registers, computes byte deltas against stored previous values and accumulates them into two global word counters, then reads CIAA PRA and POTGOR to extract fire-button states and joystick directions, storing each as a byte flag in a table starting at offset 5506 from a6.
- `frag_mulu_add_movea_move_lsr_and_lea_rt`: Short code fragment that multiplies d1 by 40 (unsigned), then adds the memory at an offset from a6 to d1, then copies d1 to a0, then copies d0 to d1, then shifts d1 right by 3, then masks d1 with 32766, then loads the address of an indexed entry from a0 into a0, then returns.
- `frag_mulu_add_movea_move_lsr_and_lea_rt_2`: Short code fragment that multiplies d1 by 40 (unsigned), then adds the memory at an offset from a6 to d1, then copies d1 to a0, then copies d0 to d1, then shifts d1 right by 3, then masks d1 with 32764, then loads the address of an indexed entry from a0 into a0, then returns.
- `frag_tst_beq_clr_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then copies 4 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 32832 to a fixed memory address, then clears the memory at an offset from a6, then returns.
- `blit_masked_bitmaps_with_shift`: Blits a 4-row bitmask pattern (from a source pointer) onto four destination bitmaps spaced 32768 bytes apart, applying a per-row AND-OR mask operation.
- `blit_bitmask_with_shift_2`: Loops over rows controlled by d6, applying a two-mask AND-OR operation to four 32-bit destination words spaced 8000 bytes apart in the bitmap pointed to by a0, using source words from a1 and rotating masks d7 and d0 left by one bit each iteration.
- `blit_bitmask_directional`: Similar to the masked blit routine but branches on whether d4 is negative to select between two loop bodies that differ in mask rotation direction (left versus right).
- `blit_masked_words_across_planes`: Loops over rows controlled by d6, reading 32-bit source words from the table in a1 and applying a two-mask AND-OR operation to four destination words spaced 8000 bytes apart starting at a0.
- `blit_bitmask_with_shift`: Loops over rows controlled by d6, applying a two-mask AND-OR operation to four 32-bit destination words spaced 8000 bytes apart in the bitmap pointed to by a0, sourcing data from consecutive longs at a1.
- `fill_and_mask_partial_word`: Computes a bit count from d0 and d2, then indexes into a table of 32-bit masks at a fixed address to produce a combined mask by ANDing one entry with the NOT of another.
- `fill_and_mask_bitmask_block`: First calls another routine to apply a mask from a table indexed by d0, then fills four rows of the bitmap (spaced 8000 bytes apart) by copying source words from a1 into destination words at a0 for a count derived from d2 shifted right by five.
- `apply_mask_to_ranged_block`: Compares two word values in d1 and d3, swapping them if needed to compute a range count.
- `apply_scanner_word_mask`: Loops three times, masking four 32-bit words at the destination pointed to by a0 using a mask in d0 and its complement.
- `advance_blit_pointer_and_branch`: Advances the pointer in a0 by four bytes, loads a word from it, and branches backward to an earlier address if that word is negative.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 15 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `draw_wireframe_pair_into_clip_buffers`: Negates two global coordinate values at offsets 13876 and 13878 relative to a6, adds 63 to each, and stores the results into globals at offsets 8108 and 8106 as vertical clip bounds.
- `draw_line_in_clip_buffer`: Draws a line between two screen-space endpoints (derived by adding 159 to x and subtracting y from 63) into one of two clipping buffers at offsets a fixed address or a fixed address, selected by a Y-coordinate difference against a global threshold.
- `render_wireframe_object`: Draws a wireframe object by iterating through its edge list, computing screen-space endpoints with wrapping subtraction against a width parameter, and writing 16-bit pixel values into a line buffer at a0.
- `fill_screen_line_buffer`: Fills a 16-bit line buffer by iterating over rows, computing half-widths with wrapping subtraction, and writing values into memory at a0.
- `toggle_viewport_and_draw_lines`: Stores a viewport mode value at offset 8598, then loops up to 3 times checking bits in a flag table at offset 13874; for each set bit it calls a drawing subroutine and toggles the viewport between two values.
- `frag_move_movem_tst_bmi_bra`: Short code fragment that copies 8118 to d0, then copies d0 to the memory at an offset from a6, then restores saved registers from the stack, then tests d5, then branches if the last result was negative, then jumps to another point in the code.
- `frag_addq_dbra_bra`: Short code fragment that adds 4 to a0, then loops back while counting down d7, then jumps to another point in the code.
- `set_flag_and_test_bits`: Sets bit 7 at the byte addressed by a3, loads two hardware register values (hexadecimal 7FFF and 8000) into offsets 5460 and 5462 from a6, then tests bit d4 in both the pointer in a4 and the pointer in a3.
- `traverse_bitfield_linked_list`: Walks a linked structure pointed to by a3, testing individual bits selected by d4 at each node.
- `frag_movem_jsr_clr_cmp_bge_bset_bra`: Short code fragment that copies several registers to or from memory (2 times in a row), then calls the routine whose address is in a2, then clears d2, then compares d0 with 65409, then branches if the comparison was greater or equal, then sets bit 0 of d2, then jumps to another point in the code.
- `frag_cmp_ble_bset_bge_bra`: Short code fragment that compares d0 with 127, then branches if the comparison was less or equal, then sets bit 1 of d2, then compares d1 with 65480, then branches if the comparison was greater or equal, then sets bit 2 of d2, then jumps to another point in the code.
- `frag_cmp_ble_bset_bra`: Short code fragment that compares d1 with 55, then branches if the comparison was less or equal, then sets bit 3 of d2, then jumps to another point in the code.
- `frag_move_movem_and_tst_bpl_bra`: Short code fragment that copies the memory at a4 to d2, then copies several registers to or from memory, then masks d2 with 15, then copies d2 to the memory at a0, then copies several registers to or from memory, then tests d5, then branches if the last result was not negative, then copies a0 to d5, then jumps to another point in the code.
- `update_bounding_box_extents`: Links a node into a doubly-linked list using offsets -10 and +6 relative to a0, then updates global minimum and maximum bounds at offsets 13876 and 13878 of the base structure in a6.
- `interpolate_coordinate_x`: Performs linear interpolation on X coordinates using multiplication and division operations based on input parameters.
- `interpolate_coordinate_y`: Performs linear interpolation on Y coordinates using multiplication and division operations with negative constants.
- `interpolate_coordinate_z`: Performs linear interpolation on a Z coordinate by computing (d3 minus d1) times (127 minus d0) divided by (d2 minus d0) and adding the result to d1.
- `decompress_run_length_bitmaps`: Checks that the byte at a0 equals negative 128, then decodes a run-length compressed bitmap from offset 34 in a0 into the destination at a1.
- `toggle_cop1lch_palette`: The routine toggles a flag in a global variable and writes four 16-bit values to COP1LCH. It copies data from a table pointed to by a global variable into the COP1LCH palette registers, using a loop that processes four entries, and then inverts the flag.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_novella_protection_prompt`: Displays a prompt, reads keyboard input character by character into a buffer at offset 612 with XOR 36 obfuscation, and compares the entered text against two expected strings stored in the data table pointed to by a5.
- `frag_lea_move_bclr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 6 to d7, then copies the memory at a0 (advancing a0) to d0, then clears bit 1 of an indexed entry from a6, then loops back while counting down d7, then returns.
- `dispatch_interleaved_copy_by_flags`: Tests bit 1 of a flag byte at offset 0 of the structure in a4; if clear, returns immediately.
- `copy_interleaved_word_block`: Copies a block of words from a source pointed to by a0 into a destination pointed to by a1, writing each source word at offsets 0, 8000, 16000 and 24000 bytes relative to the current destination position, then advancing the destination by one word.
- `render_masked_scanline_block`: Sets up a bitmask lookup table and rotation amount from a shift value, selects one of two hardware register values based on whether the shift exceeds 8, stores it to five global variables, then loops over scanlines applying rotated bitmasks via AND-OR operations to four interleaved chip-memory planes per iteration, with an optional interleave-copy pass when a flag at offset 11356 is set.
- `apply_bitmask_to_chip_memory`: Rotates d3 right by the count in d0, combines the result with d1 and a global word at offset 11292 via AND-OR operations, then applies the resulting mask to four chip memory locations through pointer a0 at offsets 0, 8000, 16000, and 24000.
- `frag_ror_move_and_or`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_2`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_3`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `rotate_scanline_pixels`: The routine rotates a 16-bit mask by a variable amount and uses it to mask and accumulate four 16-bit words per iteration into a destination buffer at four fixed offsets, while also updating a small set of global variables that hold carry and mask state.
- `setup_bitmask_compositing_state`: Computes row counts, source pointer offsets, and horizontal/vertical scroll masks for a four-plane bitmask display layer, storing them into global state at offsets 11292 through 11356 relative to a6.
- `frag_ror_and_move`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_2`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_3`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_4`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `composite_bitmask_layer_planes_2`: Iterates over rows of a four-plane bitmask display buffer, compositing each word by AND-masking with a combined mask from global state at offset 11300 in a6 and OR-ing in shifted plane data from the source buffer pointed to by a1.
- `apply_bitmask_to_bitmap_planes`: For each scanline of a four-plane bitmap, rotates a source word by a shift count in d0, combines it with a per-line enable mask and optional conditional masks selected by comparing a line counter against a value at offset 18 of the structure in a4, then ANDs the result into four interleaved bitplane rows spaced 8000 bytes apart.
- `frag_ror_move_and_or_4`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then masks d3 with d5, then merges d3 into the memory at a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_5`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then masks d3 with d5, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `rotate_mask_and_merge_hardware_word`: Rotates a bitmask in d3 right by one bit, copies the result to d4, then applies masks from d1 and d5 and ORs the combined value into a 16-bit field at offset 16000 of the structure pointed to by a0.
- `composite_bitmask_layer_planes`: Iterates over rows of a four-plane bitmask display buffer, compositing each word by AND-masking with a combined mask from global state at offsets 11300 and 11316 in a6, then OR-ing in shifted overlay data selected by rotating through four source words at offsets 11292–11300 using a bit-count shift amount in d0.
- `compute_viewport_scroll_offsets`: Clears two 16-bit scroll-offset fields in the global state at a6+11302 and a6+11304, then reads a position pair from offset 2 of the structure in a4 and a coordinate pair via a pointer at offset 6.
- `copy_scanlines_to_buffer`: The routine copies a rectangular block of 16-bit words from a source buffer pointed to by a global variable to a destination buffer referenced via a global variable.
- `frag_lea_bset_movem_move_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a4, then sets bit 3 of the memory at a4, then copies several registers to or from memory, then copies a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_asl_lea_move_rts`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then loads the address of an indexed entry from a0 into a0, then returns.
