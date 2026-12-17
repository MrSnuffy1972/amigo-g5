# Game 5851 (Elite v1.0 (1988)(Firebird)[cr Quaterline]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05851). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (917440 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 113 of 113 named (0 author symbols), 113 of 113 described (25 by rule, 69 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 512 of 512 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 78848 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2750 of 2750 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 18190 |
| code | 19920 |
| data | 871455 |
| padding | 195 |
| unused | 7680 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Elite v1.0 (1988)(Firebird)[cr Quaterline].adf:bootblock | 1 | 42 | 3 |
| logged disk load from Elite v1.0 (1988)(Firebird)[cr Quaterline].adf boot-block load | 1 | 127 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1996 | 81 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 561 | 25 |
| Elite v1.0 (1988)(Firebird)[cr Quaterline].adf bytes 124416-203264 (code never loaded by a reference run) | 1 | 24 | 1 |

## Cases handled

- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: custom-format (non-DOS) disk, 1734 non-empty blocks: matched against track-loaded segments
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: the boot block reads 10240 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 294 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 218 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: bytes 124416-203264 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: 2 logged loads cover 89088 bytes of the image
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: 37 track-loaded blocks found in recovered runtime segments and classified through them
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 2-119 (bytes 1024-61440) outside the filesystem hold data, not code (opcode density 0.032, entropy 6.56)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.18)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 133-133 (bytes 68096-68608) outside the filesystem hold data, not code (opcode density 0.035, entropy 4.67)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.66)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 164-224 (bytes 83968-115200) outside the filesystem hold data, not code (opcode density 0.052, entropy 6.97)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 231-241 (bytes 118272-123904) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.67)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 407-528 (bytes 208384-270848) outside the filesystem hold data, not code (opcode density 0.049, entropy 6.37)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 538-1283 (bytes 275456-657408) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.05)
- Elite v1.0 (1988)(Firebird)[cr Quaterline]/Elite v1.0 (1988)(Firebird)[cr Quaterline].adf: blocks 1287-1737 (bytes 658944-889856) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.09)
- 1 never-loaded region(s), 78848 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Elite v1.0 (1988)(Firebird)[cr Quaterline].adf:bootblock

- `init_cia_and_copy_boot_code`: Calls a setup subroutine, writes timer and interrupt control values to hardware registers via a0, disables both CIA interrupt requests by writing 127 to the interrupt control registers at addresses a fixed address and a fixed address, installs a vector at absolute address 188 and triggers a trap.
- `frag_move_bset_rte`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a7 to d0, then sets bit 13 of d0, then copies d0 to the memory at an offset from a7, then copies the top of the stack to d0, then returns from the exception.
- `setup_disk_io_request`: Stores a command value of 2 at offset 28, sets fields at offsets 36, 40, and 44 in the IO request pointed to by a1, then calls DoIO through the Exec base.

### logged disk load from Elite v1.0 (1988)(Firebird)[cr Quaterline].adf boot-block load

