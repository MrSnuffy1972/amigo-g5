# Game 2185 (megaball (1991)(e. mackey)(sw)[m ale]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02185). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909932 top-level bytes in 20 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 325 of 325 named (0 author symbols), 325 of 325 described (45 by rule, 59 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2811 of 2811 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8464 of 8464 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 419742 |
| code | 31152 |
| data | 137972 |
| padding | 4138 |
| unused | 316928 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:iff.library | 3 | 673 | 40 |
| 8 | 1 | 2 | 1 |
| iff.library | 3 | 673 | 49 |
| diskfont.library | 13 | 830 | 53 |
| MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:SHOW | 2 | 206 | 7 |
| MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:MEGABALL | 3 | 3630 | 84 |
| MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:bootblock | 1 | 107 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 688 | 53 |
| unit:u4#packproof-None#unpacked | 2 | 1655 | 36 |

## Cases handled

- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- megaball (1991)(e. mackey)(sw)[m ale]/MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:SHOW: PowerPacker 2.3 (xfd) stream found by ancient scan (5076 -> 6112 bytes) but only 0 of 3 sampled windows are in reference RAM: not used
- u4#packproof-None: code lead from fmtread (6112 bytes, hunk exe), 0 of 3 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- megaball (1991)(e. mackey)(sw)[m ale]/MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:SHOW: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `load_password_checked_file` (u4#packproof-None#unpacked): Opens a named file, reads its header, prompts for a password if required, and allocates memory to decrunch the data. Kind: password check. Pass path: The routine loads a password-protected file and checks it against user input. If the password is correct, execution continues normally; otherwise, it displays 'Incorrect password, loading aborted!' and exits. The call sites show branching a.

## Functions


### MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:iff.library

- `run_iff_library_entry_check`: Entry point of the iff library file: it opens the DOS library, calls two of its routines, closes it again and returns a fixed error code of five.
- `open_dos_and_init_list_2`: Library code that stores its argument in a record, opens the DOS library through the exec library and saves the returned base, then sets up an empty list head at a fixed offset in the record.
- `allocate_and_queue_task_record`: When a condition holds, looks up the current task, allocates a memory block, stores the task pointer in it and adds it to a list.
- `free_node_when_countdown_ends`: Calls two routines to tear down a node and decrements a countdown field.
- `remove_close_library_when_idle`: When its counter is zero, removes an item from its list, closes a library, frees the memory and returns a stored value.
- `remove_close_and_free_record`: Removes an item from its list, closes a library and frees its memory, then returns a value read from the record.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `read_iff_form_record`: Opens a file, reads a chunk header, and when the chunk type is FORM allocates a record and fills it with the size and position read from the file.
- `process_iff_form_record`: Library code that checks if a chunk is a FORM type, allocates a record, and populates it with size and field data before closing a file.
- `create_form_record_from_args`: Checks that a chunk type is FORM, allocates a record for it, and stores the given size and two values in the record.
- `allocate_iff_chunk_record`: Allocates a memory block, stores a size and chunk type in it along with two further values, and returns the block, or zero when allocation fails.
- `read_chunk_header_record`: Stores a value in the first field of a record, reads data from the file into the record, and records two more values in later fields.
- `store_fields_and_close_file`: Stores three values into a record, then closes the file through the dos library and returns.
- `forward_to_iff_helper`: Calls one routine and returns, adding no other work.
- `free_block_if_present`: Frees a memory block when one is passed in, using the exec library's free-memory routine, then calls another routine and returns.
- `find_list_entry_by_key`: Walks a list of variable-length entries, each with a length field, and returns the entry whose first longword equals the search key.
- `add_eight_to_routine_result`: Calls another routine and returns its result plus eight.
- `unpack_triplet_bytes_to_words_3`: Library code that converts consecutive three-byte groups into 16-bit words, placing the first byte in the high bits and the upper nibble of the third byte in the low bits.
- `decode_ilbm_picture_body`: Library code that checks the ILBM form tag, copies the bitmap header fields, and calls its decoding subroutines to fill the picture planes in the output buffer.
- `tiny_move`: Small routine of 1 instruction that copies (a0)+ to (a1)+.
- `copy_byte_block`: Copies a block of bytes from a source address to a destination address, using a count held in a register.
- `unpack_packbits_run_stream_2`: Library code that decodes a PackBits-style run-length stream: a negative control byte repeats the next byte, while a non-negative control byte copies that many following bytes literally, until the output count is used up.
- `forward_to_iff_decoder`: Calls another routine and returns without other work, forwarding the caller's request to it.
- `write_ilbm_file_with_header`: Writes an IFF ILBM file header, then for each image word expands it into three bytes and writes them to the file, closing the file when done.
- `finish_iff_chunk_and_close`: Pads the written chunk to a four-byte boundary when needed, seeks back to the chunk size field, writes the final size and closes the file.
- `close_file_if_open`: Closes the file through the dos library when a flag is set, then calls another routine and returns.
- `emit_weighted_row_sums_3`: Library code that computes eight weighted sums from a 16-bit header record and a multiplier, then writes each value with repeated DOS write calls and stops early if a call returns an error.
- `emit_weighted_sums_and_total_3`: Library code that computes eight weighted sums like its neighbour, but also accumulates a running total from a subroutine call and writes the values through the DOS library, stopping on the first error.
- `pack_bytes_run_length_encode`: Compresses a block with the PackBits run-length method: a run of at least three equal bytes becomes a negative count and the byte, and other bytes become literal runs with a positive count.
- `pack_bytes_run_length_alternate`: Second entry of the same run-length encoder.
- `write_packbits_literal_run`: Part of the run-length encoder that writes a block of literal bytes with a positive count, then checks for the next repeated run, and returns the output size so far.
- `count_matching_byte_run_3`: Counts how many consecutive bytes equal the first byte, stopping at the end of the buffer or at a run length of 128, to decide whether a run should be packed.
- `find_node_for_current_task`: Finds the current exec task and walks a linked list of nodes, returning the node whose stored task field matches it, or null when none matches.
- `clear_record_field_when_flagged`: Calls another routine, then clears a field in the record when a condition does not hold, and returns one.
- `store_nonzero_value_in_record`: Calls another routine, then stores the register value in a record field when that value is non-zero, and returns zero.
- `take_record_value_or_fail`: Calls another routine.
- `return_minus_one_failure`: Returns minus one to the caller, signalling failure, with no other work.
- `compute_bitmap_mode_flags`: Returns a mode flags word taken from a header, with an extra flag bit set when the stored depth is greater than five and a second condition holds.
- `add_depth_mode_flag`: Calls routines to obtain a mode flags word and sets an extra flag bit when the stored depth is greater than five, then returns the word.
- `compute_display_mode_flags`: Derives display flags from the width, depth and a second dimension in a header.

