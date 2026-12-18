# Game 2182 (megaball (1991)(e. mackey)(sw)[a3]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02182). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903820 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 275 of 275 named (0 author symbols), 275 of 275 described (41 by rule, 61 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2803 of 2803 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6513 of 6513 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 391836 |
| code | 25162 |
| data | 129465 |
| padding | 3565 |
| unused | 353792 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| MegaBall (1991)(E. Mackey)(SW)[a3].adf:iff.library | 3 | 673 | 40 |
| 8 | 1 | 2 | 1 |
| iff.library | 3 | 673 | 49 |
| diskfont.library | 13 | 830 | 53 |
| MegaBall (1991)(E. Mackey)(SW)[a3].adf:MEGABALL | 3 | 3636 | 85 |
| MegaBall (1991)(E. Mackey)(SW)[a3].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 689 | 46 |

## Cases handled

- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- `load_board_or_reset_table` (MEGABALL): Selects a 68-byte entry from a table, clearing every entry when the selector is the reset value. Kind: board file/hardware lookup. Pass path: sub_0_0C42 (off F8C) or sub_0_2B88 (off 2BAE).

## Functions


### MegaBall (1991)(E. Mackey)(SW)[a3].adf:iff.library

- `run_iff_library_entry_check`: Entry point of the iff library file: it opens the DOS library, calls two of its routines, closes it again and returns a fixed error code of five.
- `open_dos_and_init_list`: Library code that stores its argument in a record, opens the DOS library through the exec library and saves the returned base, then sets up an empty list head at a fixed offset in the record.
- `allocate_iff_node_entry`: Part of iff.library: allocates a node through a library call when a flag allows it, stamps it with a value from the system and adds it to a list.
- `free_node_when_countdown_ends`: Calls two routines to tear down a node and decrements a countdown field.
- `finish_iff_node_or_pend`: Part of iff.library: when the countdown is zero, releases the node through library calls and returns a value stored in it.
- `free_iff_node_and_return`: Part of iff.library: calls library routines to close, free and unlink a node, then returns a value stored in it.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `open_iff_form_file`: Part of iff.library: opens a file through the DOS library, reads its header and checks for the FORM tag.
- `create_iff_form`: Library code that attempts to write an IFF FORM header by allocating a record and checking a type tag.
- `write_iff_form_header`: Part of iff.library: writes an IFF FORM header with a size and type tag through library calls, allocating the record first.
- `create_iff_chunk_record`: Part of iff.library: allocates a chunk record of a given size and tag, writes its header through a library call and returns the record.
- `read_iff_chunk_header`: Part of iff.library: reads an IFF chunk header through the DOS library and stores its tag and size in the caller's buffer.
- `close_iff_file_handle`: Part of iff.library: stores a tag and two values in a record and closes the file through the DOS library.
- `call_routine_and_return`: Part of iff.library: calls one routine in the same module and returns, passing no values through.
- `free_block_if_allocated`: Part of iff.library: frees a memory block through exec when its pointer is nonzero, then calls another routine in the same module and returns.
- `find_list_entry_by_key_2`: Walks a list of variable-length entries, each with a length field, and returns the entry whose first longword equals the search key.
- `call_and_offset_result`: Part of iff.library: calls another routine and adds eight to its result when a flag is clear.
- `unpack_triplet_bytes_to_words`: Library code that converts consecutive three-byte groups into 16-bit words, placing the first byte in the high bits and the upper nibble of the third byte in the low bits.
- `decode_ilbm_picture_body`: Part of iff.library: checks an IFF FORM for the ILBM type, copies the BMHD header fields and decodes the picture body row by row through a selected decompression routine.
- `tiny_move`: Small routine of 1 instruction that copies (a0)+ to (a1)+.
- `copy_counted_bytes`: Part of iff.library: copies a block of bytes one at a time from a source to a destination for a counted length.
- `unpack_packbits_run_stream`: Library code that decodes a PackBits-style run-length stream: a negative control byte repeats the next byte, while a non-negative control byte copies that many following bytes literally, until the output count is used up.
- `initialize_iff_header`: Prepares the necessary data structures for an ILBM file by setting up the FORM and BMHD headers.
- `write_iff_picture_file`: Part of iff.library: builds a FORM header with the ILBM type and a BMHD header, packs each 16-bit word into three bytes, and writes the chunks through the DOS library.
- `finish_iff_file_write`: Part of iff.library: checks the written size, seeks back to write the final length, and closes the file through library calls.
- `close_iff_file_if_open`: Part of iff.library: if a flag is set, closes the open file through the DOS library, then calls another routine in the same module and returns.
- `emit_weighted_row_sums`: Library code that computes eight weighted sums from a 16-bit header record and a multiplier, then writes each value with repeated DOS write calls and stops early if a call returns an error.
- `emit_weighted_sums_and_total`: Library code that computes eight weighted sums like its neighbour, but also accumulates a running total from a subroutine call and writes the values through the DOS library, stopping on the first error.
- `pack_bits_encode_stream`: Part of iff.library: compresses a stream in PackBits style, counting runs of identical bytes and writing a repeat or literal header for each, then returns the number of bytes produced.
- `pack_bits_encode_literals`: Part of iff.library: PackBits-style encoder that writes literal runs and repeat headers into the output buffer and returns the total output length.
- `pack_bits_encode_block`: Part of iff.library: packs a block into PackBits-style repeat and literal runs, writing the headers into the output and returning the total output length.
- `count_matching_byte_run`: Counts how many consecutive bytes equal the first byte, stopping at the end of the buffer or at a run length of 128, to decide whether a run should be packed.
- `find_node_for_current_task`: Finds the current exec task and walks a linked list of nodes, returning the node whose stored task field matches it, or null when none matches.
- `clear_field_on_flag`: Part of iff.library: calls another routine in the same module and, when its result is nonzero, zeroes a field in the record.
- `store_value_if_nonzero`: Part of iff.library: calls another routine in the same module, then stores the input value in a record field when that value is nonzero.
- `take_field_value_once`: Part of iff.library: calls another routine and, when it returns nonzero, returns a value stored in the record and clears that field.
- `return_minus_one`: Part of iff.library: returns minus one with no other work.
- `read_record_word_field`: Part of iff.library: calls another routine and returns the word stored at a fixed offset in the record.
- `flag_byte_field_over_five`: Part of iff.library: calls another routine and, when a byte field in the record exceeds five, sets the bit worth 2048 in the returned value.
- `compute_status_bits`: Part of iff.library: builds a status word from two record fields, setting one bit when a value is within a limit and another bit when a second field exceeds its limit.