- `copy_wrapped_word_table_entries`: Loops 24 times, copying one word per iteration from a source table indexed by a global byte offset into a destination table with stride 8 bytes.
- `render_joystick_bitmask_to_structs`: Calls another routine, then if a bitmask at a global variable is zero it increments a character index, resets the bitmask to 128, and reads a byte from a text buffer.
- `frag_move_lea_lsl_roxl_dbra_adda_rts`: Short code fragment that copies 7 to d0, then loads the address of a fixed memory address into a0, then copies 18 to d1, then shifts  left by the memory just below a0 (moving a0 down), then rotates  left through the extend flag by the memory just below a0 (moving a0 down), then loops back while counting down d1, then adds 80 to a0, then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `process_joystick_input_event`: Checks a global flag at offset 14098 and bit 0 of the byte at offset 652, returning early if either condition fails.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_joystick_state_arrays`: Loops four times to set each byte of the command array at offset 6564 in a6 to -1, clears four bytes in a global table and four bytes in the active-flag array at offset 6568 to zero, stores -1 into the two index variables at offsets 6574 and 6576, then clears a word at offset 5356 and spins in a tight loop testing that same word until it becomes nonzero.
- `frag_tst_bpl_move_jsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 6 to d0, then calls another routine, then returns.
- `clear_first_joystick_active_flag`: Tests the byte at offset 6574 in a6 for a negative value and returns if set; otherwise uses its unsigned value as an index to clear the corresponding byte in a global table and in the active-flag array at offset 6568, then stores -1 back into offset 6574 to mark that slot inactive.
- `frag_tst_bpl_move_jsr_rts_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 11 to d0, then calls another routine, then returns.
- `clear_second_joystick_active_flag`: Tests the byte at offset 6576 in a6 for a negative value and returns if set; otherwise uses its unsigned value as an index to clear the corresponding byte in a global table and in the active-flag array at offset 6568, then stores -1 back into offset 6576 to mark that slot inactive.
- `initialize_sound_channels_in_loop`: Saves all registers, calls a setup routine, then stores the value 3 shifted left by one into a global variable.
- `init_sound_channel`: Copies nine bytes of sound parameters from a source table indexed by d0 into a channel structure at an offset in a1, writes AUD0LCH and AUD0LEN for the channel using values from lookup tables, sets DMACON from the stored value, marks the channel active by storing 1 at offset 40, and updates a bitmask of used channels.
- `update_sound_channel_state_2`: Clears bit D1 in a global bitmask, then indexes into two global tables using values derived from D1 to load a word into d5 and another word into d3.
- `update_sound_channel_state`: Updates sound channel state by writing zero to AUD0LCH and a word to AUD0LEN, then adjusts a 16-bit frequency counter at a global table pointer with wraparound checks against constants 180 and 428.
- `configure_audio_channels_and_volumes`: Writes four 16-bit period values from a table into AUD0PER through AUD3PER at 16-byte intervals starting at a fixed address, reads DMACONR to preserve existing bits while writing a new DMACON value with bit 15 set to enable DMA, then writes four volume bytes from a separate table into AUD0VOL through AUD3VOL. Saves and restores all data and address registers on the stack.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `frag_clr_lea_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then loads the address of a fixed memory address into a5, then clears the memory at a5, then clears the memory at an offset from a5 (3 times in a row), then returns.
- `select_docking_bay_config`: Reads a command byte from a global variable; if zero it stores it back and calls another routine before returning, otherwise if the value is less than 2 it branches elsewhere.
- `process_sound_command_stream_bytes`: Reads a pointer from a global table indexed by its argument, then uses a byte at offset 12 of the structure in a0 as an index into that data to read successive command bytes.
- `zero_audio_volume_and_flags`: Stores a zero word at four consecutive offsets (0, 16, 32, and 48 bytes) from the custom chip audio volume base address, then switches to a global variable area and stores zero bytes at three consecutive locations starting at offset 0.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `shift_joystick_bits_into_buffer`: Reads the byte at offset 4 of the structure in a0 as a write position, then loops up to eight times: if bit 0 of a global bitmask is set it copies one byte from a source table indexed by the loop counter into the buffer at the current position, shifts the bitmask right by one, and increments the counter; after the loop it writes -1 as a terminator and clears offset 36 of the structure.
- `compare_pair_compute_difference`: Compares two byte indices, selects one branch or the other, reads a 16-bit value from a table indexed by each, stores the first into a global slot via a pointer offset by another global, computes the absolute difference of the two values and stores it in a global word.
- `load_input_mapping_from_table`: Uses byte 80 of the structure in a0 as an index into a global table, then copies six bytes from that table entry into fields at offsets 96, 84, 88, 92, 112 and 104 of the structure.
- `update_audio_channel_from_sound`: Reads a sound index from offset 76 of the structure in a0, looks up an entry in a table at offset 124C, stores a flag byte to offset 120, computes a length value (either sum of two words or a single word depending on the flag), then writes that halved length to AUD0LEN and a pointer from a secondary table to AUD0LCH and another global, selecting the channel by an index stored at a global byte.
- `copy_word_between_indexed_tables`: Reads a byte from offset 8 of the structure in a0, shifts it left by one to form an index into a global table, and fetches a 16-bit word from that table.
- `reset_audio_periods_and_volumes`: Writes four 16-bit period values from one table into AUD0PER through AUD3PER at 16-byte intervals, reads DMACONR to preserve bits while writing DMACON with bit 15 set, then writes four volume bytes from a second table into AUD0VOL through AUD3VOL. Unlike the similar routine it does not save and restore registers on the stack.
- `frag_moveq_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then loads 0 into d5, then loads 0 into d6, then loads 0 into d7, then returns.
- `handle_cia_timer_interrupt`: An exception handler that reads the custom chip interrupt request register and checks bit 3 (timer B).
- `handle_custom_chip_interrupt`: Amiga custom-chip interrupt handler that reads INTREQR at offset 30 of the custom chip base and dispatches on three bits.
- `frag_movem_movea_move_moveq_btst_beq_as`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then loads 7 into d1, then tests bit d1 of d0, then branches if the last result was zero, then loads 1 into d0, then shifts d0 left by d1, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmp_bls_movem_rte`: Short code fragment that adds 1 to d1, then compares d1 with 10, then branches if the comparison was lower or same (unsigned), then restores saved registers from the stack, then returns from the exception.
- `frag_movem_lea_move_btst_beq_rte`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d0, then tests bit 11 of d0, then branches if the last result was zero, then copies 2048 to the memory at an offset from a0, then restores saved registers from the stack, then returns from the exception.
- `process_cia_interrupt`: Checks the custom interrupt request register for bit 13 (timer A); if set, reads CIAB_ICR and tests bit 0.
- `update_ship_weapon_state`: The routine checks a short value in a global variable.
- `run_main_game_frame_tick`: Saves all registers, sets byte 5356 of the structure in a6 to 255, increments a word counter at offset 266, clears a global variable at offset 14092, and calls two sub-routines.
- `read_keyboard_set_cia_timer`: Saves registers d1-d2/a1/a6 on the stack, reads the keyboard serial data register from CIAA, inverts and rotates the byte into d1, then sets bit 6 of the CIAA control register.
- `toggle_flag_and_call_handler`: Tests whether a signed byte in D1 is negative; if so it clears bit 7 of D1 and writes zero to a byte at offset 5370 plus the index from D1 in the structure pointed to by a6.
- `build_target_mask`: The routine builds a bit mask from a signed-short terminated table in a pointer.
- `decrement_timer_and_update_clock`: Decrements a word counter at offset 5268 of the structure in a6; when it reaches zero and resets to 50, increments four cascading counters at offsets 256, 258, 260, and 262 with wrap thresholds of 60, 60, 24, and 24 respectively, resetting all four on full rollover.
- `frag_movea_move_clr_jmp`: Short code fragment that copies the top of the stack to a0, then copies the memory at an offset from a6 to the stack, then clears the memory at an offset from a6, then jumps to the address in a0.
- `update_ship_inertia_and_gyro`: When the active flag at offset 554 of the structure in a6 is nonzero, it reads a bitmask from a table via a subroutine call and adjusts up to four ship-state values (at offsets indexed by that mask) by adding or subtracting a rolling value stored at offset 552, cycling through eight phases with a countdown timer at offset 556.
- `frag_tst_bne_move_asl_lea_movea_jmp`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `test_flag_and_invert_word`: Tests bit 0 of a word at offset 5269 in the structure pointed to by a6 and branches away if set.
- `frag_sub_cmp_bne_not_move_lea_rts`: Short code fragment that subtracts 512 from d0, then compares d0 with 1024, then branches if the last result was not zero, then inverts the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0, then returns.
- `increment_hud_timer`: Increments a short counter at offset 11230 of the structure in a6 and resets it when it reaches 30.
- `update_color_registers_conditional`: Tests bit 0 of a byte at offset 5269 in the structure pointed to by a6 and returns if clear.
- `read_joystick_and_pot`: Reads JOY0DAT and computes byte deltas against two stored previous values, accumulating them into two global word accumulators.
- `frag_mulu_add_movea_move_lsr_and_lea_rt`: Short code fragment that multiplies d1 by 40 (unsigned), then adds the memory at an offset from a6 to d1, then copies d1 to a0, then copies d0 to d1, then shifts d1 right by 3, then masks d1 with 32766, then loads the address of an indexed entry from a0 into a0, then returns.
- `frag_mulu_add_movea_move_lsr_and_lea_rt_2`: Short code fragment that multiplies d1 by 40 (unsigned), then adds the memory at an offset from a6 to d1, then copies d1 to a0, then copies d0 to d1, then shifts d1 right by 3, then masks d1 with 32764, then loads the address of an indexed entry from a0 into a0, then returns.
- `frag_tst_beq_clr_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then copies 4 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 32832 to a fixed memory address, then clears the memory at an offset from a6, then returns.
- `blit_bitmask_to_bitmap_rows`: Normalizes coordinate pairs so that d2/d3 hold the width and d0/d1 the height, then calls another routine to compute a 32-bit bitmask from the low 5 bits of the result.
- `apply_bitmask_to_bitmap_rows`: Loops over rows counted by d6, applying a two-color bitmask to four bitplane rows spaced 8000 bytes apart: each longword is ANDed with d7 then ORed with (d0 AND source data from a1).
- `apply_bitmask_with_direction`: Sets up a half-width counter from d3 and branches on the sign of d4 to choose forward or reverse mask rotation direction.
- `apply_bitmask_across_bitplanes`: Loops over rows of a multi-plane bitmap pointed to by a0, ORing the current data register into the first plane and AND-OR masking with two mask registers into the second plane at offset 32768.
- `apply_bitmask_to_bitmap_planes`: Loops over rows of a bitmap pointed to by a0, applying a two-color mask: ANDing with D7 and ORing with (D0 AND source data from a1) at four interleaved bitplane offsets spaced 32768 bytes apart.
- `compute_partial_bitmask_longwords`: Computes a horizontal span length from two word registers, then indexes into a table of 32-bit bitmask longwords to produce a masked result.
- `fill_and_mask_bitplane_block`: Looks up a mask longword from a table indexed by d0 and calls another routine to apply it.
- `blit_masked_bitmap_rows`: Compares D1 with D3 to determine the row count, optionally swapping them, then calls another routine to obtain a mask word from a lookup table indexed by the low nibble of D0 shifted left by 2.
- `apply_bitmask_to_bitplanes`: Loops four times, clearing bits in the longword at A0 with the complement of D0 and then setting bits from D0 ANDed with successive longwords read from A1.
- `parse_and_apply_bitmask_data`: Advances past a pointer in a0, reads two signed 16-bit values as dimensions, then calls another routine to compute a bitmask from those dimensions.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 15 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `rasterize_wireframe_span_lines_3`: Computes screen-space clipping bounds by negating two coordinate values from global offsets and adding 63, storing the results at offsets 8108 and 8106 relative to a6.
- `rasterize_wireframe_span_lines_2`: Rasterizes wireframe edges by iterating over rows between two endpoints, writing horizontal span start positions into a word-span buffer at a table base indexed by a global offset.
- `rasterize_wireframe_span_lines`: Fills a word-span buffer at a table base (indexed by a global offset at 8106 times 2) by iterating over rows: for each row it writes a starting value, then repeatedly stores it and advances or wraps using two step values until the row count is exhausted.
- `fill_scanline_span_buffer`: Fills a word-span buffer by iterating over rows: for each row it writes a starting value, then repeatedly stores it and advances or wraps the running value by fixed deltas until a column limit is reached.
- `toggle_view_mode_flag`: Stores a default value at offset 8598 of the structure pointed to by a6, then iterates up to four entries from a lookup table, testing each entry's bit index against a global byte at offset 13874; for each set bit it loads an address from the table and calls a subroutine with the current value as argument, toggling the stored value between two constants if it remains unchanged after the call.
- `frag_move_movem_tst_bmi_bra`: Short code fragment that copies 8118 to d0, then copies d0 to the memory at an offset from a6, then restores saved registers from the stack, then tests d5, then branches if the last result was negative, then jumps to another point in the code.
- `frag_addq_dbra_bra`: Short code fragment that adds 4 to a0, then loops back while counting down d7, then jumps to another point in the code.
- `set_flag_and_poll_input`: Sets bit 7 of a byte at a3, loads two global word variables with constants 32767 and 32768, then enters a loop that tests bit 4 of a byte at a4 and branches back if it is set.
- `traverse_linked_list_nodes`: Walks a linked list by testing bit d4 of the byte at a3 and calling another routine when that bit is clear.
- `frag_movem_jsr_clr_cmp_bge_bset_bra`: Short code fragment that copies several registers to or from memory (2 times in a row), then calls the routine whose address is in a2, then clears d2, then compares d0 with 65409, then branches if the comparison was greater or equal, then sets bit 0 of d2, then jumps to another point in the code.
- `frag_cmp_ble_bset_bge_bra`: Short code fragment that compares d0 with 127, then branches if the comparison was less or equal, then sets bit 1 of d2, then compares d1 with 65480, then branches if the comparison was greater or equal, then sets bit 2 of d2, then jumps to another point in the code.
- `frag_cmp_ble_bset_bra`: Short code fragment that compares d1 with 55, then branches if the comparison was less or equal, then sets bit 3 of d2, then jumps to another point in the code.
- `frag_move_movem_and_tst_bpl_bra`: Short code fragment that copies the memory at a4 to d2, then copies several registers to or from memory, then masks d2 with 15, then copies d2 to the memory at a0, then copies several registers to or from memory, then tests d5, then branches if the last result was not negative, then copies a0 to d5, then jumps to another point in the code.
- `update_bounding_box_extents`: Links a node into a doubly-linked list using offsets -16 and +6 relative to A0, then updates global minimum and maximum bounds stored at offsets 13876 and 13878 of the base structure in A6.
- `interpolate_coordinate_x`: Performs linear interpolation on X coordinates using multiplication and division operations based on input parameters.
- `interpolate_coordinate_y`: Performs linear interpolation on Y coordinates using multiplication and division operations with negative constants.
- `interpolate_coordinate_via_division`: Computes (D3 minus D1) multiplied by (127 minus D0), then divides that product by (D2 minus D0) using signed multiply and divide.
- `decompress_rle_to_bitplane_buffer`: Checks for a marker byte of negative 128 at a0 and returns if absent.
- `load_copperlist_and_toggle_flag`: Tests a flag at offset 8602 of the base in A6 to select between two data tables, then writes four entries of split 32-bit values from D0 into the table spaced 8000 bytes apart.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_novella_protection_key`: Displays a prompt string, reads keyboard input via a character-entry routine, then compares the entered text against an expected string stored in a data table using a comparison routine.
- `frag_lea_move_bclr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 6 to d7, then copies the memory at a0 (advancing a0) to d0, then clears bit 1 of an indexed entry from a6, then loops back while counting down d7, then returns.
- `copy_block_to_planar_bitmaps`: Clears bit 1 of a flag byte at the structure in a4 and exits if it was already clear, then loads source and destination pointers from offsets 10 and 14 of that structure and calls another routine to copy a block into planar bitmaps.
- `copy_word_block_to_planar_bitmaps`: Copies a rectangular block of 16-bit words from a source bitmap pointed to by a0 into four planar bitmaps pointed to by a1, writing one word per row at offsets 0, 8000, 12000, and 16000 bytes in the destination.
- `render_bitmask_strip_to_bitmap_2`: Renders a bitmask strip into a four-bitplane bitmap by iterating over rows, rotating each source word right by a shift amount derived from the column offset, ANDing with a mask table entry, ORing in carry-over bits stored in global state at offsets 11292 through 11300 of the base in a6, and writing the result into four planar bitmaps spaced 8000 bytes apart.
- `mask_four_bitplane_words`: Rotates D0 right into D3, ANDs D3 with D1 and ORs in a global word at offset 11292 of the base in A6, then uses the result to clear bits in four longwords at offsets 0, 8000, 15936, and 24064 bytes from A0.
- `frag_ror_move_and_or`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_2`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_3`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `render_bitmask_strip_to_bitmap`: Iterates over rows controlled by an outer counter in d7, processing 16-bit words at offsets 0, 8192, 16384, and 24576 from a base pointer.
- `setup_bitmask_layer_compositing`: Initializes bitmask compositing state by computing row counts, source bitmap pointers, and horizontal shift masks from a parameter block in a4 into a display structure at offsets in a6.
- `frag_ror_and_move`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_2`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_3`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_4`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `composite_bitmask_layer_planes_2`: Composites four 16-bit-wide bitmask layers into a single display bitmap row by row.
- `apply_bitmask_to_display_planes`: For each pixel column across four bitplane display buffers spaced 8192 bytes apart, rotates source data by a shift amount in d0, combines it with persistent state words at offsets 11292 through 11326 of the structure in a6 using AND and OR masks, and writes the result back into each plane buffer.
- `frag_ror_move_and_or_4`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then masks d3 with d5, then merges d3 into the memory at a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_5`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then masks d3 with d5, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `rotate_mask_and_merge_word`: Rotates d3 right by d0 bits, copies the result to d4, then applies masks from d1 and d5 to d3 and ORs in a word from offset 6242 of the structure in a6.
- `composite_bitmask_layer_planes`: Iterates over rows of a four-plane bitmap (each row consisting of four 16-bit words at offsets 0, 8192, 16384, and 24576 bytes from the pointer in a0), applying per-row AND/OR masking using a rotated mask from d0 and global masks stored at offsets 11292-11318 of the data structure in a6.
- `clip_viewport_against_bounds`: Clears two global offset words at offsets 11302 and 11304 from a6, then reads viewport coordinates and boundary values from the parameter block in a4.
- `copy_interleaved_word_planes`: Loads a base pointer from offset 5298 of the structure in a6 and writes two header words (D1 then D0) at offset 4000 of that base.
- `frag_lea_bset_movem_move_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a4, then sets bit 3 of the memory at a4, then copies several registers to or from memory, then copies a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_asl_lea_move_rts`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then loads the address of an indexed entry from a0 into a0, then returns.

### Elite v1.0 (1988)(Firebird)[cr Quaterline].adf bytes 124416-203264 (code never loaded by a reference run)

- `or_constant_into_byte_at_a4`: ORs the constant 67 (bits 0, 1 and 6) into the byte at offset 0 of the structure pointed to by a4, then returns.
