# Game 213 (TopSecret v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00213). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1943020 top-level bytes in 43 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 17 of 17 units identical (bytes and relocations), 35 raw-word lines |
| Functions named and described | pass, 308 of 308 named (0 author symbols), 308 of 308 described (59 by rule, 111 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3030 of 3030 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7395 of 7395 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 802545 |
| code | 28430 |
| data | 1111971 |
| padding | 74 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 259 | 25 |
| Intro | 3 | 230 | 7 |
| TopSecret | 1 | 3105 | 112 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 76 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 64 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2903 | 76 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 277 | 16 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 66 | 36 |
| Intro#unpacked | 1 | 274 | 16 |

## Cases handled

- TopSecret_v1.0/TopSecret_v1.0.hdf: hard-disk image (AmigaDOS OFS, 2112 blocks): its filesystem parses and all 27 files in it are byte-identical to the extracted tree TopSecret_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- 4 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address (play-ln-lvmax-0): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-lvmax-0): 64 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-lvmax-0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-lvmax-0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-lvmax-0): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 18 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-ln-lvmax-0): 2367 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 277 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- TopSecret_v1.0/TopSecret_v1.0_hdf/TopSecret/data/Intro: crunched executable decrunched by XFDMaster (TNM Cruncher 1.1 (xfd), 22800 -> 97444 bytes), 20 of 21 windows confirmed in reference RAM: recovered as a hunk executable
- self-modifying code at an address (44 bytes change between runtime segment an address (play-ln-lvmax-0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-ln-lvmax-0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (15 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address (play-ln-lvmax-0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address (play-ln-lvmax-0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-ln-lvmax-0) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (31 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (62 bytes change between runtime segment an address and runtime segment an address (play-ln-lvmax-0)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 jump target, 1 immediate, 1 address, 1 immediate+displacement

## Cracktros (kept, not protection)

- Intro
- Intro#unpacked

## Copy protection found

- none found

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `clear_palette_and_start_sequence`: Clears all thirty-two colour registers, calls a handler from its input table, then checks a stored value against a fixed code and calls a second handler; the referenced texts Intro and TopSecret appear in the body.
- `set_global_and_zero_offset`: Sets a word-sized offset in a structure to zero and assigns a constant value to a global variable.
- `conditionally_set_global`: If a global variable is non-zero, it sets a word-sized offset in a structure to one and assigns a constant to another global variable.
- `toggle_and_set_global`: Toggles the lowest bit of a global variable and then sets that variable to a constant value.
- `call_routine_if_flag_set`: Checks if a global variable is non-zero and, if so, calls another routine.
- `halt_in_infinite_loop`: Enters an infinite loop that performs no operations.
- `test_bit_in_table`: Checks if a specific bit is set in a word located at an offset from a pointer.
- `write_copper_list_constants`: Writes four fixed words into the copper location area, including a pair of copper list values, and returns.
- `read_fire_buttons_state`: Tests the two fire-button bits in the input port state, returning zero when both bits are high and a full-byte value otherwise, after calling an unnamed routine.
- `call_table_entry_return_pair`: Calls the handler at a fixed offset of a base table and returns the data register pair unchanged.
- `write_and_wait_low`: Writes a value to a memory offset and waits in a loop until a specific bit in a global variable is cleared.
- `write_and_wait_high`: Writes a different value to a memory offset and waits in a loop until a specific bit in a global variable is cleared.
- `write_hardware_value`: Writes a 16-bit value to a memory location and waits for a specific bit in a global variable to be cleared.
- `write_hardware_value_2`: Writes a different 16-bit value to a memory location and waits for a specific bit in a global variable to be cleared.
- `write_hardware_and_wait`: Writes a value to a memory location and waits in a loop until a specific bit in a global variable is cleared.
- `clear_memory_block`: Increments a global pointer and clears a block of memory using a loop.
- `check_global_flag`: Compares a global variable against another value and returns if they are not equal.
- `execute_callback_with_scramble`: Decrements a counter and, if a global variable is zero, executes a routine through a pointer while sandwiching it between two scrambling operations.
- `check_highscore_table`: Loads a table pointer and a global variable, calls a routine through a pointer, and if the return value is non-zero, calls another routine through a pointer using the global variable.
- `call_slot_when_flag_clear`: When a flag byte is zero, calls an unnamed routine, then a table entry with the A1 value, then another unnamed routine; the text reference TopSecret.highs appears in the body.
- `xor_scramble_byte_block`: XORs each byte of a block of about 242 bytes with a counter that counts down, scrambling the block in place.
- `configure_cia_interrupt_control`: Writes a sequence of values to the CIA control and interrupt registers, clearing one bit and writing an interrupt enable mask so the interrupt sources are set up.
- `process_interrupt_logic`: Manipulates a global variable and performs bitwise operations on a byte retrieved from memory.
- `acknowledge_interrupt_request`: Reads and writes the same interrupt request cell, leaving it unchanged in the recovered code; the write behaves like an interrupt acknowledge step.

### Intro

- `program_entry_setup_hardware`: Program entry point: records the system base and a custom register value, writes interrupt and DMA disable masks to the hardware, then makes a long sequence of unnamed setup calls.
- `allocate_copy_hunk_sections`: Loads executable sections: walks a table of section entries, allocates memory for each through the system allocator, copies the section data in, and frees temporary blocks.
- `stub_return_immediately`: Contains only a return and does no work; it is one of several empty callback slots.
- `unpack_stream_with_bit_reader`: Unpacks a compressed stream with a bit reader that refills from previous longwords, writing output bytes at the destination with offsets taken from the source header.
- `unpack_stream_with_pointer_shift`: Decompresses a packed stream like its neighbour, reading bits through a shift routine that takes a 32-bit value from the four bytes before the source pointer, shifts it right and sets its top bit.
- `shift_pointer_value`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_bit_buffer_refill`: Shifts a 32-bit bit buffer right by a count taken from the second data register, reloading it from the previous longword when it empties and setting the top bit on each refill.

### TopSecret

- `open_libraries_and_init_hardware`: Opens the DOS and graphics libraries, allocates memory blocks, and configures interrupt, DMA and copper registers while calling eleven unnamed routines.
- `reset_form_chunk_state`: Makes ten unnamed calls and clears two state fields, with the text FORM referenced; it resets the state used when reading a FORM block.
- `set_form_chunk_flag`: Makes five unnamed calls, sets one state field to one, makes a final call, and references the text FORM in its body.
- `init_form_state_fields`: Makes an unnamed call, clears six state fields, sets one field to fifty, then makes another call.
- `wait_for_raster_line`: Busy-waits until a masked video beam position register reaches a fixed line value, then returns.
- `load_music_module_file`: Opens, reads and closes a DOS file named TopSecret mod dot music, storing the read result in a state field.
- `load_map_data_file`: Opens, reads and closes the DOS file TopSecret Map.Dat through the DOS library, storing the read result in a state field.
- `load_win_lose_data_file`: Opens, reads and closes one of the DOS files TopSecret LoseTro.crk or TopSecret WinTro.crk, then makes one unnamed call.
- `load_graphics_files_pair`: Loads two graphics files through DOS open, read and close sequences, with an unnamed call between them, using the file name TopSecret GrubNuts gfx.
- `load_grubnuts_graphics`: Repeats the open, read and close sequence for the graphics file TopSecret GrubNuts gfx twice in order, with an unnamed call between, in the same pattern as its neighbour.
- `parse_body_chunk_records`: Scans a data block for the four-letter tag BODY, then reads fixed-width entries that follow it into a table, counting each entry as it goes.
- `expand_bit_rows_into_bytes`: Reads a header-sized block of bit data and expands each source byte into output bytes by testing each bit position, writing one fill value for clear bits and another for set bits.
- `fill_row_offset_table`: Writes five pairs of row address words into a table, each row address advanced by a fixed row stride from the previous one.
- `parse_colour_map_chunk`: Scans a data block for the four-letter tag CMAP, then reads colour entries after it, converting each into a palette word and storing it for the colour registers.
- `copy_palette_words_to_buffer`: Copies thirty-two words from the source pointer into a fixed buffer two words apart, staging a full colour palette.
- `copy_indexed_table_words`: Copies twelve words from a table entry chosen by a state index into a fixed buffer, two words apart.
- `copy_indexed_table_quad`: Copies four words from a table entry selected by a second state index into a fixed buffer, two words apart.
- `run_text_screen_loop`: Runs a screen loop that clears state, makes many unnamed calls, and polls the fire button; the referenced text includes WELL DONE, HI SCORE TABLE and WILL.
- `set_flag_and_call`: Sets a state field to one and then calls an unnamed routine.
- `call_once_and_return`: Calls one unnamed routine and returns, with no further work.
- `initialize_score_table`: Executes a routine that resets a score table to its default initial values.
- `reset_score_table_values`: Performs the setup of default values or constants within a score table.
- `apply_score_table_defaults`: Initializes a score table with a specific set of predefined constants.
- `init_score_table_defaults`: Sets initial values for a score table: two words to all-ones, two words to twenty, a fixed limit word, then loops over five entries copying data pointers into the table.
- `wait_for_fire_or_timeout`: Polls the fire-button state in nested counted loops and returns as soon as the button bit reads low, calling an unnamed routine between passes if the count runs out.
- `print_name_field`: Walks a twenty-character field and calls an unnamed routine for each character that is not a space, leaving spaces alone.
- `wait_for_button_with_delay`: Repeats an unnamed call and polls an input bit in nested counted loops, calling a routine between passes and using longer counted delays when the bit state changes.
- `cycle_four_frames_polling_input`: Advances a four-step counter that wraps back to zero, calls two unnamed routines per step, then polls an input bit in nested counted loops before continuing.
- `format_score_digits_and_name`: Converts a 16-bit score into six decimal digits by repeated division by ten, writes the digits into a text buffer, and references the name WILL.
- `run_name_entry_screen`: Clears a twenty-character name buffer to spaces, then runs a loop of unnamed calls and input polling; the referenced texts include YOUR NAME and MOOG.
- `fill_record_arguments`: Writes a 32-bit argument, resets control words, and populates five records with a marker word.
- `draw_score_table_rows`: Makes seventeen unnamed calls to lay out the score table; the referenced text includes HI SCORE TABLE and a list of player names.
- `shift_table_entries_down`: Shifts a table of words down by one position, moving each entry into the slot before it, to advance a rolling table.
- `handle_level_interrupt_request`: Interrupt handler: when a request bit is set it clears the bit and calls unnamed routines, then saves a custom register snapshot, writes interrupt and DMA disable masks, and calls two routines.
- `scan_envelope_level_table`: Scans a table of about 127 levels and selects the first entry above the current level, then applies the result to the envelope state and the audio volume registers.
- `clear_audio_dma`: The routine writes to the four audio volume registers and to the DMA control register, setting the audio channels off and clearing DMA enables.
- `advance_channel_step_counter`: Advances a per-channel counter and, when it reaches the stored limit, resets it and clears a state word, makes four unnamed calls, then waits a fixed count before continuing.
- `start_audio_channel_pointers`: Makes four unnamed calls, then while a channel flag is set clears it, advances a sample index with a seven-bit mask, and writes the channel pointer registers.
- `select_envelope_value_by_index`: Chooses one of three values according to a counter taken modulo three, using a word or a nibble of a source byte, then scans a table of about thirty-six entries for the first one at or below it.
- `lookup_nearest_table_entry`: Scans a table of about thirty-six words for the first entry not greater than a stored value, then writes the entry selected by a nibble of the source byte into a channel field.
- `copy_channel_word_field`: Copies a word from the input record into a channel field.
- `lookup_table_entry_by_index`: Scans a table of about thirty-six words for the first entry not greater than a stored value, then stores the entry selected by the index in the data register into a channel field.
- `store_channel_word_value`: Stores the data register word into a channel field.
- `start_audio_dma_channels`: Clears a channel field, makes four unnamed calls, waits through two fixed delay loops, sets the DMA enable bits, and writes the audio location registers from stored pointers.
- `decode_packed_note_record`: Decodes a packed note record: combines a nibble from two bytes into an index, looks up a sample pointer and a period for that index in tables, and writes them into the channel fields.
- `apply_note_effect_fields`: Stores the sample offset and volume in the channel record, then either calls an unnamed routine when the effect command equals a specific value or copies the period and effect fields into the channel.
- `copy_note_fields_to_channel`: Copies a note's period, sample and effect fields into the channel record, masks the period to its low twelve bits, and writes the DMA control word for the channel.
- `restart_audio_dma_channels`: Copies stored pointers and lengths for the four audio channels into the custom chip registers, pausing briefly between steps and setting the DMA enable bit.
- `compare_masked_value_against_target`: Masks a 16-bit field down to its low 12 bits and copies the result to a second field.
- `clear_structure_word_field`: Sets one 16-bit field of a structure to zero and returns.
- `step_value_toward_target`: Moves a 16-bit position toward a stored target by a step size held in a byte field, adding or subtracting according to a direction flag.
- `subtract_step_from_position`: Subtracts a step value passed in a data register from a 16-bit position.
- `advance_table_driven_offset`: Looks up a scale value in a global table using bits of a phase byte, multiplies it by the low nibble of a rate byte, and adds the signed result to a position.
- `subtract_and_advance_phase`: Subtracts one input value from another and stores the difference in a global variable.
- `copy_position_to_output`: Copies a 16-bit position field from the object into a field of the output structure.
- `dispatch_effect_command_nibble`: Decodes the low nibble of a command word and applies the matching effect: a table search and lookup, a fixed-step adjustment, a clamped increment or decrement, a step toward a target, or a table-scaled offset.
- `adjust_level_counter_clamped`: Adds the high nibble or subtracts the low nibble of a parameter byte from a counter field, clamping the counter between zero and 64.
- `decrement_counter_clamped_zero`: Subtracts the low nibble of a parameter byte from a 16-bit counter, clamps the counter at zero, and copies it to an output field.
- `decrement_position_clamp_minimum`: Subtracts a byte parameter from a 16-bit position.
- `increment_position_clamp_maximum`: Adds a byte parameter to a 16-bit position.
- `apply_control_nibble_command`: Reads the low nibble of a command word and performs one of a few actions: it returns for one value, toggles a flag byte for another, loads a counter from the parameter, clamps a level to 64 and copies it out, or resets a sub-counter.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `toggle_flag_byte`: Inverts every bit of one flag byte in the structure.
- `load_counter_and_toggle_flag`: Stores the parameter byte minus one into a counter byte and inverts a flag byte in the same structure.
- `clamp_parameter_to_maximum`: Clamps a parameter byte to a maximum of 64 and copies the result to an output field.
- `load_counter_from_parameter_bits`: Takes the low five bits of a parameter byte and, when they are nonzero, resets one counter byte to zero and stores those bits in a second counter byte.
- `toggle_indexed_word_periodically`: Counts ticks while an enable word is nonzero and, on every fifth tick, flips one of several fixed 16-bit words between two constant values.
- `toggle_fixed_word_value`: Flips one fixed 16-bit memory word between two constant values.
- `toggle_global_word_value`: Checks if a global word equals a specific constant and, if so, updates it to a different constant, otherwise reverts it to the original constant.
- `toggle_global_word_2`: Writes one of two constant values to a global variable depending on its current state.
- `toggle_global_word`: Checks a global variable and toggles its value between two specific constants.
- `write_fixed_word_through_pointer`: Writes one fixed 16-bit constant through the pointer held in an address register.
- `write_fixed_word_through_pointer_2`: Writes a different fixed 16-bit constant through the pointer held in an address register.
- `xor_adjacent_field_bits`: Returns the exclusive-or of bit eight and bit nine of a 16-bit field from a structure, placed at bit nine of the result.
- `apply_directional_movement_step`: Moves an object by adding or subtracting a fixed 32-bit step to several position fields, choosing the direction from input values and state flags.
- `update_grid_cell_state`: Clears two counters and reads one 16-bit cell from a global grid at the object's position.
- `consume_marker_cell_accumulate`: Checks a grid cell at a fixed offset from the object for one special value.
- `set_flag_if_marker_cell`: Clears a flag, then sets it when the grid cell at a fixed offset from the object holds one of two marker values.
- `check_cell_and_entry_hits`: Checks the grid cell under the object's position for one marker value and, if found, clears it or decrements a counter, sets state flags and adds 100 to a 32-bit accumulator.
- `resolve_entry_overlap_events`: Tests five active entries for overlap with the object's position.
- `dispatch_event_code_actions`: When an enabled flag and an input word are both set, dispatches on an event code to one of several actions.
- `nudge_position_on_flag_clear`: Shifts the object's position fields by a fixed step when a trigger flag has just been cleared or two flags are both zero.
- `start_timer_on_button_press`: When no other motion is pending, reads the fire-button bit of the joystick port status and, if it is pressed and a delay counter is clear, starts a 25-step timer and records a mode value.
- `move_position_along_timer_path`: While a timer is running, moves the object's position fields by a step chosen from a table and a direction flag.
- `advance_entry_phase_table`: Advances five active entries through a short cycle, writing each one's value from a table plus an object offset.
- `move_entries_along_grid_path`: Updates active entries that move through the level grid, using a table-driven speed for each.
- `move_entries_from_pointer_list`: Moves entries in a counted list addressed through a pointer register, applying the same grid-path rules as the update routine.
- `advance_alternating_phase_indices`: Alternates between two countdown phases.
- `process_active_entries_in_turn`: For each of five active entries, copies its two position words and a 32-bit value into a scratch record and then calls the next routine to process that record.
- `initialise_five_record_block`: Sets a group of control words in an output structure to constant values, with some derived from the scratch position.
- `fill_animated_grid_records`: Resets several control words, advances a counter that wraps at 50 and another that wraps at four, then walks a 12-by-20 block of level grid cells.
- `fill_grid_block_records`: Resets the same control words as the animated grid filler, then writes five 32-bit records for each cell of a 12-by-20 block without reading the grid values.
- `fill_grid_cell_records`: Resets the same control words as the other grid fillers, then walks a 12-by-20 block of level grid cells and writes five 32-bit records for each cell, using the cell value to offset the record address.
- `fill_scrolling_block_records`: Resets control words, writes two groups of four 32-bit records from a block chosen by a counter, and advances that counter, which wraps at seven.
- `update_animation_frame_records`: Counts down a delay and steps a frame index that wraps at four, copying frame data into pointer records for two groups of entries.
- `toggle_value_fill_five_records`: Toggles between two stored 32-bit values and writes five records from the newly selected value at a fixed stride.
- `initialise_object_state`: Clears most fields of an object structure and sets a group of counters and limits to constant values.
- `reset_object_starting_state`: Resets a subset of the same object fields to their starting constants, covering flags, counters and four 32-bit starting positions.
- `load_entry_records_from_table`: Copies four entry records from a table selected by an index into the entry block.
- `reinitialise_entry_when_timer_expires`: Decrements a countdown and, when it reaches zero, copies a fixed set of table words into a secondary entry record and clears its counters.
- `load_five_entries_and_reset`: Copies five entry records from a table selected by an index and zeroes their counters.
- `call_then_set_control_value`: Calls a routine and then writes the constant 256 into one control field of the object.
- `call_then_set_flagged_control`: Calls a routine and then writes a different constant, with its high bit set, into the same control field.
- `reset_positions_and_call_next`: Writes the same four 32-bit starting positions used by the object reset, then calls the routine that follows it.
- `decode_keyboard_key_code`: Reads the keyboard serial register, converts the byte to a key code and looks up the matching character in a key table.
- `handle_keypress_actions`: Reacts to the decoded key value: the letter p toggles a stored word once per press, the escape key clears one counter, and one other special key code clears a second counter.
- `call_routine_seven_times`: Calls the routine that follows it seven times in a row.
- `divide_value_ten_seven_times`: Copies a 32-bit value into a scratch word, then seven times divides the scratch word by ten and calls the following routine after each division.
- `call_next_routine_once`: Calls the routine that follows it once and returns, with no other work.
- `divide_counter_ten_twice`: Copies a 16-bit counter into a scratch word, then divides it by ten twice, calling the following routine after each division.
- `divide_incremented_counter_twice`: Adds one to a 16-bit field, copies the result into a scratch word and divides it by ten twice, calling the following routine after each division.
- `fill_five_records_from_args`: Stores a 32-bit argument, resets a group of control words to constants, and writes five 32-bit records with a fixed marker word.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decompress_bitstream_to_vposr_buffer`: Reads a bitstream from a source buffer, decoding variable-length codes that select between copying a run of bytes backwards from an already-decompressed region (with offset and length derived from the bitstream) or assembling eight-bit values one bit at a time into a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `free_memory_block`: Frees a memory allocation by calling the exec library's FreeMem function on a pointer held in a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_ciaa_joystick_port`: Reads the CIAA Peripheral Data Register to obtain joystick and fire button states, then writes to the Interrupt Control Register to clear or acknowledge pending interrupts.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unpack_stream_with_pointer_shift_2`: Decompresses a packed stream by reading bits through a shift routine that takes a 32-bit value from the four bytes before the source pointer, shifts it right and sets its top bit, and writes the resulting bytes to a destination buffer.
- `shift_pointer_value_2`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `xor_and_decrement_pointer`: Xors a global variable with a value and decrements the byte pointed to by a register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move_rts`: Short code fragment that calls another routine (5 times in a row), then copies 0 to the memory at an offset from a4, then calls another routine (2 times in a row), then copies 0 to the memory at an offset from a4, then returns.
- `frag_bsr`: Short code fragment that calls another routine (3 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_bsr_move_bra`: Short code fragment that loads 8 into d1, then calls copy_memory_block_3, then copies d2 to d3, then copies 8 to d1, then jumps to another point in the code.
- `copy_memory_block_3`: Copies a block of memory from one location to another using a loop and a decrementing pointer.
- `shift_and_set_bit_2`: Returns a value derived by shifting a word from a pointer right by one and setting the highest bit.
- `search_and_reset_fields`: Iterates through a memory block searching for a zero value via bit shifting, then clears two specific offsets in a structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bsr_rts`: Short code fragment that copies 0 to the memory at an offset from a4, then calls another routine (2 times in a row), then copies 0 to the memory at an offset from a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_addq_move_bsr_subq_dbra_cmpa_b`: Short code fragment that adds d2 to d1, then adds 2 to d2, then copies d2 to d3, then calls another routine, then subtracts 1 from a2, then copies an indexed entry from a2 to the memory at a2, then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then returns.
- `shift_pointer_value_3`: The routine reads a 32-bit value from four bytes before the address in A0, shifts it right by one bit and sets the most significant bit, then returns the result.
- `shift_bit_buffer_refill_2`: Shifts a 32-bit bit buffer right by a count taken from the second data register, reloading it from the previous longword when it empties and setting the top bit on each refill.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies 0 to the memory at an offset from a4, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_from_subroutine`: This routine is empty and performs no operations before returning to its caller.
- `shift_and_set_bit`: Returns a 32-bit value by shifting a word from a pointer offset by negative four and setting the highest bit.
- `loop_and_shift_data`: Iterates a specified number of times, shifting a value and reloading it from a pointer if it reaches zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies 1 to the memory at an offset from a4, then calls another routine, then returns.
- `reset_state_and_clear_buffer`: Calls another routine, then stores zero at offset 142 and the value 50 at offset 140 of the game state structure in a4.
- `frag_move_andi_cmp_bne_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with an address, then compares d0 with 76800, then branches if the last result was not zero, then returns.
- `frag_move_bra_movea_jmp`: Short code fragment that copies an address to d1, then jumps to another point in the code, then copies the memory at an offset from a4 to d2, then copies 77136 to d3, then copies a fixed memory address to a6, then jumps to another point in the code.
- `frag_move_bra_movea_jmp_2`: Short code fragment that copies an address to d1, then jumps to another point in the code, then copies 90668 to d2, then copies 24000 to d3, then copies a fixed memory address to a6, then jumps to another point in the code.
- `display_message_or_unpack_bitmap`: Tests the word at offset 154 of the game state in a4 to choose between two message addresses loaded into d1.
- `draw_text_strings_from_table`: Uses the word at offset 106 of the game state in a4 as an index multiplied by 4 into two separate text-pointer tables, loading each address into d1 and calling a graphics library function via a jump table.
- `decode_body_run_length_data`: After drawing text strings via the graphics library using an index from offset 106 of the game state, it checks for the four-byte marker 'BODY' in the data stream.
- `unpack_bitmapped_byte_rows`: Reads a row count from offset 12 of the structure in a0 and iterates that many times over a bitmask table at offset 16, expanding each byte's set bits into bytes from a second source buffer while clearing unset bits to a fill value from offset 8.
- `distribute_pointer_across_entries`: Reads a long pointer from offset 8 of the structure in a4 and stores it as two 16-bit halves (low then high) into five consecutive 8-byte slots starting at a fixed global address, advancing the source pointer by 10240 bytes between each slot.
- `parse_cmpa_tag_values`: Scans through the buffer in a0 looking for the four-character sequence 'CMAP', then reads three packed bytes per entry from after the tag, combines them into a 16-bit value using nibble shifts and addition, and stores ten such values with stride 4 into a global table starting at offset 2 of the address at 1c44c.
- `frag_lea_addq_move_subq_bne_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds 2 to a1, then copies 32 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to a1, then subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `copy_word_entries_to_table`: Computes an offset from a 16-bit field at offset 108 of the structure in a4 multiplied by 24, adds it to a global base address at 15e4c, then copies twelve consecutive words from that computed source into a global destination table starting at offset 2 of the address at 1c44c with stride 4.
- `copy_word_entries_to_table_2`: Computes an offset from the 16-bit field at offset 108 of the structure in a4 multiplied by 8, adds it to a global base address at a fixed address, then copies five consecutive 16-bit words from that computed source into a destination table starting at global address a fixed address.
- `frag_move_bsr_rts_2`: Short code fragment that copies 1 to the memory at an offset from a4, then calls another routine, then returns.
- `frag_movea_bsr_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then calls another routine, then returns.
- `frag_movea_adda_bsr_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then adds 20 to a0, then calls another routine, then returns.
- `frag_movea_adda_bsr_rts_2`: Short code fragment that copies the memory at an offset from a4 to a0, then adds 5120 to a0, then calls another routine, then returns.
- `frag_movea_adda_bsr_rts_3`: Short code fragment that copies the memory at an offset from a4 to a0, then adds 5140 to a0, then calls another routine, then returns.
- `initialize_audio_voice_parameters`: Sets several 16-bit fields in the structure pointed to by a5 (offsets 64 through 102) to fixed constants, then loops five times storing source and destination pointers into offsets 80 and 84 of that structure and calling a routine at an absolute address, advancing the source pointer by 10240 and the destination pointer by 7680 each iteration.
- `poll_fire_button_with_timeout`: Sets d6 to 500 and d5 to 1000, then enters a nested loop that calls a library function up to 1000 times per outer iteration.
- `parse_sprite_row_from_characters`: Loops 20 times reading bytes from the buffer in a1: if a byte is not a space character it subtracts 65 to get an index, multiplies by 192, adds that to the sprite data table pointer at offset 36 of the structure in a4, and calls a subroutine passing the source row pointer (computed from offset 4 times 40 plus loop counter) and the computed sprite address.
- `wait_for_fire_button_toggle`: Calls another routine, then polls bit 7 of CIAA_PRA in a loop of up to 10000 iterations waiting for it to become zero.
- `wait_for_fire_with_frame_counter`: Calls two routines in sequence, increments a word counter at offset 80 of the game state in a4, and resets it to zero when it reaches 4.
- `compare_digits_and_shift_rows`: Reads a value from offset 68 of the structure in a4, divides it by 10 repeatedly to extract individual decimal digits, and compares each digit against bytes read sequentially from a table at global address a fixed address.
- `run_joystick_selection_loop`: Clears a twenty-byte buffer at a global address with spaces, initializes a selection index at offset 136 of the a4 structure to zero, calls several setup subroutines, then enters a main loop that polls the CIAA_PRA register for joystick input.
- `frag_movea_adda_move_asl_bsr_rts`: Short code fragment that copies the memory at an offset from a4 to a2, then adds 6912 to a2, then copies the memory at an offset from a4 to a0, then adds 3200 to a0, then copies the memory at an offset from a4 to d0, then shifts d0 left by 1, then adds d0 to a0, then calls another routine, then returns.
- `initialize_level_object_rows`: Repeatedly calls another routine ten times with incrementing decimal values (0, 30, 50, 70, 90, 110, 130, 150, 170, 190) and successive global buffer addresses spaced twenty bytes apart to parse sprite row data.
- `rotate_word_array_upward`: Shifts thirty-two consecutive 16-bit words in a global table starting at 1c53c upward by one position: each word is overwritten by the next, and the saved first word is placed into the last slot at offset 246.
- `run_main_game_frame_loop`: Saves all registers, loads the custom chip base into a5, calls a library routine and branches if it returns zero.
- `find_max_index_and_reset_audio`: Scans 128 bytes starting at offset 952 of the structure in a4 to find the highest byte value, computes an entry address from that value within the same structure, then clears thirty 32-bit entries storing pointers into a global table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels_and_scroll`: Increments a frame counter at offset 172 of the structure in a4, resets it when it reaches the limit at offset 173, then updates four Amiga audio channel high-length registers (AUD0LCH through AUD3LCH) from data tables.
- `process_display_command_entry`: Reads a 32-bit command word from an indexed array, extracts a high-nibble type and low-nibble sub-type, looks up a data table entry to compute a pointer and dimensions into the command structure, then dispatches on the sub-type: type 3 calls another routine, otherwise stores scroll position and DMA control values into hardware registers and a global state word.
- `update_scroll_position_state`: Reads a 16-bit value from offset 0 of the structure in a6, masks it to 12 bits, stores it at offset 24, compares it against the current position at offset 16, and sets a direction flag at offset 22 if the new value is lower.
- `dispatch_scroll_command`: Reads a command type from the low nibble of the word at offset 2 of the structure in a6 and dispatches accordingly: type 0 looks up a scroll position from a table, types 1 through 4 adjust a vertical coordinate at offset 16 with wrapping bounds (minimum 113, maximum 856) or a horizontal value at offset 18 clamped to 64, using the byte at offset 3 as a delta or sub-command.
- `toggle_word_flag_periodically`: Checks a 16-bit field at offset 124 of the structure in a4; if nonzero, increments a counter at offset 126 and when it reaches 5 resets it to zero and toggles a 16-bit value between 3904 and 4095 at a global address selected by the mode field at offset 106.
- `xor_mask_constants`: Loads four constants (256, 1, 2, 512) into d0 through d3, masks each with a 16-bit value read from offset 12 of the structure in a5, shifts d0 and d1 left by one bit, then XORs d1 with d2 and d0 with d3, leaving the two results in d0 and d1.
- `update_scroll_position`: Decrements two delay counters at offsets 114 and 86 of the game state structure, swaps horizontal and vertical scroll direction flags, then adjusts a six-entry coordinate table at offset 174 by fixed pixel amounts (65536, an address, or an address) depending on the current scroll speed byte and special mode flags.
- `check_adjacent_map_values`: Clears two 16-bit flags at offsets 60 and 62 of the structure in a4, then reads a word from a map table at global address 91436 using coordinates decoded from a word at offset 182 of the structure.
- `clear_tile_and_award_points`: Computes a grid cell address in the map table at absolute a fixed address from the cursor coordinates stored at offset 174 of the structure in a4, indexed by the level number at offset 74.
- `check_tile_for_boundary_flag`: Clears the word at offset 64 of the structure in a4 to zero, then computes a grid cell address in the map table at absolute a fixed address using cursor coordinates from offset 174 and the level index at offset 74.
- `process_cursor_interaction_events`: When the active flag at offset 54 is nonzero, decodes cursor coordinates from offset 174 and checks the map tile at absolute a fixed address for value 259 (decimal); if found, it either clears the tile or decrements a counter at offset 66, then sets flags at offsets 122 and 110, clears the active flag, and adds 100 to the score.
- `test_cursor_against_zone_entries`: When both words at offsets 76 and 78 are zero, decodes cursor coordinates from offset 174 and loops over five 32-byte entries in the table at offset 198.
- `dispatch_event_code_effects`: Checks a one-shot latch at offset 142 in the a4 structure and tests bits 13-14 of a word at offset 14 in a5, returning if either condition fails; otherwise sets the latch to one and dispatches on an event code at offset 144 through a jump table.
- `update_sprite_offsets_and_call_handler`: Clears a 16-bit flag at offset 58 of the structure in a4, then checks whether the value at offset 98 equals 252 or exceeds 254 and whether two flags at offsets 60 and 62 are both zero; if so, it adds an address to six longword entries starting at offset 174 of the structure (with the first two only added when the flag at offset 54 is also zero), then calls another routine.
- `check_fire_button_start_action`: Checks whether the word at offset 54 and the word at offset 122 in the a4 structure are both zero, then decrements a countdown at offset 92 if nonzero.
- `process_scroll_direction_input`: Reads a direction code from a table at address a fixed address indexed by the countdown at offset 54 in the a4 structure, decrements that countdown, then adjusts two 32-bit coordinate pairs at offsets 174 and 178 based on the direction flags at offsets 56 and 90.
- `update_animation_frame_pointers`: Loops five times over 32-byte entries starting at offset 198 in the a4 structure, selecting an animation table from one of three base addresses (a fixed address, a fixed address, or a fixed address) based on a state field at offset 30 of each entry.
- `update_entity_movement_direction`: Selects an entity record based on a countdown timer at offset 116 of the base structure, then updates its direction state (offset 26) by reading tile-map data from a global map array and comparing the entity's coordinates against boundary thresholds derived from a packed coordinate pair.
- `clamp_entity_speed_to_max`: Compares the 16-bit speed value at offset 2 of each entity record against a global maximum; if it exceeds the maximum, subtracts a per-entity decrement looked up from a table indexed by the entity's type field at offset 24.
- `cycle_display_timer_counters`: Manages two alternating timers in the a4 structure: when the timer at offset 140 is zero it decrements the counter at offset 142, and on expiry resets offset 140 to 50 while incrementing a sub-counter at offset 148 (wrapping at 7) and a main counter at offset 144 (wrapping at 15).
- `copy_active_object_slots`: Loops five times over a table of sixteen-byte entries starting at offset 198 in the structure pointed to by a4.
- `spawn_five_objects_from_source`: Computes a source address from fields at offsets 46 and 44 in the a4 structure, initializes six word fields in the a5 structure (offsets 68, 70, 100, 98, 96, 102) to fixed values, computes two more words at offsets 66 and 64 from offset 44 scaled by 4096, then loops five times storing pointers into the a5 structure at offsets 80, 76, 72, and 84 and calling another routine at a fixed address.
- `spawn_objects_from_type_table`: Initializes six word fields in the a5 structure, increments counters at offsets 100 (wrapping at 50) and 84 (wrapping at 4) in the a4 structure, then reads a table of type codes starting at a fixed address indexed by offset 74.
- `spawn_objects_uniform_grid`: Initializes six word fields in the a5 structure to fixed values, then calls another routine at a fixed address in nested loops of 12 outer iterations and 20 inner iterations, with an innermost loop of 5 calls each.
- `spawn_objects_from_index_table`: Initializes six word fields in the a5 structure to fixed values, then reads a table of indices starting at a fixed address.
- `spawn_objects_dual_pass_scroll`: Initializes eight word fields in the a5 structure to fixed values, then performs two passes of four calls each to another routine at a fixed address.
- `update_fragment_pointer_table`: Decrements a countdown counter at offset 76 of the game state structure, then fills three groups of pointer entries (2, 4, and 2 respectively) in a table starting at absolute address a fixed address with source data addresses or zeros depending on bit 1 of the decremented value and flags at offsets 82 and 142.
- `write_sprite_pointers_to_hardware`: Selects the next pointer from a linked list stored in offsets 4, 8, and 12 of the structure in a4, then loops five times writing that pointer value into consecutive word pairs at offsets 2 and 6 of a global table starting at an absolute address, advancing the source pointer by 7680 each iteration.
- `initialize_game_state_structure`: Clears or sets numerous word fields across the structure in a4 at offsets from 68 to 156, stores the value from offset 8 into offset 4 as a list pointer, and writes an absolute address into offset 36 of that structure.
- `reset_level_state_variables`: Clears word fields at offsets 52 through 66 in the structure in a4, sets offset 96 to 500 and offset 98 to 1, zeroes a word at offset 326 plus 30, then writes six fixed 32-bit constant values into consecutive longword slots starting at offset 174 of the structure.
- `copy_sprite_definitions_from_table`: Reads an index from offset 106 of the structure in a4, multiplies it by 64 to locate an entry in a global definition table, then loops four times copying eight words per entry into consecutive 32-byte slots starting at offset 198, also storing a pointer from offset 24 and zeroing several fields in each slot.
- `decrement_counter_and_load_sprite`: Decrements the word at offset 96 of the structure in a4 by one; if it reaches zero, copies eight words from a global definition table into the slot at offset 326, stores an absolute address at offset 8 of that slot, and sets a field to -1.
- `copy_sprites_and_reset_level_state`: Reads an index from offset 106, multiplies by 64 to select an entry in a global table, then loops five times copying eight words per entry into consecutive 32-byte slots at offset 198 while zeroing certain fields; afterwards it writes six fixed constants at offset 174 and clears word fields at offsets 52 through 64 and 96.
- `frag_bsr_move_rts_4`: Short code fragment that calls another routine, then copies 256 to the memory at an offset from a5, then returns.
- `frag_bsr_move_rts_5`: Short code fragment that calls another routine, then copies 33024 to the memory at an offset from a5, then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then copies an address to the memory at a0, then copies an address to the memory at an offset from a0, then copies an address to the memory at an offset from a0 (2 times in a row), then copies an address to the memory at an offset from a0 (2 times in a row), then calls another routine, then returns.
- `read_keyboard_via_cia_register`: Calls a routine that reads the CIAA serial data register to get a key code, stores it at offset 164; if bit 7 is clear it uses the low byte as an index into a global table at an absolute address, stores the result at offset 162, and compares it with the byte at offset 163, zeroing both if they match.
- `process_keyboard_input_commands`: Checks the byte at offset 162 of the structure in a4; if it equals the character 'p' and a debounce flag at offset 158 is zero, it toggles the word at offset 156 and sets the flag; if the byte equals escape (27) it clears offset 72 and the flag; if it equals 249 it calls another routine and clears the flag.
- `initialize_seven_sprite_slots`: Loops seven times, each iteration computing a source pointer from offset 4 of the structure in a4 plus a1 and advancing it by 2 per iteration, and a destination pointer from offset 36 of the same structure plus 5056 plus a byte read sequentially from the buffer in a3 multiplied by 192.
- `spawn_objects_from_divided_counter`: Copies the long at offset 68 of the a4 structure into offset 128, then loops seven times dividing that value by ten each iteration and using the quotient multiplied by 192 as an offset added to a base address from offset 36 plus 5056.
- `frag_movea_adda_move_mulu_bsr_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then adds 4 to a0, then copies the memory at an offset from a4 to a2, then adds 4992 to a2, then copies the memory at an offset from a4 to d0, then multiplies d0 by 192 (unsigned), then adds d0 to a2, then calls another routine, then returns.
- `spawn_objects_from_word_counter`: Loads the word at offset 76 of the a4 structure into a long at offset 128, then loops two times dividing that value by ten each iteration and using the quotient multiplied by 192 as an offset added to a base address from offset 36 plus 5056.
- `spawn_objects_from_incremented_word`: Loads the word at offset 74 of the a4 structure, adds one, and stores it as a long at offset 128.
- `initialize_sprite_hardware_registers`: Saves a3, then loops five times setting up fields in the structure pointed to by a5 (offsets 64 through 84) with values from a0, a2, and a3 before calling another routine; after each call it advances a0 by 7680 and a2 by 32, then restores a3 and subtracts 38400 from a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_disable_restore_chip_enables`: Saves the current DMA and interrupt enable state, then clears the custom chip enable bits with several register writes and calls a series of setup routines.
- `decode_packed_rle_bitmap`: Searches the input for the tag text BODY, then decodes run-length packed data into rows of 40 bytes.
- `repeat_wait_then_call_forever`: Calls a fixed external routine 1000 times, then calls the following routine and starts the count again, so it never returns.
- `write_five_fixed_pointer_records`: Writes five pointer-pair records into a fixed block, starting from a fixed address and advancing by a fixed stride each time.
- `convert_cmap_to_color_words`: Searches the input for the tag text CMAP, then converts 32 three-byte color entries into 16-bit color words.
- `copy_thirty_two_words_strided`: Copies 32 16-bit words from the input into a table, writing each one with a four-byte stride.
- `rotate_word_ring_by_one`: Rotates a ring of 16-bit words by one position: each word moves into the next slot and the first word is carried around to the last slot.
- `forward_call_and_return`: Calls the routine that follows it and then returns.
- `reset_and_invoke_external`: Resets a set of control words to constant values and then invokes an external routine five times using two provided addresses.
- `reset_and_iterate_external_routine`: Resets a set of control words to fixed constants and then executes a specific external routine five times using two provided addresses.
- `reset_and_invoke_external_2`: Resets a set of control words to constant values and then calls an external routine five times using two provided addresses.
- `call_external_five_times`: Resets a set of control words to constants, then five times calls a fixed external routine with two addresses.
- `reset_and_call_external_five`: Resets a similar set of control words and then makes the same five calls to a different fixed external routine, advancing the returned addresses by 10240 and 7680 each time.
- `write_masked_field_value`: Writes a constant 16-bit value to an offset relative to a pointer in an address register.
- `write_different_masked_field`: Writes a different constant 16-bit value to an offset relative to a pointer in an address register.
- `wait_for_masked_field_value`: Busy-waits until selected bits of a 32-bit word at a fixed offset from the address register equal a set value, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `perform_nothing`: This routine is empty and performs no operations before returning.
- `return_from_subroutine_2`: This routine is empty and performs no operations before returning to the caller.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `perform_no_operation`: The routine is empty and performs no actions.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_placeholder`: This routine is empty and performs no operations.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_immediately`: This routine is empty and returns to its caller immediately without performing any operations.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_immediately_2`: This routine is empty and returns to its caller.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `return_immediately_stub`: The routine consists of two instructions and does nothing but return to its caller, so it has no effect on registers, memory, or hardware.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code.

### Intro#unpacked

- `initialize_and_load_graphics`: Opens the graphics library via exec.OldOpenLibrary, saves and disables DMA and interrupts by writing to DMACON and INTENA, sets the CIAA interrupt control register to 7F, then calls a series of subroutines that decompress run-length encoded data and parse CMAP markers from packed buffers.
- `decompress_body_run_length_data`: Scans the source buffer in a0 for the four-byte marker 'BODY', then decodes run-length encoded byte data into the destination buffer in a1; positive count bytes are followed by literal bytes to copy, negative count bytes are followed by a single fill byte repeated, and each row of 40 bytes advances the destination by 7680 with five rows per block and 192 blocks total.
- `frag_move_andi_beq_subq_bne_bsr_rts`: Short code fragment that copies 500 to d6, then copies 1000 to d5, then masks a fixed memory address with 64, then branches if the last result was zero, then subtracts 1 from d5, then branches if the last result was not zero, then calls another routine, then subtracts 1 from d6, then branches if the last result was not zero, then returns.
- `store_source_pointers_into_table`: Loops 5 times, storing the low and high words of a source pointer from a global base address into consecutive 8-byte entries of a destination table starting at offset 6 in a global structure.
- `parse_cmp_marker_and_decode_values`: Scans through the buffer in a0 looking for the four-byte ASCII sequence 'CMAP', then skips ahead 4 bytes and reads groups of three bytes, combining them into a single 16-bit value where the first byte is shifted left by 4 bits, added to the second byte, plus the upper nibble of the third byte.
- `frag_lea_addq_move_subq_bne_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then adds 2 to a1, then copies 32 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then adds 2 to a1, then subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `rotate_word_array_upward_by_one`: Shifts an array of 32 words in a global structure at offsets 6 through 246 upward by one slot, moving the word at offset 14 into offset 6, offset 22 into offset 14, and so on, then places the saved first word into the last slot at offset 246.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_lea_adda_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds 20 to a0, then calls another routine, then returns.
- `frag_lea_adda_bsr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then adds 5120 to a0, then calls another routine, then returns.
- `frag_lea_adda_bsr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then adds 5140 to a0, then calls another routine, then returns.
- `initialize_structure_with_offset_pointers`: Sets several fields in the structure pointed to by a5: stores -1 at offsets 68 and 70, 20 at offsets 100 and 102, and 2544 at offset 64 with 0 at offset 66.
- `initialize_structure_with_base_pointers`: Sets fields in the structure pointed to by a5: stores -1 at offsets 68 and 70, 0 at offsets 100 and 102, and 2304 at offset 64 with 0 at offset 66.
- `frag_bsr_move_rts_6`: Short code fragment that calls another routine, then copies 256 to the memory at an offset from a5, then returns.
- `frag_bsr_move_rts_7`: Short code fragment that calls another routine, then copies 33024 to the memory at an offset from a5, then returns.
- `frag_move_andi_cmp_bne_rts_2`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with an address, then compares d0 with 76800, then branches if the last result was not zero, then returns.