### 8

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.

### iff.library

- `run_iff_library_entry_check_2`: Entry point of the iff library file: it opens the DOS library, calls two of its routines, closes it again and returns a fixed error code of five.
- `open_dos_and_init_list`: Library code that stores an argument in a record, opens the DOS library, and initializes an empty list head at a fixed offset in the record.
- `update_task_record_fields`: Library code that finds the current task's record and updates specific fields within it.
- `return_stack_argument`: Returns the first argument pushed on the stack, unchanged.
- `free_node_when_countdown_ends_2`: Calls two routines to tear down a node and decrements a countdown field.
- `manage_record_lifecycle`: Library code that either sets a pending bit on a record if the countdown is non-zero, or removes the record and closes the associated library if the countdown is zero.
- `close_and_free_record`: Library code that closes a library, frees memory, and returns a value stored in a record.
- `return_void`: This routine is an empty function that performs no operations and immediately returns to its caller.
- `process_iff_form`: Library code that identifies a FORM chunk and populates a record with its size and field data.
- `process_iff_form_record_2`: Library code that verifies a chunk type is FORM, allocates a record, and stores size and field values into that record.
- `allocate_iff_chunk_record_2`: Library code that allocates a memory block and populates it with a size, a chunk type, and two provided values.
- `create_iff_record`: Library code that allocates memory for a record, populates its fields with provided parameters, and calls another routine to read data into it.
- `allocate_iff_record`: Library code that populates a record's fields with provided parameters and calls another routine to read data into it.
- `store_record_fields`: Library code that stores two values into a record and then calls another routine.
- `forward_to_helper_and_return`: Library code that calls a single subroutine routine and returns without other work.
- `free_iff_record_if_present`: Library code that frees the memory of a record through the exec library when a pointer is present, then calls a subroutine.
- `find_chunk_by_tag_2`: Library code that walks a list of length-prefixed chunks following a header, comparing each chunk's tag with the requested value.
- `return_call_result_plus_eight_3`: Library code that calls a subroutine and returns its result with eight added to it.
- `unpack_triplet_bytes_to_words_2`: Library code that converts consecutive three-byte groups into 16-bit words, placing the first byte in the high bits and the upper nibble of the third byte in the low bits.
- `decode_iff_bitmap`: Library code that decodes bitmap rows and accumulates the data into a destination buffer.
- `accumulate_bitmap_rows`: Decodes the rows of image data through a decompression routine and adds the first word of each source row to every word of the destination row, repeating over the image rows.
- `accumulate_bitmap_rows_with_header`: Copies header fields from the source record, then decodes each image row through a decompression routine and adds the first word of the row to every word of the destination, until the data end is reached.
- `accumulate_bitmap_rows_from_entry`: Enters the row decoding loop partway through, decoding each image row through a decompression routine and adding the first word of the row to every destination word until the rows are finished.
- `accumulate_bitmap_rows_by_mode`: Checks a mode byte.
- `accumulate_bitmap_rows_if_flag`: When a flag byte equals one, decodes image rows and adds the first word of each row to every destination word.
- `accumulate_bitmap_rows_to_limit`: Decodes image rows through a decompression routine, adding the first word of each row to every destination word, until the position reaches a limit held in a register.
- `execute_conditional_store`: Calls another routine and stores the resulting register value into a record field only if that value is non-zero.
- `copy_byte_block_2`: Library code that copies a block of bytes from one memory location to another using a specified count.
- `copy_byte_increment`: Library code that copies a single byte from one memory location to another and increments both pointers.
- `unpack_packbits_data`: Library code that decompresses data using a PackBits-style algorithm, handling both repeated runs and literal sequences.
- `unpack_packbits_run_data_alternate`: Decompresses PackBits-style run-length data in a second form: a control byte with the high bit set repeats the next byte for the given run, and a control byte without it copies the following literal bytes, until the output count is used up.
- `call_single_routine_and_return_2`: Library code that calls one routine and returns without doing any other work.
- `write_iff_chunk_header`: Library code that writes an IFF chunk header and processes image data by converting bitplane information into a byte buffer.
- `close_iff_file_on_error`: Library code that attempts to finalize a file write and closes the file handle if certain conditions are met or errors occur.
- `close_iff_handle_if_open`: Library code that closes the DOS file handle when it is open, then calls a subroutine.
- `emit_weighted_row_sums_2`: Library code that computes eight weighted sums from a 16-bit header record and a multiplier, then writes each value with repeated DOS write calls and stops early if a call returns an error.
- `emit_weighted_sums_and_total_2`: Library code that computes eight weighted sums like its neighbour, but also accumulates a running total from a subroutine call and writes the values through the DOS library, stopping on the first error.
- `encode_packbits_alternating`: Library code that implements a PackBits compression loop, alternating between writing literal runs and repeated byte runs.
- `encode_packbits_literal_runs`: Library code that processes a data stream to identify and encode literal byte sequences into a compressed format.
- `perform_packbits_compression`: Library code that implements the PackBits run-length encoding algorithm to compress a block of data.
- `count_matching_byte_run_2`: Library code that counts how many consecutive bytes match the first byte, up to a maximum of one hundred and twenty-seven.
- `find_node_by_task_id_2`: Library code that retrieves the current task identifier and traverses a linked list to find a record with a matching identifier.
- `reset_field_and_return_one_2`: Library code that calls another routine and, if the zero flag is not set, clears a longword field in a record before returning one.
- `store_nonzero_field_value_2`: Library code that calls another routine and, if the input value is not zero, stores that value into a specific field of a record.
- `get_and_clear_record_field`: Library code that calls another routine to find a record, then either returns a longword from a field and clears it, or returns a failure value.
- `return_failure_constant`: Library code that returns a constant value of negative one.
- `extract_mode_flags_with_limit`: Library code that retrieves a value from a record and conditionally sets a bit if a byte at a specific offset exceeds five.
- `compute_size_flag_word`: Library code that calls another routine and conditionally sets a bit in the result if a byte in a record exceeds five, provided the zero flag is not set.
- `compute_size_flag_bits_2`: Library code that builds a bitmask based on whether a byte is less than five and a word is greater than a specific value, and whether another word exceeds a limit.

