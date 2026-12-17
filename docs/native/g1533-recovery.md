# Game 1533 (gem'x (1991)(demonware)[cr][t +3 gin]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01533). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (912606 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 169 of 169 named (0 author symbols), 169 of 169 described (15 by rule, 13 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 514 of 514 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 270336 bytes, 97 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5466 of 5487 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4614 |
| code | 5500 |
| data | 558437 |
| padding | 1015 |
| unused | 343040 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:Game | 1 | 479 | 19 |
| Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 607 | 28 |
| Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:Game#unpacked | 1 | 4132 | 97 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 57 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 77 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 56 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 29 | 2 |

## Cases handled

- reference run failed (Karl 4 Nov 2026): run play-long-joy slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 31745 of its 32343 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-keys slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 31745 of its 32343 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run failed (Karl 4 Nov 2026): run play-long-mixed slid through memory (an address: 2 64 KB pages each with >= 29491 distinct PCs executed, 31745 of its 32343 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- runtime segment an address: 290 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gem'x (1991)(demonware)[cr][t +3 gin]/Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:Game: crunched executable unpacked with ancient scan (IMP: File Imploder, 178268 -> 270336 bytes), 45 of 118 windows confirmed in reference RAM, loaded at an address: recovered as u3
- RAMSCAN: 8 confirmed routine segment(s) from the run-end RAM image, 1390 bytes, added as run-time units
- gem'x (1991)(demonware)[cr][t +3 gin]/Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:Game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:Game

- `program_entry_setup_display`: Serves as the program entry.
- `close_handle_and_reply`: When a stored handle is nonzero, closes a DOS handle, forbids task switching and replies to a message.
- `call_graphics_library_function`: Calls a graphics library function at a fixed offset from a stored library base and returns.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `write_text_via_dos`: Returns at once when a control word is zero.
- `conditionally_flush_cpu_caches`: Calls a library routine through a pointer read at a fixed offset when a word in a structure exceeds a threshold, then calls a second library routine.
- `write_dma_and_interrupt_control`: Writes to the DMA control and interrupt enable registers, where bit 15 of the written value selects enable or disable.
- `pass_control_to_routine`: A two-instruction routine that only passes control on to one other routine.
- `set_background_color_and_dma`: Writes the background color register and the DMA and interrupt enable registers, and calls three other routines.
- `setup_imp_marker_and_hardware`: Refers to the text IMP! and touches two custom hardware registers, and calls three other routines.
- `select_and_copy_loader_image`: Checks a byte in a header and branches to one of two paths: one copies a block of longwords to a fixed destination, the other matches a name against a table, uppercases a string, copies a larger block and patches words according to a flag.
- `copy_block_and_patch_jump`: Copies a block of longwords to a fixed destination, calls one routine, then writes words chosen by the bits of a flag, followed by a jump-style word and a routine address.
- `reset_cia_serial_interrupt_state`: If a flag bit is set, it sets another bit, calls one routine and clears that bit again.
- `send_keyboard_serial_sequence`: Calls one routine, then repeatedly writes two fixed byte values to the keyboard serial register, waiting on a status bit after each write.
- `update_key_state_from_byte`: Updates a 16-bit state word from one input byte: certain specific byte values set the state or XOR it with fixed constants, and the state is then replaced by a bit-rotated form of the inverted byte.
- `copy_and_uppercase_string`: Copies two bytes from the source pointer into a local buffer and null-terminates it, then converts any lowercase letters in that buffer to uppercase by subtracting 32.
- `copy_matched_table_block`: Searches a table of entries by comparing bytes of a name, copies a block of longwords for the matched entry, then calls one routine.
- `copy_longword_block_to_destination`: Looks up a source offset from a table entry, copies longwords to a destination until the source end is reached, then calls one routine.
- `unpack_imp_packed_data`: Checks for the IMP! magic word and, when it matches, unpacks the packed data backwards by reading a bit stream and copying runs of bytes.

### Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_temporary_interrupt_handler`: Saves a few system values, clears a block of longwords, installs an interrupt handler routine, and waits in a loop on a flag before restoring the saved values.
- `open_graphics_and_reset_hardware`: Opens the graphics library by name and closes it again, and writes to the audio, DMA and interrupt control registers, including the copper location registers.
- `read_masked_interrupt_request_bits`: Reads the interrupt request register, masks the result with a fixed bit pattern and stores it in a global variable.
- `run_next_nonempty_table_handler`: Steps a stored index backwards through a table in eight-byte steps until it finds a non-empty entry, calls that entry as a routine, and advances the index by one entry when the result is non-zero.
- `adjust_word_nibbles_toward_target`: Walks two arrays of 16-bit words together and increments each word of the first array in steps of 1, 16 or 256 until each nibble matches the second array.
- `decrement_word_nibbles_toward_target`: Walks two arrays of 16-bit words together and decrements each word of the first array in steps of 1, 16 or 256 until each nibble matches the second array.
- `process_yes_no_selection`: Manages a YES/NO selection state machine with three phases, reading mouse button from POTGOR and fire button from CIAA_PRA to toggle a bitmask at offset 4C2, then copies glyph strings from a table into the display buffer via copy_text_glyphs_to_buffer.
- `update_mouse_position_counter`: Clamps a counter between zero and a fixed maximum, stores a shifted copy of it in a byte, and writes a fixed word pattern to a small block with one indexed word replaced.
- `copy_text_glyphs_when_idle`: If a state byte is not already one, it sets it and, unless a completion flag is set, copies the glyph columns for each character of the text string into a buffer.
- `copy_text_glyphs_to_buffer`: Copies the glyph columns for each character of a null-terminated text string into a buffer, moving to a new line after a fixed number of characters.
- `advance_frame_counter_and_fill`: Increments a counter and, once it passes three, calls another routine, copies a few global words, writes a block of words from a global value and increments a byte counter.
- `fill_block_and_increment_counter`: Calls one routine, copies a few global words, writes four words from a global value into a block, and increments a global counter.
- `manage_screen_state_transitions`: Dispatches based on a global state word, performing initialization such as setting the COP2LCH copper-list pointer and clearing several global counters before calling another routine to decode text.
- `frag_btst_beq_clr_bra`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then clears d0, then jumps to another point in the code.
- `reset_selection_and_clear_timers`: Clears several global words and bytes used for selection state and timers, increments a counter at offset 1376, calls another routine when that counter reaches 4, then if a threshold byte exceeds 15 it clears multiple status globals, subtracts 16 from a timer value, sets a flag byte to 1, and conditionally overwrites the timer with 4.
- `frag_clr_addq_cmpi_blt_bsr_move_ble_bra`: Short code fragment that clears d0, then adds 1 to a fixed memory address, then compares a fixed memory address with 4, then branches if the comparison was less, then calls another routine, then copies 0 to a fixed memory address, then compares a fixed memory address with 15, then branches if the comparison was less or equal, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `decode_text_string_to_glyph_buffer`: Checks a global flag; if zero, advances a pointer past a number of blocks of size 2268 determined by a global count, then iterates through a null-terminated source string reading each byte.
- `map_character_glyph_data`: Subtracts 32 from a byte value in d0, divides by 40 and multiplies by 280 to compute an offset into a source table in a1, then copies eight bytes at stride 40 from the computed source location into the output buffer pointed to by a2 at stride 80.
- `frag_move_rts_2`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_addq_cmpi_blt_lea_move_jsr_addi_rt`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 4, then branches if the comparison was less, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 4 to d5, then calls another routine, then adds 1 to a fixed memory address, then copies 0 to a fixed memory address, then returns.
- `frag_lea_move_jsr_addi_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 4 to d5, then calls another routine, then adds 1 to a fixed memory address, then returns.
- `open_cia_resources_and_libraries`: Opens the named resources b.resource and ciab.resource and the graphics library, and closes the library again, touching the port registers of both CIA chips along the way.
- `call_library_offset_entry`: Calls one library function through a fixed jump-table offset and is called by two routines.
- `compute_divided_byte_pair`: Clamps d0 to a minimum of 32, divides a global longword by that clamped value using divu, then stores the low byte of the quotient at offset 1536 and the high byte at offset 1792 from a base pointer loaded from a global variable.
- `frag_move_lsr_rts`: Short code fragment that copies d2 to the memory at an offset from a4, then shifts d2 right by 8, then copies d2 to the memory at an offset from a4, then returns.
- `build_linked_slot_table`: Scans a byte table until a terminating value, then builds a set of linked slots by zeroing words and storing pointers to them, and finally sets flag bits and clears several words.
- `clear_audio_dma_channels`: The routine writes zero to four audio volume registers and to a global variable, then writes a non-zero value to the same global variable and writes to DMACON and a custom hardware register.

### Gem'X (1991)(Demonware)[cr][t +3 GIN].adf:Game#unpacked

- `initialize_display_and_run_loop`: Sets display window, copper and DMA registers, copies two blocks of 80 words, then runs a long loop that waits on a counter range, calls many routines and adds values in binary-coded decimal.
- `run_routine_group_by_flag`: Calls one routine, then calls a second routine four times when bit zero of a global flag is set.
- `poll_table_value_until_change`: Repeatedly reads a word from a table selected by bits one to three of a global value until the word differs from that value, then stores it in the global.
- `return_table_entry_by_index`: Returns a 32-bit entry from a fixed table, selected by bits one and two of a global value.
- `call_routine_unless_flag_bit`: Calls a routine only when bit one of a global value is clear, then returns.
- `call_and_pass_through_d0`: Calls a routine and then returns the value that data register D0 held on entry.
- `run_raster_synced_steps`: Runs 51 steps: each step waits until a status bit is set and a position word lies inside a fixed range, then calls three routines.
- `copy_block_selected_by_flags`: Selects a byte from a table using a global value, then copies 1314 words from one of two source areas into one of two destination areas, chosen by bits of global values.
- `blit_four_passes_busy_wait`: Sets fixed blitter control, mask and modulo registers, then runs four blits.
- `blit_four_passes_fixed_source`: Runs four blits with the same fixed source pointer after setting the blitter control and mask registers.
- `blit_four_passes_copy`: Sets blitter control and mask registers for a copy, then runs four blits whose source pointer advances by 1280 bytes and destination pointer by 10240 bytes, waiting for the busy bit before each start.
- `blit_fixed_a_four_passes`: Runs four blits with a fixed A pointer and advancing B, C and D pointers, after setting the same control and mask registers and waiting for the busy bit before each start.
- `find_active_cell_for_update`: Scans backward through a byte table in steps of 16 for an entry above three.
- `frag_subi_suba_rts`: Short code fragment that subtracts 16 from d3, then subtracts 16 from a1, then subtracts 16 from d0, then subtracts 640 from d1, then returns.
- `add_offset_register_pair`: Adds 16 to the first input register and 640 to the second, and returns the two results packed as a 64-bit value.
- `queue_cell_update_if_valid`: Checks a global value and two table bytes: it calls two routines and returns when the global is zero or fourteen, or when the first table byte is above three or the second is below four.
- `clear_cell_update_flag`: Clears the status byte that marks a pending cell update.
- `advance_position_and_check_end`: Adds 40 to a stored word and adds it to a stored position.
- `queue_second_cell_update`: Performs the same checks as the cell-update queueing routine on a second set of table entries and state.
- `clear_second_update_flag`: Clears the status byte that marks the second pending update.
- `run_raster_synced_passes`: Repeats a four-call pass while a global value is nonzero.
- `allocate_free_slot_index`: Advances a 4-bit index and searches a 16-entry table, offset by a value from another table, for a free entry.
- `decrement_bcd_timer`: Decrements a global counter held in binary-coded decimal.
- `increment_and_split_digits`: Increments a global value, converts it to a tens digit plus 27 and then to a units digit plus 27, leaving the units value in the global, and calls a routine.
- `call_routine_if_mismatch`: Calls a routine under a condition that the listing shows only as a global compared with itself, and returns.
- `frag_lea_move_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_move_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `call_three_routines_if_mismatch`: Calls three routines under a condition that the listing shows only as a global compared with itself, and returns.
- `update_nibble_lookup_tables`: Checks if a value in a global variable has changed; if so, it updates that global variable and calls a routine to copy a nibble table into a buffer, followed by two additional calls to copy specific bytes from other global variables into subsequent positions in that same buffer.
- `copy_nibble_table_into_buffer`: Copies two groups of 14 bytes from a table into a buffer at specific offsets, with the first group using high nibble and second group using low nibble of input word.
- `clear_flags_and_reset_global`: Tests the second byte at the address register: when it is above five, it clears bit six of the first byte if set and calls routines.
- `sum_three_bcd_bytes`: Adds the bytes of the input word as binary-coded decimal values, applying decimal adjustment after each addition, and leaves the total in the global.
- `add_offset_entry_by_code`: Finds the first unused six-word entry in a fixed table, scanning until a negative end marker.
- `update_table_entries_within_limits`: Walks a table of records until a negative end marker.
- `store_four_packed_bytes`: Writes four bytes through the address register: the low byte of the first input, the second input shifted right by one, the first input plus 18, and a flag byte whose bits record bit eight of the first input, bit eight of the sum, and the low bit of the second input.
- `copy_words_and_state_bytes`: Copies 1314 words from one of two tables, chosen by a global flag, into a fixed buffer, then copies 16 bytes from the global area into another table.
- `restore_sixteen_state_bytes`: Copies 16 bytes from a fixed table back into the global area.
- `countdown_with_reload`: Decrements a global countdown and, when it reaches zero, reloads it and calls routines.
- `pick_table_word_by_offset`: Looks up a 16-bit word from a table by offset, checking up to three candidate positions spaced 16 bytes apart.
- `check_tables_match_set_flag`: Compares the low byte of each of 80 words in one table with the second byte of each word in another table.
- `frag_move_rts`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then returns.
- `copy_low_bytes_from_table`: Copies the low byte of each of 80 words from a fixed table to consecutive bytes at the buffer pointer held in the global, then returns the input registers unchanged.
- `compare_and_rewrite_eighty_entries`: Steps the buffer pointer back by 80 bytes, then runs four passes over 80 entries, calling a routine on each mismatch.
- `run_timed_passes_until_zero`: Starts a global counter at 1 and repeats timed passes: each waits for a status bit and a position window, calls two routines, and decrements the counter.
- `init_tables_then_timed_loop`: Sets several counters and table entries, then splits each of 80 source bytes into a value masked to bits five to seven and one masked to bits zero to four, storing them in two tables.
- `pause_hundred_steps`: Counts a 100-step delay loop and returns.
- `store_display_pointer_table`: Writes eight 32-bit address values into the structure at the address register and two 16-bit values of 144 at fixed offsets.
- `blit_four_passes_fixed_pointer`: Sets blitter control and mask registers with a different control word, then runs four blits with a fixed A pointer and advancing B and D pointers, waiting for the busy bit before each start.
- `decrement_step_counter_and_reset`: Counts down a step counter: while it is nonzero it decrements it and moves two pointers back by 16 bytes.
- `decrement_second_step_counter`: Counts down a second step counter: while it is nonzero it decrements it and moves two pointers back by 16 bytes.
- `decrement_third_step_counter`: Counts down a third step counter: while it is nonzero it decrements it and moves two pointers back by 16 bytes.
- `decrement_fourth_step_counter`: Counts down a fourth counter: when it is nonzero it clears the global flag, decrements the counter and moves two pointers back by 16 bytes.
- `run_timed_column_update_loops`: Runs timed nested loops that wait for a status bit and a position window, then walk two pointer sets across rows, calling routines when a table entry's low five bits exceed three.
- `init_column_pointer_state`: Stores fixed addresses and starting values into twelve globals that describe two table walks, setting their starting counters to 0 and 1.
- `run_blit_list_until_end`: Reads a list of table entries one at a time.
- `fill_track_buffer_with_pattern`: Fills a block of memory with an alternating 170 pattern, writes two sync-style words into a fixed buffer, and then runs a loop calling a helper twice per iteration.
- `encode_mfm_clock_longword`: Encodes one longword of clock and data bits: it inverts the data bits in alternating positions, derives the clock bits from neighbouring bits, takes the top bit from the low bit of the preceding byte, and stores the result at the address register.
- `wait_until_counter_matches`: Repeatedly calls another routine while a short value held in a register differs from a global variable, looping until the two are equal.
- `set_flag_and_wait_for_clear`: Sets bit 1 of a global variable, calls two helper routines, then repeatedly calls two helpers while bit 4 of that variable stays set.
- `copy_global_to_itself`: Assigns a global variable to itself, leaving its value unchanged, and then returns.
- `set_bit_and_decrement_counter`: Sets bit 1 of a global variable, calls one helper routine, decrements a counter global variable by one, and then writes the flag variable back to itself.
- `clear_bit_and_increment_counter`: Clears bit 1 of a global variable, calls one helper routine, increments a counter global variable by one, and then writes the flag variable back to itself.
- `wait_for_bit_set`: sets a bit in a global variable and enters a loop that waits until that bit is set.
- `clear_bit_and_wait_clear`: Clears the top bit of a global variable, writes it back, then repeatedly reads it until a particular bit is clear.
- `frag_move_bset_rts_addq_bclr`: Short code fragment that copies 249 to a fixed memory address, then sets bit 7 of a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns, then adds 3 to d0, then copies 249 to d7, then clears bit d0 of d7, then copies d7 to a fixed memory address, then returns.
- `toggle_cia_timer`: Updates a global byte and sets a bit in a global variable, then configures CIA timer registers and waits for an interrupt flag to be set via a loop.
- `write_table_values`: Loops four times to store a sequence of 16-bit values into a table starting at a specific memory address, then writes several 32-bit constants to the end of that table.
- `update_joystick_driven_counters`: Reads the joystick data to update two separate counters in global memory, applying clamping limits to each.
- `update_sprite_and_color_parameters`: Updates four sets of counters in global memory, modifies sprite position registers, and calculates a new color value by bit-manipulating two global words before storing the result in a table and calling another routine.
- `update_color_register`: Decrements a global word, wraps it to a specific range if it becomes negative, and then loads a word from a table into the custom color register at offset a fixed address.
- `update_color_counter`: Decrements a global word and, depending on its value, either adds or subtracts a constant and updates a custom color register.
- `update_table_pointers`: Decrements a global word and, if it reaches zero, copies seven longwords from a table to two different destination locations and updates a global index from another table.
- `configure_graphics_parameters`: Sets several hardware-related values in a structure via a5, then enters a nested loop that updates pointers and values based on a global table.
- `reset_graphics_structure`: Calls another routine to shift memory and then clears several fields in a structure pointed to by a5.
- `initialize_cia_serial`: Sets a global address, configures CIA control and interrupt registers, and sets the CIA timer low byte.
- `copy_and_split_table_entries`: Walks backward through 32 words of a global variable block from a source area, copying each word and then writing nibble-derived byte values from it into two separate tables.
- `toggle_flag_and_transform_nibble_tables`: Toggles a global flag and, when it becomes zero, processes 32 words of a global table by doubling bytes, adding values from two tables into a third, and recombining nibbles into a word, then optionally calls another routine.
- `copy_words_backward_block`: Copies 32 consecutive 16-bit words from one position in a global variable block to another, advancing forward through the block one word at a time.
- `unpack_nibbles_into_tables`: Iterates over 32 words, storing each word's low nibble, high nibble and middle nibble into three separate tables while also writing the original word back in place.
- `update_game_state_and_timers`: Updates a global counter, performs several table lookups to update global pointers and values, and executes a BCD-based countdown loop.
- `initialize_global_counters`: Decrements a global byte, calls a routine at a fixed address if the byte reaches zero, and then updates two other global bytes and a third global byte based on the results.
- `update_input_state`: Compares a byte from a structure at offset 10 of a5 with a global byte, and if they differ, updates the global byte and modifies a global word based on the difference.
- `frag_cmpi_beq_rts_move_bra`: Short code fragment that compares a fixed memory address with 76, then branches if the last result was zero, then compares a fixed memory address with 77, then branches if the last result was zero, then returns, then copies 0 to a fixed memory address, then jumps to another point in the code, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `process_joystick_input`: Checks a global flag and reads joystick data, then uses the result to index into two tables to update a global word and a global longword.
- `decrement_and_update_bcd_values`: Decrements a 16-bit value in a global variable and masks it with 3, then if the result is 0, calls another routine, performs BCD subtractions on bytes at offsets 6, 7, 5, 4, and 3 of a structure, and calls two other routines.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to d0, then calls another routine, then copies a fixed memory address to d0, then calls another routine, then copies a fixed memory address to d0, then calls another routine, then returns.
- `mask_structure_bytes`: Calls another routine twice with a byte from memory and a pointer, then performs bitwise AND operations on four specific offsets within a structure pointed to by a register.
- `copy_inverted_bytes`: Performs two calls to another routine, passing modified versions of a byte in d0 and an incremented pointer in a1.
- `frag_moveq_move_bmi_bsr_lea_bra_rts`: Short code fragment that loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code, then returns.
- `frag_moveq_move_cmp_beq_subi_bsr_lea_br`: Short code fragment that loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was zero, then subtracts 100 from d0, then calls another routine, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code, then returns.
- `frag_move_lea_bsr_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 30 to a fixed memory address, then copies 9 to a fixed memory address, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then calls another routine, then returns.
- `copy_data_block`: Copies eight bytes from a table at offset 1f000 plus d0 to a destination pointed to by a1 at specific offsets.
- `frag_moveq_move_bmi_bsr_lea_bra_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was negative, then calls another routine, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code, then returns.
- `copy_inverted_data_block`: Copies eight bytes from a table at offset 1f000 plus d0 to a destination pointed to by a1, inverting each byte with an exclusive OR and 255.
- `initialize_structure_list`: Fills a structure at a5 with several 16-bit values and then enters a loop that runs four times to store a1 and a2 into a structure at a5 plus increasing offsets.
- `shift_memory_block`: Copies bytes from a source pointer to a destination pointer, where the number of bytes to move and the direction of the shift are determined by a byte read from the source.
- `initialize_display_and_copy_tables`: Calls several setup subroutines, writes 65535 and a fixed address to global words separated by nops for timing, calls a function at an absolute address, then copies data between three fixed memory regions using pointer-based routines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `enable_audio_dma_and_advance_row`: Delays, enables accumulated audio DMA, writes four channel sample pointers and lengths, advances row and pattern counters, handles delay flags, restores registers, and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_scroll_and_lookup_offset`: ORs constants into a byte at the pointer in a0, subtracts a value from a word at offset 16 of the structure in a6, and wraps it to the value at offset 24 with resetting offset 24 to zero when the result drops below that threshold.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `adjust_scroll_from_low_nibble`: Reads the low byte of the word at offset 3 of the structure in a6, stores it at offset 32, shifts it left by 7 bits, compares against the word at offset 8, and if less subtracts the shifted value from offset 8 then adds twice that value to the longword at offset 4.
- `frag_move_rts_4`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `add_high_nibble_to_byte`: Reads the byte at offset 3 of the structure in a6, extracts its high nibble by shifting right 4 bits, adds that nibble to the byte at offset 19, clamps the result to 64 if it exceeds that value, then stores the byte from offset 19 into the word at offset 8 of the structure in a5.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `clamp_and_store_byte`: Reads a byte from offset 3 of a structure in a6, clamps its value to a maximum of sixty-four, and stores the result in both a byte at offset 19 and a word at offset 8 of a structure in a5.
- `compute_bcd_sum_and_store`: Reads the byte at offset 3 of the structure in a6, multiplies its high nibble by 10, adds the low nibble to form a BCD-like sum, compares against 63, and if not higher stores the result at a fixed global address then sets an adjacent byte to that same value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `frag_andi_move_rts`: Short code fragment that masks d0 with 15, then copies d0 to the memory at an offset from a6, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_move_lsr_rts_2`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `decode_and_copy_title_data`: Reads a nibble from a table entry and, if a global variable and the entry satisfy a modulo condition, copies two 32-bit words and one 16-bit word from the table through a pointer, performs two delay loops, writes a modified value to a global variable, and then copies two more 32-bit words from the table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_5`: Short code fragment that copies 0 to the memory at an offset from a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_addq_move_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `update_counter_and_pointer`: Loads a byte from offset 31 of a structure, shifts it right by 4 bits, and uses the result as an index into a table.