### 8

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.

### iff.library

- `reject_direct_execution_2`: Part of iff.library: entry point when it is run directly rather than opened as a library.
- `open_dos_and_init_list_2`: Library code that stores its argument in a record, opens the DOS library through the exec library and saves the returned base, then sets up an empty list head at a fixed offset in the record.
- `update_task_status`: Library code that updates a task entry with a value from another routine and increments a counter in a structure.
- `return_first_argument`: Part of iff.library: returns the first value passed on the stack, with no other work.
- `free_node_when_countdown_ends_2`: Calls two routines to tear down a node and decrements a countdown field.
- `release_iff_node`: Library code that checks if a counter is zero to release a node through library calls, or sets a bit if the counter is non-zero.
- `free_node_data`: Library code that performs cleanup by calling two routines and returning a value from a structure.
- `return_from_subroutine`: This routine is an empty function that performs no operations and immediately returns to its caller.
- `write_iff_form_header_2`: Library code that attempts to write an IFF FORM header into a memory buffer.
- `initialize_iff_form_header`: Allocates a memory buffer and writes an IFF FORM header containing a size and type tag.
- `create_iff_chunk`: Library code that writes a chunk record by checking a type tag and populating a record with provided parameters.
- `allocate_iff_record`: Library code that allocates memory and populates a record with two parameters and a size value.
- `populate_iff_record`: Library code that populates a record with two parameters and a size value after a failed DOS read operation.
- `store_record_parameters`: Library code that stores two parameters into a record and calls another routine.
- `call_conditional_field_clear`: Calls another routine and, if the return value is non-zero, zeroes a field within a record via a pointer.
- `free_iff_memory`: Library code that calls a memory free routine if a pointer is non-zero.
- `find_list_entry_by_key_3`: Walks a list of variable-length entries, each with a length field, and returns the entry whose first longword equals the search key.
- `adjust_chunk_offset`: Library code that calls another routine and returns an offset based on a boolean result.
- `unpack_triplet_bytes_to_words_2`: Library code that converts consecutive three-byte groups into 16-bit words, placing the first byte in the high bits and the upper nibble of the third byte in the low bits.
- `decode_ilbm_data`: Library code that selects and executes a decompression routine to process ILBM image data.
- `decode_ilbm_row_loop`: Part of iff.library: a row decode loop of the ILBM body reader that picks between two decompression routines by a stored compression flag.
- `decode_ilbm_data_2`: Library code that checks a byte value against a threshold and then performs conditional unpacking of data into a buffer.
- `process_iff_chunk`: Library code that locates an IFF chunk by its tag and then proceeds to unpack its contents if a specific flag is set.
- `unpack_iff_data`: Library code that conditionally unpacks a compressed data stream into a destination buffer using a loop.
- `conditionally_unpack_data`: Library code that checks a flag before proceeding to unpack a data stream.
- `unpack_packbits_stream_3`: Library code that unpacks a PackBits-style compressed data stream into a destination buffer.
- `branch_to_subroutine`: Performs a subroutine call to another routine within the library.
- `copy_memory_block`: Library code that copies a specified number of bytes from one memory location to another.
- `copy_byte_stream`: Library code that copies bytes from a source pointer to a destination pointer.
- `unpack_packbits_stream_2`: Library code that decodes a PackBits compressed stream by either repeating bytes or copying literal runs into a destination.
- `unpack_packbits_stream`: Part of iff.library: unpacks a PackBits-style stream in which each control byte selects a repeat or a literal copy, writing into the destination until the input length is used up.
- `prepare_iff_header_data`: Initializes data structures required for an ILBM file by setting up the FORM and BMHD headers.
- `write_iff_header`: Library code that constructs an IFF FORM header and converts bitplane data into a packed byte format for file output.
- `close_iff_file`: Library code that handles closing a file and performing cleanup based on specific status flags.
- `clear_field_on_flag_2`: Library code that calls another routine and zeroes a specific field if the result is nonzero.
- `emit_weighted_row_sums_2`: Library code that computes eight weighted sums from a 16-bit header record and a multiplier, then writes each value with repeated DOS write calls and stops early if a call returns an error.
- `emit_weighted_sums_and_total_2`: Library code that computes eight weighted sums like its neighbour, but also accumulates a running total from a subroutine call and writes the values through the DOS library, stopping on the first error.
- `pack_bits_encode_literals_2`: Library code that encodes a sequence of non-repeating bytes into a PackBits literal run.
- `pack_bits_encode_block_2`: Library code that processes a block of data to produce a PackBits encoded stream containing both literal and repeat runs.
- `encode_packbits_stream_2`: Library code that implements PackBits compression by identifying runs of identical bytes and encoding them as either repeat or literal sequences.
- `count_matching_byte_run_2`: Counts how many consecutive bytes equal the first byte, stopping at the end of the buffer or at a run length of 128, to decide whether a run should be packed.
- `find_node_for_current_task_2`: Finds the current exec task and walks a linked list of nodes, returning the node whose stored task field matches it, or null when none matches.
- `clear_task_field`: Library code that finds the current task and sets a value at a specific offset within that task's data to zero.
- `set_task_field`: Library code that finds the current task and stores a provided integer value into a field at a specific offset.
- `get_and_clear_task_field`: Library code that finds the current task, retrieves a value from a specific offset, clears that field, and returns the value or minus one if the task is not found.
- `return_constant_error`: Library code that simply returns a constant value of negative one.
- `evaluate_chunk_field`: Library code that retrieves a value from a chunk and sets a specific bit if a byte at a certain offset exceeds five.
- `check_field_threshold`: Library code that calls another routine and sets a bit in the result if a byte at a specific offset is greater than five.
- `calculate_status_flags`: Library code that checks two different fields in a structure to return a bitmask representing specific threshold conditions.

