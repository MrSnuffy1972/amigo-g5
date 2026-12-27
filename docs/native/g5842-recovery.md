# Game 5842 (Elite v1.0 (1988)(Firebird)[0115]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05842). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2875702 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 109 of 109 named (0 author symbols), 109 of 109 described (36 by rule, 70 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 512 of 512 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 78848 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2607 of 2607 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1291522 |
| code | 19512 |
| data | 1557991 |
| padding | 21 |
| unused | 6656 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Elite v1.0 (1988)(Firebird)[0115].adf:bootblock | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1996 | 81 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 561 | 25 |
| Elite v1.0 (1988)(Firebird)[0115].adf bytes 124416-203264 (code never loaded by a reference run) | 1 | 24 | 1 |

## Cases handled

- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: custom-format (non-DOS) disk, 1745 non-empty blocks: matched against track-loaded segments
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].ipf: IPF taken as a container (oddisk): every formatted sector read (102 tracks, 100 of them with extra sector-header bytes that only the IPF keeps; 58 unformatted); the same image lies beside it as Elite v1.0 (1988)(Firebird)[0115].adf
- runtime segment an address: 294 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 218 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: bytes 124416-203264 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: 1 logged loads cover 78848 bytes of the image
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: 38 track-loaded blocks found in recovered runtime segments and classified through them
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 2-119 (bytes 1024-61440) outside the filesystem hold data, not code (opcode density 0.032, entropy 6.56)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 121-131 (bytes 61952-67584) outside the filesystem hold data, not code (opcode density 0.001, entropy 7.18)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 143-153 (bytes 73216-78848) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.66)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 164-224 (bytes 83968-115200) outside the filesystem hold data, not code (opcode density 0.052, entropy 6.97)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 231-241 (bytes 118272-123904) outside the filesystem hold data, not code (opcode density 0.000, entropy 6.67)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 407-528 (bytes 208384-270848) outside the filesystem hold data, not code (opcode density 0.049, entropy 6.37)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 538-1283 (bytes 275456-657408) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.18)
- Elite v1.0 (1988)(Firebird)[0115]/Elite v1.0 (1988)(Firebird)[0115].adf: blocks 1287-1759 (bytes 658944-901120) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.24)
- 1 never-loaded region(s), 78848 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `handle_novella_protection_entry` (runtime segment an address): Displays a prompt string, reads an 11-character uppercase word via keyboard input, then compares it against stored entries in a table of three candidates. Kind: manual code-word entry check (Novella Protection). Pass path: The routine as decompiled simply returns (void), suggesting that on a successful word entry the caller continues normally; however the presence of 'NOVELLA PROTECTION VIOLATION' text and the empty call-site list make it difficult to confirm.

## Functions


### Elite v1.0 (1988)(Firebird)[0115].adf:bootblock