### diskfont.library

- `store_argument_and_register_object`: Calls a library routine to obtain a value.
- `store_argument_and_register_object_2`: Library code that obtains a value from one library routine.
- `open_dos_and_graphics_libraries`: Opens two libraries and, when both open, creates a structure with an empty list header and returns it.
- `release_unused_font_entries`: Walks a list of loaded font entries, removes each entry whose use count is not positive, then closes two libraries, frees the object and returns the stored value once no users remain.
- `close_and_free_when_unused`: When the use count is zero, closes two libraries, removes the object from its list, frees its memory and returns a stored value.
- `mark_object_pending_release`: Sets the high bit of a flag byte in the object to mark it as pending release, then returns zero.
- `return_immediately`: This library routine is empty and returns immediately.
- `clear_flag_and_increment_use`: Clears the pending-release bit in a flag byte of the object and increments its use count.
- `decrement_use_count_checking_pending`: Decrements the object's use count.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `compute_font_offset`: Calculates a signed offset value based on the difference between two 16-bit values and a bitwise comparison of two byte arrays.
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
- `copy_null_terminated_string`: Copies bytes from a source string to a destination one at a time, including the terminating zero byte, until the zero byte has been copied.
- `append_null_terminated_string`: Advances to the zero byte that ends the destination string, then passes that position and the source argument to another routine, so the source text is appended after the existing text.
- `forward_to_library_handler`: Calls another routine and returns without doing other work, so it acts as a forwarding entry point for the library.
- `measure_null_terminated_string_length`: Counts the bytes before the zero terminator of a string and returns that count.
- `compare_null_terminated_strings`: Compares two zero-terminated strings byte by byte, returning zero if they are identical, minus one if the first differing byte of the first string is smaller, and one otherwise.
- `compare_adjacent_bytes`: Compares the byte just before one address with the byte at another address, returning minus one when the first is smaller and one otherwise.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `find_char_in_string`: Scans a zero-terminated string for a given byte and returns its address, or zero if the terminating zero byte is reached first.
- `find_char_after_current_position`: Advances past the current position in a zero-terminated string and returns the address of the next byte matching the search byte, or zero if the terminating zero byte is reached first.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 0 into d0, then returns.
- `find_char_backward`: This library routine calculates the length of a string and then scans it backwards from the end to locate the first occurrence of a specified character.
- `validate_font_handle`: This library routine checks the validity of a font handle by attempting two specific operations.
- `build_available_fonts_list`: Walks a list of font entries and writes a header and an array of records, each holding a name and style fields, into a caller's buffer.
- `append_loaded_font_records`: Walks the list of loaded font entries, copying each name and style fields into the next record of the caller's array and counting the records.
- `scan_font_directory_buffer`: Copies characters from a read buffer into a name buffer, and when a name is complete records its entry in the caller's array.
- `scan_fonts_directory_files`: Locks the FONTS directory and walks its entries with examine and next-entry calls.
- `read_font_file_entries`: Reads a font file's header, checks that its first word matches the expected font file signature, then reads each font record, storing names and sizes in the output list and counting them.
- `parse_font_file_entries`: Iterates through a file to extract font record metadata and character data into a structured table.
- `finish_font_file_read`: Reads the remaining font records from the file, closes it and releases its buffers.
- `release_font_scan_buffers`: Frees the scan buffer and unlocks the directory, then returns a positive error value when the count went below zero, otherwise zero.
- `return_zero`: Returns zero to the caller with no other work.
- `call_unknown_handler`: This library routine invokes another routine and then returns.
- `forward_to_external_handler`: Calls another routine through a function pointer and returns, with no other work.

### MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:SHOW

- `load_executable_hunk_table`: Program entry code for the loader that allocates memory for each executable hunk, records the block addresses in a table, and checks each hunk against AmigaDOS hunk type codes.
- `return_without_work`: Empty stub that returns to the caller without doing any work.
- `busy_wait_loop`: Counts a register down to zero in a loop, using time without any other effect, and returns.
- `decode_packed_byte_stream`: Reads control codes from an input stream and writes decoded bytes to an output buffer, either copying a run of bytes or repeating a value.
- `tiny_moveq`: Small routine of 1 instruction that loads 1 into d0.
- `decrement_loop_with_space_wrap`: Decrements a byte held in a data register once for each step of a count, and replaces it with a space character when it wraps to zero.
- `stub_bad_instruction_data`: Decoder artefact: the bytes at this address do not decode as valid code, so no behaviour can be recovered from them.

### MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:MEGABALL

- `service_task_message_port`: Program entry that finds the current task, takes the system lock briefly, waits for and retrieves a message from the task's port, then releases the lock and calls its cleanup routines before returning zero.
- `call_wait_t_o_f`: Wrapper that calls the graphics library function WaitTOF and returns its result to the caller.
- `wait_for_frames`: Waits for the given number of display frames, calling the graphics library's vertical-blank wait once per frame.
- `run_main_program_setup`: Main program routine that opens the diskfont, graphics and device resources, sets up the display and an interrupt server, shows a prompt telling the user to press 2 for two or SHIFT-Q to exit, and then runs its main loop.
- `reply_messages_and_run_shutdown`: Replies to port messages as they arrive and runs the same polling loop, going on to a shutdown sequence of library calls when its countdown reaches minus one.
- `advance_sprite_history_and_blit`: Clears three counters, shifts a set of stored values one slot back in a history buffer, copies memory, blits the bitmap, moves sprites and clears the raster.
- `run_speed_adjusted_frame_loop`: Clears a state value, lowers a speed counter by four with a floor of five, then runs the shared frame loop that calls the library for each frame.
- `advance_timers_and_redraw_frame`: Computes a timer value from a stored count, updates two sequence counters and swaps stored state values when a condition holds, then redraws the frame through library calls.
- `draw_cell_grid_and_update`: Draws a grid of cells by making pairs of library calls for each of three rows, then updates the display and the speed counters in the shared frame loop.
- `reset_counters_and_run_loop`: Increments a counter, clears four state values and a sequence counter, cancels a pending request when one exists, then runs the shared frame loop.
- `enter_frame_loop_mode_one`: Sets one state flag to one, then runs the shared frame loop that draws and updates the bitmaps each frame.
- `scale_speed_and_run_loop`: When a step counter is below two, increments it and doubles a speed value, cancelling a pending request first if one exists.
- `terminate_and_cleanup`: Sets several global flags to zero and calls a routine to release all opened devices, ports, and interrupt servers.
- `terminate_and_cleanup_2`: Sets several global flags to zero and calls a routine to release hardware devices, ports, and the interrupt server.
- `reset_global_state`: Resets several global variables to zero and calls a routine via a pointer stored in a global variable.
- `remap_cells_and_run_loop`: Remaps each cell code in a region to one of a small set of values, then runs the shared frame loop.
- `write_cells_and_run_loop`: Writes cell codes into a buffer, mapping each input value to one of a small set of codes, then runs the shared frame loop.
- `write_pattern_and_run_loop`: Writes a repeating cell pattern into a buffer, calling a library routine for each entry, then runs the shared frame loop.
- `write_cell_pattern_and_blit`: Writes a repeating cell pattern into a buffer and blits it through the graphics library, stepping through the buffer until its limit.
- `enter_frame_loop_mode_five`: Sets two state flags to one, then runs the shared frame loop that draws and updates the bitmaps each frame.
- `cycle_four_step_value`: Advances a four-step counter and selects the matching stored value for the next step, repeating while that value is zero, then runs the shared frame loop.
- `select_three_step_value`: Selects one of three stored values from a counter that advances on each pass, then runs the shared frame loop.
- `select_two_step_value`: Selects one of two or three stored values from a counter that advances on each pass, then runs the shared frame loop.
- `reset_step_value`: Resets a step counter, selects the first stored value, steps through the remaining stored values while they are zero, then runs the shared frame loop.
- `call_twice_then_run_loop`: Makes two calls to other routines, then runs the shared frame loop that draws and updates the bitmaps each frame.
- `halve_speed_and_run_loop`: When a step counter is not minus one, decrements it and halves a speed value, cancelling a pending request first if one exists.
- `enter_frame_loop_reverse_mode`: Sets a mode value to minus one, then runs the shared frame loop that draws and updates the bitmaps each frame.
- `release_devices_and_ports`: Shuts down the devices, ports and interrupt server the program opened: aborts and waits on pending I/O, removes the interrupt server and port, closes the device, and frees the signal and memory before returning.
- `draw_title_text_and_blit`: Draws a text string through the graphics library after setting the drawing mode and cursor position, then blits and clears the rasters around it.
- `drain_port_messages`: Takes and replies to every pending port message until none remain, then returns.
- `wait_for_flagged_message`: Waits for frame timing, then takes each port message, replies to it and records whether one of its flag bits is set, repeating until a flag is found.
- `update_bounce_timing_and_position`: Counts down a timer and, when it expires, reloads it from a speed value.
- `call_graphics_routine_once`: Calls one graphics library routine and returns, with no other work.
- `check_grid_cell_at_position`: Converts a position into a grid cell index and reads the cell value there.
- `clear_grid_cell_and_blit`: Converts a position into a grid cell.
- `format_decimal_digits`: Writes the digits of an unsigned number as decimal characters into a buffer, starting from the ten-thousands place and ending after the last digit, without a terminator.
- `format_decimal_with_divisor`: Writes a value into a character buffer as decimal ASCII digits, using a divisor register that starts at a caller-supplied value and is divided by ten on each pass.
- `check_level_end_show_score`: Draws a row of marks with the blitter, and when the computed value reaches the target it writes the score and board label text, then displays them and returns.
- `show_score_when_target_reached`: Updates a counter from a stored value on each pass, and when that value reaches the target it writes the score and board label text and displays it.
- `draw_grid_cell_when_occupied`: Converts a position to a grid cell and, when the position sits on a cell boundary inside the grid and the cell is non-zero, calls a routine.
- `forward_bitmap_blit_call`: Forwards a single argument-free call into the graphics library through its jump vector and returns the two result registers the library leaves behind.
- `blit_sprite_table_entries`: Walks a table of sprite records, clamping each record's horizontal position against a limit and passing its position, size and bitmap fields to the graphics library.
- `fade_palette_in_steps`: Builds thirteen palette levels by scaling each 4-bit red, green and blue value of a source palette by a rising factor and adding a fixed offset.
- `fade_palette_out_steps`: Steps a palette from full strength down to zero across thirteen levels by scaling each colour channel, loading each level and running two routines per step.
- `ramp_palette_brightness_steps`: Ramps a palette from black to full brightness across sixteen levels by scaling each 4-bit colour channel and loading each level.
- `fade_palette_out_framed`: Steps brightness from fifteen down to zero, scaling each four-bit colour component of a palette table and loading each step through the graphics library colour call.
- `abort_io_until_cleared`: Repeatedly calls the exec library's abort-I/O entry on a stored request block until it returns zero, cancelling any outstanding transfers before the routine returns.
- `wait_io_until_complete`: Repeatedly calls the exec library's wait-for-I/O entry on a stored request block until it returns zero, so the routine blocks until the transfer finishes.
- `handle_board_file_selection`: Ignores input while a flag is set; otherwise it either clears the record table or selects one record by index, sets its state fields and calls library routines.
- `open_dos_library`: Opens the DOS library through the exec library's open entry and stores the returned base for later calls.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `open_intuition_library`: Opens the intuition library through the exec library's open entry and stores the returned base in a global slot.
- `close_library_via_exec`: Closes a previously opened library through the exec library's close entry, using the library base held in a global.
- `open_graphics_library`: Opens the graphics library through the exec library's open entry and stores its base in a global slot for later graphics calls.
- `call_library_function`: Calls a function through a pointer stored at an offset from a global variable.
- `open_diskfont_library`: Opens the diskfont library through the exec library's open entry and stores its base in a global slot.
- `call_library_function_2`: Executes a routine by dereferencing a pointer located within a global variable.
- `open_iff_library_checked`: Opens the iff library and stores its base; if the open fails, it points a data slot at a fixed data area instead.
- `call_library_function_3`: Performs an indirect call to a function address retrieved from a global variable.
- `load_music_by_available_memory`: Compares the free memory reported by the system against a set of size thresholds, and when enough is available it allocates a buffer, opens the music file and reads it in.
- `copy_block_then_load_scores`: Copies a block of longwords up to a fixed end address, then opens the scores file, reads it and calls two library routines when the read succeeds.
- `write_scores_file`: Opens the scores file, writes a block through the DOS library and closes it, calling the write and close entries only when the open succeeds.
- `load_ball_iff_colour_table`: Loads the colour table of the ball image through the iff library and, if the call fails, points a data slot at a fixed area and reports the error.
- `stub_no_operation_return`: Does nothing and returns; the routine is an empty stub reached from two call sites.
- `decode_ball_iff_picture`: Decodes an IFF picture through the iff library and, when decoding fails, points a data slot at a fixed area and reports the failure.
- `open_custom_screen_checked`: Opens a custom intuition screen and stores the result, and on failure points a data slot at a fixed area instead.
- `call_close_screen`: Wrapper that calls the intuition library function CloseScreen and returns its result to the caller.
- `open_intuition_window`: Opens an intuition window and stores its handle in a global slot for later drawing calls.
- `open_main_window_checked`: Opens the main intuition window, storing the handle and redirecting a data slot to a fixed area when the open fails.
- `call_close_window`: Wrapper that calls the intuition library function CloseWindow and returns its result to the caller.
- `generate_pseudo_random_number`: Mixes several global words with exclusive-or and multiplication, advances a state word, and returns a value reduced modulo the requested range plus one.
- `call_routines_when_flagged`: Calls two routines only when a flag is set, and otherwise returns without doing anything.
- `check_flag_and_call`: Checks a global flag and calls another routine if the flag is non-zero.
- `call_routine_return_zero`: Calls a single routine and returns zero.
- `forward_call_and_return_result`: Calls one routine and passes through the two result registers that routine leaves.
- `initialise_sequence_playback`: Scans the sequence order table for the next entry, builds pattern pointer records for that sequence, clears the playback counters and marks playback as active.
- `init_audio_channels_and_index`: Clears four words and builds a pointer index table, then sets state flags.
- `silence_audio_channels_when_flagged`: When a playback flag is set, it clears the flag and silences the four audio channels by zeroing their volumes and clearing the audio DMA bits.
- `advance_playback_and_reload_audio`: Steps the playback position through the order table with wrap-around at 128, jumping back to the loop start at the end marker.
- `decode_pattern_cell_effects`: Decodes one four-byte pattern cell, storing the sample pointer, length and period for its channel, then applies a volume, speed or effect command from the cell's low nibble.
- `copy_record_word_to_target`: Copies a 16-bit field from a state record into a target location passed by pointer.
- `scale_channel_volume`: Multiplies a stored 16-bit value by a global scale factor, shifts the product right by four bits, and writes the result as the channel volume.
- `compare_low_bits_to_limit`: Takes the low twelve bits of a stored word into a second field and clears a flag when they equal a limit field.
- `lookup_table_value_by_threshold`: Selects one of three fields by a global counter taken modulo three, then scans a table of 36 entries for the first value not below the record's threshold and stores the match in the record.