### diskfont.library

- `store_font_entry_argument`: Part of diskfont.library: calls a library routine that returns a font entry.
- `check_and_set_font_handle`: This library code calls a routine via a table entry using the library base.
- `create_font_library_state`: Part of diskfont.library: allocates a state record through exec, then allocates a second block, and sets up an empty list head inside the record.
- `unload_unused_font_entries`: Part of diskfont.library: walks a list of font entries, unlinks each entry whose count is not positive, and unloads its code segment through the DOS library.
- `release_font_entry_or_mark`: Part of diskfont.library: when the entry's usage count is zero and its count is not positive, closes libraries, frees and unlinks the entry and returns a value stored in it.
- `mark_font_entry_pending`: Part of diskfont.library: sets the pending bit on a font entry and returns zero.
- `return_immediately`: This library routine is empty.
- `clear_pending_increment_count`: Part of diskfont.library: clears the top bit of a byte flag in the entry and increments a 16-bit counter stored beside it.
- `decrement_count_and_dispatch`: Part of diskfont.library: decrements a 16-bit counter in the entry and, while it is nonzero and the pending bit is set, calls a routine through the library table.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `compute_font_offset`: Part of diskfont.library: computes a signed offset from the difference between two 16-bit fields.
- `process_font_character_table`: Iterates through a table of font character structures to find the entry with the highest metric value.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `copy_null_terminated_string`: Part of diskfont.library: copies bytes from a source string to a destination until a zero byte has been copied.
- `append_string_to_end`: Part of diskfont.library: advances a pointer to the terminating zero of a string, then copies the other string onto that point.
- `forward_string_copy`: Part of diskfont.library: calls the string copy routine with the arguments already in place and returns.
- `count_string_length`: Part of diskfont.library: counts the bytes of a zero-terminated string before its terminator and returns the count.
- `compare_strings_ordered`: Part of diskfont.library: compares two zero-terminated strings byte by byte and returns minus one when the first is lower, one when it is higher, and zero when they are equal.
- `compare_previous_byte_order`: Part of diskfont.library: compares the byte before one pointer with the byte at another pointer and returns minus one when the first is lower, otherwise one.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `find_char_in_string`: Part of diskfont.library: scans a zero-terminated string for a given byte and returns a pointer to its first occurrence, or zero when none is found.
- `find_char_from_pointer`: Part of diskfont.library: scans forward from a pointer for a given byte and returns a pointer to the first match, or zero when the terminator comes first.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 0 into d0, then returns.
- `find_char_backward`: This library routine calculates the length of a string and then scans it backwards from the end to locate the first occurrence of a specified character.
- `validate_font_handle`: This library routine checks the validity of a font handle by attempting two specific operations.
- `collect_font_names_into_buffer`: Part of diskfont.library: walks a list of font entries and copies name text from them into a buffer when a flag bit is set.
- `write_font_data_records`: Part of diskfont.library: copies font data bytes into a buffer in a loop, reducing a remaining count and writing a record header for each chunk.
- `write_font_data_chunks`: Part of diskfont.library: copies bytes one at a time from a source into a buffer, and when the buffer reaches its limit writes a record header with the stored size.
- `scan_fonts_dir_for_fonts`: Part of diskfont.library: opens the FONTS: directory and examines its entries for files with the .font extension, allocating memory and locking the directory as it goes.
- `read_font_file_header`: Part of diskfont.library: reads a block of font file data into a buffer and checks that a tag word equals 3840.
- `read_font_data_records`: Part of diskfont.library: reads font data from a file in a loop, copying bytes into a buffer and checking each record's tag.
- `read_font_name_records`: Part of diskfont.library: reads a 260-byte block from the file, stores each record's values into a list entry and counts the entries.
- `restore_directory_and_free`: Part of diskfont.library: restores the current directory, unlocks the directory and frees memory through library calls.
- `return_zero`: Part of diskfont.library: returns zero with no other work.
- `call_routine_and_return_2`: Part of diskfont.library: calls one routine in the same module and returns, passing no values through.
- `call_external_handler`: This library code calls another unnamed routine and returns, acting as a dispatcher for an external function pointer.