- `init_chip_and_copy_boot_code`: Disables all DMA channels and interrupts via custom chip registers, sets bit 7 of two CIA interrupt control registers, installs a vector handler via a supervisor trap call, then copies a block of data from chip RAM to the low memory area at address a fixed address using a byte-copy loop, and finally jumps to the copied code at offset 128 within that region.
- `frag_move_bset_rte`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a7 to d0, then sets bit 13 of d0, then copies d0 to the memory at an offset from a7, then copies the top of the stack to d0, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `assign_joystick_slot_event`: Checks a global flag at offset 14098 and bit 0 of the byte at offset 652 in a6, returning early if either condition fails; otherwise it finds a free slot among four entries by scanning a table or searching backward from a stored index, stores the event code from d0 into the command array at offset 6564, and sets active flags at offsets 6574 or 6576 when the event is 6 or 11.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6 (2 times in a row), then returns.
- `reset_joystick_state_arrays`: Loops four times to set each byte of the command array at offset 6564 to -1, clears four bytes in a global table and four bytes in the active-flag array at offset 6568 to zero, stores -1 into the two index variables at offsets 6574 and 6576, then clears a word at offset 5356 and spins in a tight loop testing that same word until it becomes nonzero.
- `frag_tst_bpl_move_jsr_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 6 to d0, then calls another routine, then returns.
- `clear_first_joystick_active_flag`: Tests the byte at offset 6574 in a6 for a negative value and returns if set; otherwise uses its unsigned value as an index to clear the corresponding byte in a global table and in the active-flag array at offset 6568, then stores -1 back into offset 6574 to mark the slot inactive.
- `frag_tst_bpl_move_jsr_rts_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 11 to d0, then calls another routine, then returns.
- `clear_second_joystick_active_flag`: Tests the byte at offset 6576 in a6 for a negative value and returns if set; otherwise uses its unsigned value as an index to clear the corresponding byte in a global table and in the active-flag array at offset 6568, then stores -1 back into offset 6576 to mark that slot inactive.
- `initialize_sound_channels_in_loop`: Saves all registers, calls a setup routine, then stores three times the value 3 shifted left by one into a global variable.
- `init_sound_channel`: Copies nine bytes of sound parameters into a channel structure, writes AUD0LCH and AUD0LEN for the channel, sets DMACON from the stored value, marks the channel active, and updates a bitmask of used channels.
- `update_sound_channel_state_2`: Clears bit D1 in a global bitmask, computes an index from a table entry, and loads a frequency word from a lookup table indexed by byte 8 of the structure in a1.
- `update_sound_channel_state`: Updates sound channel state by writing zero to AUD0LCH and a word to AUD0LEN, then adjusts a 16-bit frequency counter at a global table pointer with wraparound checks against constants 180 and 428.
- `configure_audio_channels_and_volumes`: Writes four period values from a table into the AUD0PER through AUD3PER hardware registers at 16-byte intervals, then reads DMACONR to preserve existing bits while writing a new DMACON value with bit 15 set to enable DMA. Finally writes four volume bytes from a separate table into the AUD0VOL through AUD3VOL registers.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `frag_clr_lea_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then loads the address of a fixed memory address into a5, then clears the memory at a5, then clears the memory at an offset from a5 (3 times in a row), then returns.
- `handle_sound_channel_command`: Reads a command byte from a global variable; if zero it stores it back, calls another routine, and returns.
- `advance_sound_event_stream_pointer`: Loads a pointer to the current event data from a global table indexed by its argument, then reads a byte at offset 12 of the structure in a0 as an index into that data and increments it.
- `zero_audio_volume_and_flags`: Stores a zero word at four consecutive offsets (0, 16, 32, and 48 bytes) from the custom chip audio volume base address, then switches to a global variable area and stores zero bytes at three consecutive locations starting at offset 0.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `shift_joystick_bits_into_buffer`: Reads the byte at offset 4 of the structure in a0 as a write position, then loops up to eight times: if bit 0 of a global bitmask is set it copies one byte from a source table indexed by the loop counter into the buffer at the current position, shifts the bitmask right by one, and increments the counter; after the loop it writes -1 as a terminator and clears offset 36 of the structure.
- `compare_pair_compute_difference`: Compares two byte indices, selects one branch or the other, reads a 16-bit value from a table indexed by each, stores the first into a global slot via a pointer offset by another global, computes the absolute difference of the two values and stores it in a global word.
- `load_input_mapping_from_table`: Uses byte 80 of the structure in a0 as an index into a global table, then copies six bytes from that table entry into fields at offsets 96, 84, 88, 92, 112 and 104 of the structure.
- `update_audio_channel_from_sound`: Reads a sound index from offset 76 of the structure in a0, looks up an entry in a table at offset 124C, stores a flag byte to offset 120, computes a length value (either sum of two words or a single word depending on the flag), then writes that halved length to AUD0LEN and a pointer from a secondary table to AUD0LCH and another global, selecting the channel by an index stored at a global byte.
- `copy_word_between_indexed_tables`: Reads a byte from offset 8 of the structure in a0, shifts it left by one to form an index into a global table, and fetches a 16-bit word from that table.
- `reset_audio_periods_and_volumes`: Writes four period values from one table into the AUD0PER through AUD3PER hardware registers, reads DMACONR to preserve bits while writing DMACON with bit 15 set, then writes four volume bytes from a second table into AUD0VOL through AUD3VOL. Unlike a similar routine it does not save and restore registers on the stack.
- `frag_moveq_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then loads 0 into d3, then loads 0 into d4, then loads 0 into d5, then loads 0 into d6, then loads 0 into d7, then returns.
- `handle_cia_timer_interrupt`: Checks bit 3 of the custom interrupt request register; if set, reads the CIAA interrupt control register and if its bit 3 is also set, calls a keyboard-read-and-set-timer routine.
- `handle_joystick_interrupt`: Amiga custom-chip interrupt handler that reads INTREQR at offset 30 of the custom chip base and dispatches on three bits.
- `frag_movem_movea_move_moveq_btst_beq_as`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then loads 7 into d1, then tests bit d1 of d0, then branches if the last result was zero, then loads 1 into d0, then shifts d0 left by d1, then copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_addq_cmp_bls_movem_rte`: Short code fragment that adds 1 to d1, then compares d1 with 10, then branches if the comparison was lower or same (unsigned), then restores saved registers from the stack, then returns from the exception.
- `frag_movem_lea_move_btst_beq_rte`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d0, then tests bit 11 of d0, then branches if the last result was zero, then copies 2048 to the memory at an offset from a0, then restores saved registers from the stack, then returns from the exception.
- `process_cia_interrupt_request`: Checks bit 13 of the custom chip INTREQR register and if set, tests bit 0 of CIAA_ICR; when that is also set it clears bit 6 of CIAA_CRA and acknowledges the interrupt by writing 8192 to INTREQ. Returns via RTE after restoring D0 and A0.
- `update_ship_weapon_state`: If a global countdown is zero, sets a global flag byte; otherwise computes an offset from the countdown and a global base value, stores it at offset 84 of the structure in a0, writes constants to offsets 102, 64, 66, and 88 of that structure, then decrements the countdown.
- `run_main_game_frame_tick`: Saves all registers, sets byte 5356 of the structure in a6 to 255, increments a word counter at offset 266, clears a global variable at offset 14092, and calls two sub-routines.
- `read_cia_keyboard_and_set_timer`: Reads the CIAA keyboard serial data register into D1, inverts and rotates it, then sets bit 6 of CIAA_CRA. If the resulting byte is below 249 it calls another routine, then writes 108 to CIAB_TAHI and 0 to CIAB_TALO to set a timer value.
- `toggle_flag_and_call_handler`: Tests whether a signed byte in D1 is negative; if so it clears bit 7 of D1 and writes zero to a byte at offset 5370 plus the index from D1 in the structure pointed to by a6.
- `build_target_selection_bitmask`: Clears D0 then iterates over a signed-short terminated table pointed to by a0; for each outer non-negative entry it scans inner entries until a negative sentinel, and if the byte at offset 5370 of the structure in a6 indexed by the inner value is nonzero, sets the bit corresponding to the outer entry in D0.
- `tick_counters_and_refresh_display`: Decrements a word at offset 5268 of the structure in a6; when it reaches zero it reloads it with 50 and checks a flag at offset 6386.
- `frag_movea_move_clr_jmp`: Short code fragment that copies the top of the stack to a0, then copies the memory at an offset from a6 to the stack, then clears the memory at an offset from a6, then jumps to the address in a0.
- `process_joystick_input_and_ship_drift`: Reads joystick input via a bitmask scan over a table of four axes, applying incremental drift to ship velocity fields at offsets 552 and 556 in the structure pointed to by a6 with a cycling direction index.
- `frag_tst_bne_move_asl_lea_movea_jmp`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `check_flag_and_adjust_counter`: Tests bit 0 of a global byte at offset 5269 of the structure in a6 and branches away if set; otherwise reads a word from offset 11232, tests the sign of a word at offset 11234, adds 512 to D0, compares it with 3584, and if equal inverts the word at offset 11234 before branching onward.
- `frag_sub_cmp_bne_not_move_lea_rts`: Short code fragment that subtracts 512 from d0, then compares d0 with 1024, then branches if the last result was not zero, then inverts the memory at an offset from a6, then copies d0 to the memory at an offset from a6, then loads the address of a fixed memory address into a0, then copies d0 to the memory at an offset from a0, then returns.
- `increment_blink_timer_update_color`: Increments a short counter at offset 11230 of the structure in a6; when it reaches 30 the counter is cleared, a second global short at offset 11228 is toggled via bitwise NOT, and depending on whether the toggled result is zero, either 3840 or 4095 is written to the custom chip COLOR14 register.
- `rotate_palette_and_copy_colors`: Tests bit 0 of a global byte at offset 5269; if set, it rotates four words in a palette table left by one position (moving word 0 to the end), then copies those four words into the hardware COLOR07 register block starting at offset 4 of that register area.
- `read_joystick_and_button_states`: Reads JOY0DAT to compute deltas for two axes by subtracting previously stored bytes at offsets 14070 and 14072, adding the signed differences to accumulated shorts at offsets 14034 and 14036.
- `frag_mulu_add_movea_move_lsr_and_lea_rt`: Short code fragment that multiplies d1 by 40 (unsigned), then adds the memory at an offset from a6 to d1, then copies d1 to a0, then copies d0 to d1, then shifts d1 right by 3, then masks d1 with 32766, then loads the address of an indexed entry from a0 into a0, then returns.
- `frag_mulu_add_movea_move_lsr_and_lea_rt_2`: Short code fragment that multiplies d1 by 40 (unsigned), then adds the memory at an offset from a6 to d1, then copies d1 to a0, then copies d0 to d1, then shifts d1 right by 3, then masks d1 with 32764, then loads the address of an indexed entry from a0 into a0, then returns.
- `frag_tst_beq_clr_move_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then clears the memory at an offset from a6, then copies 4 to the memory at an offset from a6, then clears the memory at an offset from a6, then copies 32832 to a fixed memory address, then clears the memory at an offset from a6, then returns.
- `blit_bitmask_to_bitmap_planes_2`: Draws a rectangular region onto four Amiga bitmap planes spaced 8000 bytes apart by applying a bitmask from a lookup table indexed by a sub-routine result.
- `blit_bitmask_to_bitmap_planes`: Loops D6 times, applying a two-color bitmask (D7 for clear mask, D0 for set mask) to four bitmap planes spaced 8000 bytes apart from the pointer in a0.
- `blit_bitmask_to_bitmap_directional`: Similar to a bitmask blit routine but tests whether D4 is negative to choose between two loop bodies.
- `blit_bitmask_across_planes`: Loops over rows of a four-plane bitmap pointed to by a0, applying a two-color mask: ORing the current pattern from d5 into one plane word and ANDing with d7 then ORing with d0 masked source data from a1 into the corresponding words 8000 bytes apart.
- `apply_bitmask_to_bitmap_planes`: Loops over rows of a bitmap pointed to by a0, applying a two-color mask: ANDing with D7 and ORing with (D0 AND source data from a1) at four interleaved bitplane offsets spaced 32768 bytes apart.
- `apply_partial_bitmask_strip`: Computes a horizontal pixel count from d2 minus d0 plus one, then selects two 32-bit masks from a table indexed by the lower five bits of d0 and the combined width: one mask is complemented to clear target bits and the other provides source bits.
- `fill_bitmap_planes_with_mask`: Calls a bitmask routine with a mask from a table indexed by the lower bits of d2, then fills four bitmap planes (each plane 8000 bytes apart) by copying longwords from a source buffer in a1 across each plane using an inner loop.
- `blit_masked_bitmap_rows`: Compares D1 with D3 to determine row count, optionally swaps them, then calls another routine to obtain a mask word from a lookup table indexed by the low nibble of D0 shifted left by 2.
- `apply_bitmask_to_four_planes`: Loops four times, clearing bits in the word at a0 with the complement of d0 and then setting bits from d0 ANDed with successive words read from a1.
- `iterate_linked_list_entries`: Advances past a word pointer in a0, tests whether the next word is negative to decide whether to continue looping, loads three preceding words into d1 through d3, pushes a0 onto the stack, calls another routine via bsr, restores a0 from the stack, and branches back to repeat the loop.
- `frag_lea_moveq_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads 15 into d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `rasterize_sprite_pair_lines_3`: Computes clipped screen coordinates from two global values by negating them and adding 63, storing results at offsets 8108 and 8106 in the a6-relative data area.
- `rasterize_sprite_pair_lines_2`: Reads two sprite entries (linked via pointer at offset 6 of the first), extracts screen X and Y coordinates from each, adjusts them by adding 159 to X and computing 63 minus Y, then selects whichever sprite has the smaller Y as the starting one.
- `rasterize_sprite_pair_lines`: Fills a word array at a fixed memory location by iterating over sprite entries from two tables indexed via a base pointer and offset, computing per-row pixel spans with offsets of 159 and 63 added to source coordinates, then stepping through rows using Bresenham-style delta accumulation to write interpolated values into the output buffer.
- `render_sprite_pair_with_blitter`: First fills a word array via a row-copy loop that steps by a source delta, then iterates over sprite entries from two tables at offsets a fixed address and a fixed address, computing screen coordinates and calling a blit routine for each pair.
- `update_viewport_and_draw_lines`: Sets a viewport offset word at offset 8598 of the structure in a6 to 8118, then iterates up to 3 entries from a lookup table, testing each entry's bit against a flag byte at offset 13874; for each set bit it calls a drawing routine with the current viewport offset and adjusts the offset afterward.
- `frag_move_movem_tst_bmi_bra`: Short code fragment that copies 8118 to d0, then copies d0 to the memory at an offset from a6, then restores saved registers from the stack, then tests d5, then branches if the last result was negative, then jumps to another point in the code.
- `frag_addq_dbra_bra`: Short code fragment that adds 4 to a0, then loops back while counting down d7, then jumps to another point in the code.
- `set_flag_and_test_node_bits`: Sets bit 7 of the byte at a3, loads d5 with 255, writes 32767 to offset 5400 and 32768 to offset 5402 of the structure in a6, then tests bit d4 in the word at a4.
- `traverse_bitmapped_linked_list`: Walks a linked list whose nodes are pointed to by a3, testing individual bits selected by d4 in each node's flag byte.
- `frag_movem_jsr_clr_cmp_bge_bset_bra`: Short code fragment that copies several registers to or from memory (2 times in a row), then calls the routine whose address is in a2, then clears d2, then compares d0 with 65409, then branches if the comparison was greater or equal, then sets bit 0 of d2, then jumps to another point in the code.
- `frag_cmp_ble_bset_bge_bra`: Short code fragment that compares d0 with 127, then branches if the comparison was less or equal, then sets bit 1 of d2, then compares d1 with 65480, then branches if the comparison was greater or equal, then sets bit 2 of d2, then jumps to another point in the code.
- `frag_cmp_ble_bset_bra`: Short code fragment that compares d1 with 55, then branches if the comparison was less or equal, then sets bit 3 of d2, then jumps to another point in the code.
- `frag_move_movem_and_tst_bpl_bra`: Short code fragment that copies the memory at a4 to d2, then copies several registers to or from memory, then masks d2 with 15, then copies d2 to the memory at a0, then copies several registers to or from memory, then tests d5, then branches if the last result was not negative, then copies a0 to d5, then jumps to another point in the code.
- `update_bounding_box_extents`: Links a node into a doubly-linked list using offsets -10 and +6 relative to a0, then updates global minimum and maximum bounds at offsets 13876 and 13878 of the base structure in a6.
- `interpolate_coordinate_x`: Performs linear interpolation on an X coordinate by computing (d2 - d0) * (55 - d1) / (d3 - d1) and adding the result to d0.
- `interpolate_coordinate_y`: Performs linear interpolation on a Y coordinate by computing (d2 - d0) * (-56 - d1) / (d3 - d1) and adding the result to d0.
- `interpolate_coordinate_z`: Performs linear interpolation on a Z coordinate by computing (d3 - d1) * (127 - d0) / (d2 - d0) and adding the result to d1.
- `decompress_rle_to_bitmap_planes`: Checks that the byte at a0 equals negative 128, then skips past a 34-byte header and decodes a run-length-compressed stream from a0 into four bitmap planes pointed to by a1.
- `load_copperlist_and_toggle_flag`: Tests a flag at offset 8602 of the base in a6 to select between two data tables, then writes four entries of 32-bit values from d0 into the table spaced 8000 bytes apart.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads 15 into d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_novella_protection_entry`: Displays a prompt string, reads an 11-character uppercase word via keyboard input, then compares it against stored entries in a table of three candidates.
- `frag_lea_move_bclr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 6 to d7, then copies the memory at a0 (advancing a0) to d0, then clears bit 1 of an indexed entry from a6, then loops back while counting down d7, then returns.
- `copy_words_to_planar_bitmaps`: Clears bit 1 of a byte at the structure in a4 and, if that bit was set, loads two pointers from offsets 10 and 14 of the structure and calls another routine to copy a block of 16-bit words between them.
- `copy_word_block_to_planar_bitmaps`: Copies a rectangular block of 16-bit words from a source bitmap pointed to by a0 into two planar bitmaps pointed to by a1, writing one word per row at offsets 0, 8000, and 12000 bytes (and one word at offset 4000 bytes) in the destination.
- `render_bitmask_strip_to_bitmap_2`: Sets up bit-shift parameters from a bitmask column offset using a lookup table, stores a horizontal mask word at offset 11292 in the global state area, then loops over rows copying four interleaved bitplane words per row from source to destination and applies a rotated bitmask via AND operations across all four bitplanes.
- `apply_mask_to_four_bitplanes`: Rotates d3 right by one bit into d4, combines it with d1 and a global mask at offset 11292, then ANDs the result into four bitplane pointers spaced 8000 bytes apart from a0.
- `frag_ror_move_and_or`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_2`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_3`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `render_bitmask_strip_to_bitmap`: Iterates over rows controlled by an outer counter in d7, processing 16-bit words at offsets 0, 8192, 16384, and 24576 from a base pointer.
- `setup_bitmask_compositing_state`: Initializes bitmask compositing state by computing row counts, source bitmap pointer, top/bottom edge masks from a lookup table indexed by nibble values in the parameter block, and a display pattern word (one of two constants selected by a threshold comparison on the bottom-edge nibble).
- `frag_ror_and_move`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_2`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_3`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_and_move_4`: Short code fragment that rotates d3 right by d0, then masks d3 with d2, then copies d3 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `composite_bitmask_planes_2`: Composites four bit-plane bitmaps (at offsets 0, 8000, 16000, and 24000 bytes) row by row into a destination buffer via a2, applying horizontal bitwise-rotate masking from d0 and edge-clamping masks stored at global offsets in a6.
- `apply_bitmask_to_display_planes`: For each pixel column, rotates a 16-bit pattern by a shift amount, combines it with a source mask and optional extra masks selected by row index, then ANDs the result into four display plane buffers at offsets 0, 8000, 16000 and 24000 bytes from a base pointer.
- `frag_ror_move_and_or_4`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then masks d3 with d5, then merges d3 into the memory at a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `frag_ror_move_and_or_5`: Short code fragment that rotates d3 right by d0, then copies d3 to d4, then masks d3 with d1, then merges the memory at an offset from a6 into d3, then masks d3 with d5, then merges d3 into the memory at an offset from a0, then masks d4 with d2, then copies d4 to the memory at an offset from a6, then copies the memory at a1 (advancing a1) to d3.
- `apply_bitmask_to_word_fields`: Rotates D3 right into D4, ANDs D3 with a mask in D1 and ORs the result into a word at offset 16000 of the structure in a0.
- `composite_bitmask_planes`: Iterates over rows of a multi-planar bitmap (four bit-planes at offsets 0, 8192, 16384, and 24576 bytes from the row pointer), compositing each plane with AND/OR masks from global state variables in a6 using a rotate-by-count operation on d0.
- `check_viewport_boundary_clipping`: Reads two coordinate pairs from the structure in a4 and compares them against boundary values at offsets 22, 24, 26, and 28 to detect out-of-bounds conditions.
- `copy_interleaved_word_planes`: Loads a base pointer from offset 5298 of the structure in a6 and writes two header words (D1 then D0) at offset 4000 of that base.
- `frag_lea_bset_movem_move_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a4, then sets bit 3 of the memory at a4, then copies several registers to or from memory, then copies a0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_asl_lea_move_rts`: Short code fragment that shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to d0, then loads the address of an indexed entry from a0 into a0, then returns.

### Elite v1.0 (1988)(Firebird)[0115].adf bytes 124416-203264 (code never loaded by a reference run)

- `set_bits_in_byte_at_a4`: ORs the constant 67 (bits 0, 1 and 6) into the byte at offset 0 of the structure pointed to by a4, then returns.