### MegaBall (1991)(E. Mackey)(SW)[m ALE].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
- `boot_reset_and_jump`: Boot entry point that calls the reset routine and then jumps to the program's main code address held in a global.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `null_routine`: This routine is empty and contains no executable instructions.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `setup_task_node_and_loop`: The decompiled body is only an endless loop, but the library calls it makes show that the entry finds the current task, allocates memory and adds a node to a list before looping.
- `close_and_open_library`: Closes a library and then opens it again using specific library calls, returning the value 5.
- `initialize_node_structure`: Sets up a node structure with initial values and calls a library function to allocate memory, storing the result at offset 40 of the structure.
- `free_node_when_countdown_ends_3`: Calls two routines to tear down a node and decrements a countdown field.
- `release_node_or_mark_pending`: Releases the node through the exec library and returns its stored result when the countdown field is zero.
- `close_library_and_free_node`: Calls routines that close a library and free a node's memory, then returns a stored result word from the node.
- `parse_iff_header`: Reads and validates an IFF file header, allocates memory for the file structure, and sets up the file record with specific identifiers when the format is correct.
- `open_iff_form_file`: Library code that opens an IFF file through the DOS library, reads its first chunk tag and verifies that it is a FORM, allocating and filling a record for it.
- `read_iff_form_chunk_header`: Library code that reads a chunk header from the open IFF file through the DOS library.
- `allocate_iff_chunk_record_3`: Library code that allocates a record for a chunk, stores the supplied tag and sizes in it, and returns a numbered error code if the allocation fails.
- `write_chunk_tag_and_params`: Part of the IFF library: stores a tag value at the start of a buffer and writes it out through the file write call.
- `store_fields_and_close_file_2`: Stores three values into a record at the address held in an address register, then closes the open file through a DOS call.
- `forward_to_helper_and_return_2`: Calls a subroutine to reset a field and then returns without performing any additional operations.
- `free_iff_record_if_present_2`: Frees memory allocated for an IFF record through the exec library when a pointer is provided, then calls a subroutine to reset a field.
- `find_list_entry_by_key_2`: Walks a list of variable-length entries, each with a length field, and returns the entry whose first longword equals the search key.
- `add_eight_to_call_result`: Calls a routine and adds eight to the value it returns.
- `copy_block_bytes_by_count`: Copies bytes one at a time from the source to the destination until the count held in the data register expires.
- `copy_block_bytes_checked_first`: Copies bytes from the source to the destination, testing the count before each byte, until the counter wraps past zero.
- `unpack_packbits_run_stream`: Decodes a PackBits-style run-length stream: a negative control byte repeats the next byte, while a non-negative control byte copies that many following bytes literally, until the output count is used up.
- `unpack_rle_repeat_and_literal`: Decodes a run-length stream in which each control byte either repeats a byte a set number of times or copies literal bytes, writing output until the count reaches zero.
- `call_single_routine_and_return`: Calls one routine and returns without doing any other work.
- `write_ilbm_picture_file`: Writes an IFF ILBM picture: it emits the form, picture-type and header chunk tags, converts each source word into three bytes of packed data, and writes the result through the DOS library.
- `finish_file_write_and_close`: Checks the result of the preceding write, calls the file write sequence through the DOS library on success, and closes the file.
- `close_file_if_flagged`: Closes the open file through the DOS library when a flag is set, then calls a subroutine.
- `emit_weighted_row_sums`: Computes eight weighted sums from a 16-bit header record and a multiplier, then writes each value with repeated DOS write calls and stops early if a call returns an error.
- `emit_weighted_sums_and_total`: Computes eight weighted sums like its neighbour, but also accumulates a running total from a routine call and writes the values through the DOS library, stopping on the first error.
- `pack_bytes_packbits_stream`: Packs a source buffer into a PackBits-style stream by choosing repeat or literal runs, writing a control byte before each run and counting the bytes written.
- `pack_literal_bytes_packbits`: Writes a literal run of bytes into a PackBits-style output, emitting a count byte and copying the bytes until a repeat is detected or the limit is reached.
- `emit_packbits_runs`: Walks the source and writes either a repeated-byte run or a literal run into the output with the matching control byte, returning the total count after each run.
- `count_matching_byte_run`: Counts how many consecutive bytes equal the first byte, stopping at the end of the buffer or at a run length of 128.
- `find_node_for_current_task_2`: Finds the current exec task and walks a linked list of nodes, returning the node whose stored task field matches it, or null when none matches.
- `reset_field_and_return_one`: Clears a field in the target record when the test flag is not set, then returns one.
- `store_nonzero_field_value`: Stores the incoming value in a field of the target record when that value is nonzero, then returns zero.
- `get_and_clear_field`: This library code calls another routine to find a record, then either returns a longword from that record and clears it, or returns a failure value.
- `set_failure_flag_and_branch`: Sets a return value to negative one and branches unconditionally to another routine at a fixed offset.
- `read_flags_field_from_helper`: Part of the IFF library: calls one routine and returns the longword at offset eight of the structure it gives back.
- `compute_size_flag_word_2`: Returns a flag word derived from a subroutine's result, adding a bit when a size byte exceeds a limit and skipping that test when the zero flag is set.
- `compute_size_flag_bits`: Builds a flag word from a picture record: one bit is set when the first field is small and the second value is large, and a second bit is set when another value exceeds a limit.
- `load_ilbm_bitmap_header`: Checks the form tag for an ILBM picture and, when the bitmap header matches the expected depth, copies the header fields into a local record and passes them to the decoder.
- `unpack_triplet_bytes_to_words`: Converts consecutive three-byte groups into 16-bit words, placing the first byte in the high bits and the upper nibble of the third byte in the low bits.
- `return_call_result_plus_eight_2`: Calls a subroutine and returns its result with eight added to it.
- `jump_to_find_chunk_by_tag`: Jump stub: passes control straight on to find_list_entry_by_key_2.
- `jump_to_unknown_location`: Jumps to a fixed memory address without any other operations, likely acting as a placeholder or redirect.
- `jump_to_alternate_parse_routine`: Jumps to another fixed memory address, likely serving as an alternate code path for parsing IFF headers.
- `jump_to_free_node_and_return_result`: Jump stub: passes control straight on to close_library_and_free_node.
- `jump_to_release_node_or_mark_pending`: Jump stub: passes control straight on to release_node_or_mark_pending.
- `jump_to_decrement_and_release_resource`: Jump stub: passes control straight on to free_node_when_countdown_ends_3.
- `allocate_task_record_node`: When the lock flag is set and memory is allocated, it stores the current task identifier in the new node, clears its counter and links it into a list.