### MegaBall (1991)(E. Mackey)(SW)[a3].adf:MEGABALL

- `service_task_message_port`: Program entry that finds the current task, takes the system lock briefly, waits for and retrieves a message from the task's port, then releases the lock and calls its cleanup routines before returning zero.
- `call_wait_t_o_f`: Wrapper that calls the graphics library function WaitTOF and returns its result to the caller.
- `wait_video_frames`: Waits for the number of video frames given in the register, calling the graphics wait-for-frame routine once per frame.
- `run_main_setup_and_menu`: Main program routine: checks that the diskfont library and the MegaBall font are present, loads the BALL1 and BALL2 pictures and the MegaBall music, opens the graphics and audio resources, then shows a prompt to press 2 for two players or SHIFT-Q to exit.
- `poll_message_loop_and_shutdown`: Polls the exec message port in a loop until a message arrives.
- `poll_message_and_reply`: Polls the exec message port in a loop, replying to each message that arrives.
- `update_playfield_frame`: Per-frame update that copies memory blocks, moves sprites, clears rasters and blits bitmaps, while taking and replying to exec messages.
- `compute_scroll_step_and_draw`: Updates per-frame timing values, computes a scroll step from a width field and calls the drawing routines once per pass.
- `advance_playfield_buffers`: Counts down a row counter and, when it reaches zero, swaps pairs of display buffer pointers and clears their state.
- `draw_scroll_band_rows`: Advances an offset by 40 bytes and draws bands of rows in a loop, computing a step size from a width field and clamping it between 12 and 265.
- `reset_frame_state_and_update`: Increments a frame counter, clears four state fields, then enters the shared per-frame update that draws rows and computes the scroll step.
- `set_pending_flag_then_update`: Sets one status flag word to one and continues into the common per-frame update that draws rows and computes the scroll step.
- `advance_shift_and_update`: Doubles a shift value up to a limit, clears a pending entry, then continues into the common per-frame update that draws rows and computes the scroll step.
- `validate_hunk_type`: Compares a value against AmigaDOS hunk type codes to identify executable or relocation segments.
- `validate_hunk_type_2`: Compares a value against AmigaDOS hunk type codes to identify executable or relocation segments.
- `validate_hunk_types`: Compares data values against AmigaDOS hunk type codes to identify executable or relocation segments.
- `remap_tile_codes_in_table`: Walks a table of byte codes.
- `fill_tile_codes_row`: Writes tile codes along a row, mapping the previous code 7 to 3, 11 to 2 and other values to 10.
- `cycle_tile_codes_row`: Writes tile codes along a row in a repeating pattern starting from two, calling a routine for each cell until the row ends.
- `blit_tile_row_codes`: Writes tile codes along a row starting from three and blits the cell bitmap for each cell through the graphics library.
- `set_two_flags_then_update`: Sets two status flags to one and continues into the common per-frame update that draws rows and computes the scroll step.
- `cycle_buffer_pointer_slots`: When the playback flag is clear and a buffer slot is set, cycles a counter through four buffer slots and loads the next nonzero slot pointer.
- `select_next_buffer_slot`: Selects the next nonzero buffer slot pointer from four slots using a rotating counter, then runs a routine.
- `cycle_stored_state_values`: Steps a small index counter through several stored state values and loads the selected one into a state longword.
- `select_next_state_from_table`: Chooses the next of several stored state values using a wrapping index and loads it into the state longword.
- `run_frame_update_loop`: Runs the per-frame loop, which refreshes a scaled height from the playfield, calls indexed graphics routines through the stored base, and counts frames.
- `decrement_countdown_and_halve_speed`: Decrements a remaining-steps counter while it is active, halves a speed value, and sets a redraw flag.
- `set_state_to_minus_one`: Stores the value minus one in a 16-bit state word and then continues into the shared frame code.
- `setup_audio_sprites_with_cleanup`: Acquires the audio device and three hardware sprites, printing an error message when either cannot be obtained.
- `draw_mega_title_with_sprites`: Draws the title text MEGA with bit-block copies and moves sprites into position.
- `drain_message_port_replies`: Loops over queued messages on a port, replying to each one until the port is empty.
- `poll_input_messages_for_flag`: Waits for the vertical blank, then reads queued messages.
- `update_bounce_timer_and_direction`: Counts down a movement timer and, when it expires, reloads it from a value scaled by a speed setting.
- `forward_graphics_library_call`: Calls one graphics library entry through the stored graphics base and returns, leaving the register results unchanged.
- `lookup_playfield_cell_at_position`: Converts an x and y position into a cell index of a grid with 20 cells per row, using a border offset and cell sizes of 15 by 7.
- `clear_playfield_cell_and_count`: Looks up the playfield cell under a position and, when it holds an object, clears the cell, decrements a remaining count and redraws the cell with a bit-block copy.
- `write_word_as_decimal_digits`: Converts a value to decimal text by dividing by ten thousand and then by successively smaller powers of ten.
- `format_decimal_with_divisor`: Writes a value into a character buffer as decimal ASCII digits, using a divisor register that starts at a caller-supplied value and is divided by ten on each pass.
- `tally_score_until_target_reached`: Redraws a row of score markers while the score divided by 20000 is below the stored target, stepping a counter each time.
- `tally_score_with_status_labels`: Steps the displayed score upward in a nested loop until it reaches the stored target, redrawing the marker row at each step.
- `draw_grid_cell_when_occupied`: Converts a position to a grid cell and, when the position sits on a cell boundary inside the grid and the cell is non-zero, calls a routine.
- `forward_graphics_call_with_result`: Calls one graphics library entry through the stored graphics base and returns the two result registers it leaves.
- `draw_sprite_table_entries`: Walks a table of four-word entries and, for each one, computes a horizontal offset clamped to the screen width from a stored value.
- `set_palette_to_offset_black`: Scales each 12-bit colour table entry by a zero factor, adds a fixed bias, and stores the result in the palette buffer.
- `fade_palette_to_partial_level`: Scales each 12-bit colour entry by a fixed level of twelve out of fifteen, then stores the result in the palette buffer and calls a library routine.
- `fade_palette_to_black`: Scales each 12-bit colour entry by a zero factor and stores the result in the palette buffer.
- `fade_palette_out_framed`: Steps brightness from fifteen down to zero, scaling each four-bit colour component of a palette table and loading each step through the graphics library colour call.
- `abort_pending_io_requests`: Calls the library's AbortIO-style entry repeatedly until it returns zero, so no device requests remain outstanding.
- `wait_for_device_requests`: Calls the library's WaitIO-style entry repeatedly until it returns zero, blocking until outstanding device requests complete.
- `load_board_or_reset_table`: Selects a 68-byte entry from a table, clearing every entry when the selector is the reset value.
- `open_dos_library`: Opens dos.library through the exec library table and stores the returned base for later file calls.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `open_intuition_library`: Opens intuition.library through the exec library table and stores the returned base for the window and screen calls.
- `close_stored_library_base`: Closes the library whose base is held in the global library slot through the exec close call.
- `open_graphics_library`: Opens graphics.library through the exec library table and stores its base for the drawing calls.
- `call_function_via_pointer`: Calls a function through a pointer stored at an offset from a global variable.
- `open_diskfont_library`: Opens diskfont.library through the exec library table and stores its base in the font slot.
- `call_function_via_pointer_2`: Executes a subroutine by dereferencing a pointer located within a global structure.
- `open_iff_library_or_fail`: Opens iff.library and, when the open fails, records an error pointer so the caller can report that the library cannot be found.
- `call_function_via_pointer_3`: Uses a pointer from a global variable to jump to another routine.
- `load_music_for_free_memory`: Compares the available memory with a set of thresholds to choose a memory budget.
- `read_scores_file_into_buffer`: Copies a block of longwords into the scores buffer and then reads the MegaBall.scores file if it opens.
- `write_scores_file`: Opens the MegaBall.scores file and writes the score table to it, then closes the file, provided the open succeeded.
- `load_ball_iff_image`: Loads the BALL2 picture through the iff library.
- `return_empty`: An empty routine that performs no actions and returns.
- `decode_iff_picture_checked`: Decodes the picture held by the iff library and, when decoding fails, records an error pointer and releases the iff resources.
- `open_custom_screen_or_fail`: Opens a custom screen through intuition and, when the open fails, records an error pointer for the caller to report.
- `call_close_screen`: Wrapper that calls the intuition library function CloseScreen and returns its result to the caller.
- `open_window_handle`: Opens a window through intuition and stores the returned window handle for later drawing calls.
- `open_main_window_or_fail`: Opens the main window through intuition and, when the open fails, records an error pointer for the caller to report.
- `call_close_window`: Wrapper that calls the intuition library function CloseWindow and returns its result to the caller.
- `generate_pseudo_random_number`: Mixes several global words with exclusive-or and multiplication, advances a state word, and returns a value reduced modulo the requested range plus one.
- `call_if_slot_nonzero`: Calls the shared routine only when a stored slot value is nonzero, and returns the register pair unchanged otherwise.
- `check_global_flag`: Checks a global variable and calls another routine if a specific condition is met.
- `call_then_return_zero`: Calls one shared routine and returns the value zero to its caller.
- `call_shared_routine_pass_through`: Calls one shared routine and returns the register pair unchanged.
- `find_next_larger_table_byte`: Clears four state words and calls the shared routine, then scans a byte table for the next entry larger than the current one.
- `init_audio_channels_and_index`: Clears four words and builds a pointer index table, then sets state flags.
- `silence_audio_channels_if_active`: When its active flag is set, it clears the flag, zeroes the four audio channel volumes and clears the DMA control bits for the sound channels.
- `advance_audio_playback_step`: Advances a sound playback step counter while playback is active.
- `load_audio_channel_sample_entry`: Copies a four-byte entry into a channel structure and, when the sample index is nonzero, loads the sample pointer and length from a per-sample table, updating the channel volume field.
- `copy_channel_word_to_output`: Copies one 16-bit value from the channel record into the location given by a stored pointer.
- `scale_channel_volume`: Multiplies a stored 16-bit value by a global scale factor, shifts the product right by four bits, and writes the result as the channel volume.
- `compare_low_bits_to_limit`: Takes the low twelve bits of a stored word into a second field and clears a flag when they equal a limit field.
- `update_channel_effect_state`: Reads the effect nibble of a channel record and, when it is nonzero, chooses one of three stored values using a counter modulo three.

### MegaBall (1991)(E. Mackey)(SW)[a3].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `stub_infinite_loop_gap`: Only spins forever, so it is a filler gap in the decoded code rather than a real routine with behaviour.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `stub_bad_instruction_data`: A single bad-instruction trap with no real code, so it carries no behaviour.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `spin_after_task_setup`: Its decoded body only spins in an infinite loop with no exit.
- `close_and_open_library`: Opens a library by name using exec.OldOpenLibrary, then closes it with exec.CloseLibrary, and returns 5.
- `free_node_when_countdown_ends_3`: Calls two routines to tear down a node and decrements a countdown field.
- `finish_node_or_defer_release`: When the countdown in a node has reached zero it removes the node, releases its memory and returns a stored result.
- `close_library_and_free_node`: Calls routines that close a library and free a node's memory, then returns a stored result word from the node.
- `open_file_and_allocate_buffer`: Opens a file using a system call, checks for valid file format markers, and allocates memory for a buffer with specific requirements based on file type.
- `frag_movem_movea_move_beq_jsr_bsr_rts`: Short code fragment that saves registers on the stack, then copies a6 to a5, then copies a1 to d0, then branches if the last result was zero, then copies the memory just below a1 (moving a1 down) to d0, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `find_list_entry_by_key`: Walks a list of variable-length records, each with a key word and a size field, and returns the record whose key equals the value passed in.
- `add_eight_to_call_result`: Calls a routine and adds eight to the value it returns.
- `copy_bytes_counted_inclusive`: Copies bytes from the source to the destination, decrementing a count until it wraps past zero.
- `copy_bytes_until_counter_wraps`: Copies bytes one at a time, decrementing a counter before each copy and stopping when the counter wraps to minus one.
- `decode_run_length_bytes`: Decodes a run-length stream in which a negative control byte repeats the following byte the given number of times, and a positive control byte copies that many literal bytes to the output.
- `decode_packed_byte_runs`: Writes a repeated byte run for each control value and then copies literal bytes from the input, continuing until the output count is used up.
- `call_shared_routine_only`: Calls one shared routine and returns without doing any other work.
- `write_ilbm_picture_file`: Writes an IFF ILBM picture by emitting a FORM header, an ILBM tag and a 20-byte bitmap header chunk.
- `write_sized_chunk_with_padding`: Pads a picture chunk length to a word boundary and writes it through the file library entries, checking each step.
- `close_file_if_open`: Closes the open file handle when the open flag is set, and then calls the shared routine.
- `emit_weighted_row_sums_3`: Library code that computes eight weighted sums from a 16-bit header record and a multiplier, then writes each value with repeated DOS write calls and stops early if a call returns an error.
- `emit_weighted_sums_and_total_3`: Library code that computes eight weighted sums like its neighbour, but also accumulates a running total from a subroutine call and writes the values through the DOS library, stopping on the first error.
- `count_run_length_until_limit`: Counts successive bytes of an input stream while they stay below a limit, adding each run length to a running total.
- `encode_run_with_length_byte`: Scans input for a run of up to 128 bytes, writes the run length as a single byte, and copies the run to the output.
- `encode_literal_runs_with_header`: Copies literal runs of input bytes to the output, writing a length byte before each run and accumulating the total count.
- `count_matching_byte_run_3`: Counts how many consecutive bytes equal the first byte, stopping at the end of the buffer or at a run length of 128, to decide whether a run should be packed.
- `find_node_for_current_task_3`: Finds the current exec task and walks a linked list of nodes, returning the node whose stored task field matches it, or null when none matches.
- `clear_field_and_return_true`: Clears a 32-bit field in the record when a condition flag is not set, then returns one.
- `store_nonzero_field_value`: Stores the input value in a record field when the value is nonzero, and returns zero.
- `frag_movem_movea_bsr_tst_beq_move_clr_r`: Short code fragment that saves registers on the stack, then copies a6 to a5, then calls find_node_for_current_task_3, then tests d0, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then clears the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `frag_move_movea_bsr_beq_bra`: Short code fragment that copies a2 to the stack, then copies a1 to a2, then copies an address to d0, then calls find_list_entry_by_key, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `frag_movea_bsr_beq_cmpi_blt_bset_rts`: Short code fragment that copies a2 to a1, then calls another routine, then branches if the last result was zero, then copies d0 to a0, then calls another routine, then compares the memory at an offset from a0 with 6, then branches if the comparison was less, then sets bit 11 of d0, then copies the top of the stack to a2, then returns.
- `compute_position_limit_flags`: Builds a status word from a record.
- `read_ilbm_header_fields`: Checks for an ILBM chunk tag and, when it matches, copies four header words from the input record into a local array before handling the picture data.
- `expand_byte_triples_to_words`: Converts groups of three input bytes into one 16-bit value by combining their nibbles, writing one word per group until the picture length is covered.
- `offset_pointer_result`: Adds eight to a value returned by another routine.
- `jump_to_find_list_entry_by_key`: Jump stub: passes control straight on to find_list_entry_by_key.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `jump_to_close_library_and_free_node`: Jump stub: passes control straight on to close_library_and_free_node.
- `jump_to_finish_node_or_defer_release`: Jump stub: passes control straight on to finish_node_or_defer_release.
- `jump_to_free_node_when_countdown_ends_`: Jump stub: passes control straight on to free_node_when_countdown_ends_3.
- `allocate_task_record`: When the zero condition holds, allocates a record and stores a task identifier in it.