### unit:u4#packproof-None#unpacked

- `initialize_game`: Allocates memory, initializes data structures, sets up system signals, and opens the Exec library.
- `release_resources_and_reply`: Runs an optional exit handler, closes the library, frees allocated memory, replies to a message, and returns a saved result value.
- `parse_command_line`: Parses a command line string to identify and process specific flags and arguments, handling quoted strings and skipping whitespace, while branching to different subroutines based on detected command switches.
- `load_password_checked_file`: Opens a named file, reads its header, prompts for a password if required, and allocates memory to decrunch the data.
- `set_window_pointer_shape`: Sets the mouse pointer shape on a stored window using intuition.library with predefined pointer parameters.
- `translate_image_load_result`: Runs the image reader and checks its result: a specific failure code prints a bad or non-IFF ILBM file message, and any other non-zero result is returned adjusted by four.
- `shutdown_display_and_console`: Writes its message to the console window, closes the window and screen, frees the allocated memory and closes the libraries, then delays briefly.
- `frag_link_movea_adda_moveq_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 44 to a0, then copies the memory at an offset from a5 to a1, then loads 32 into d0, then copies the memory at an offset from a4 to a6, then calls another routine, then removes the stack frame held in a5, then returns.
- `frag_link_movem_movea_moveq_move_lea_br`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies a1 to a3, then loads 0 into d7, then copies a4 to a0, then copies a0 to d6, then copies a3 to d0, then copies d0 to a4, then loads the address of the memory at an offset from a4 into a3, then jumps to another point in the code.
- `update_ball_positions`: Processes ball position data by reading coordinates from a structure, updating counters, and performing conditional memory operations based on bit flags and boundary checks before returning.
- `update_frame_pointer`: Updates a frame pointer by incrementing a counter, copying data from one location to another, and managing a loop that continues until a comparison condition is met.
- `frag_move_moveq_add_lea_adda_movea_bra`: Short code fragment that copies the memory at a2 to d0, then loads 0 into d5, then copies the memory at an offset from a7 to d5, then copies d5 to d1, then adds d1 to d1, then loads the address of the memory at an offset from a4 into a0, then adds d1 to a0, then copies a0 to a3, then copies d0 to the memory at an offset from a7, then jumps to another point in the code.
- `update_frame_counter`: Updates a frame counter by decrementing it, copying data from one location to another, and managing a loop that continues until the counter reaches zero.
- `register_interrupt_server`: Copies a 32-byte table, initializes an interrupt server structure with handler address, priority, and type, then registers it through exec.library.
- `call_rem_int_server`: Library stub: loads its arguments and the exec library base, calls RemIntServer and returns its result to the caller.
- `show_retry_error_window`: Opens an intuition window for an error prompt with the text 'Error, retry !', sets its titles and draws its border.
- `send_print_request_to_printer`: Opens the printer device through its port, builds an I/O request from the given dimensions and settings, sends it synchronously, then closes the port and device.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `parse_image_header`: Checks for specific magic identifiers in a data block and iterates through a table to update a value at an offset or call a function pointer.
- `unpack_bitplane_rows`: Decodes byte-run compressed bitmap rows into bitplanes using the row size and plane count from the header.
- `frag_tst_bne_subq`: Short code fragment that tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0.
- `frag_move_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a1 to a3, then calls another routine, then restores saved registers from the stack, then returns.
- `process_bit_data`: Processes bit data by performing bit shifts, conditional operations, and copying bytes between memory locations based on calculated offsets.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d5, then copies 16 to the condition codes, then rotates d5 right through the extend flag by 1, then returns.
- `frag_lsr_bne_bsr_rts`: Short code fragment that shifts d5 right by 1, then branches if the last result was not zero, then calls another routine, then returns.
- `process_color_data`: Processes color data by shifting bits, performing conditional operations, and calling other routines based on the results of those operations.
- `frag_moveq_move_beq_ror_add_bra`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then rotates d0 right by d1, then adds d1 to d0, then jumps to another point in the code.
- `frag_moveq_move_beq_rol_add_swap_bra_rt`: Short code fragment that loads 0 into d0, then loads 0 into d1, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then rotates d0 left by 1, then adds d1 to d0, then swaps the halves of d0, then jumps to another point in the code, then returns.
- `frag_move_addq_lsr_subq_eor_dbra_rts`: Short code fragment that copies d2 to the stack, then adds 3 to d1, then shifts d1 right by 2, then subtracts 1 from d1, then copies the memory at a0 to d2, then exclusive-ors d0 into d2, then copies d2 to the memory at a0 (advancing a0), then loops back while counting down d1, then copies the top of the stack to d2, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `free_msgport_signal_and_memory`: Removes the message port from the exec list if its name is set, marks it invalid, frees its signal bit and releases its thirty-four byte memory block.
- `allocate_and_initialize_structure`: The routine allocates memory for a structure, populates its fields with provided arguments and system values, and inserts it into a linked list.
- `free_memory_block_by_size_field`: Marks the structure invalid, sets two longword fields to minus one, then frees the memory block using the word size stored at offset eighteen.
- `set_message_type_and_target`: If a non-zero parameter is provided, it calls another routine via a global table and populates the returned structure with a message type, a zero byte, the original parameter, and a 16-bit value.
