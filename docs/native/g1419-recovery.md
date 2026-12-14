# Game 1419 (strikefleet (1987)(lucasarts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01419). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 91 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 169 raw-word lines |
| Functions named and described | pass, 647 of 647 named (44 author symbols), 647 of 647 described (83 by rule, 43 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 81 of 81 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 19394 of 19424 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 479295 |
| code | 72586 |
| data | 146414 |
| padding | 24137 |
| unused | 178688 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 759 | 2 |
| assign | 2 | 456 | 9 |
| iconx | 12 | 806 | 37 |
| disk-validator | 1 | 386 | 1 |
| ppp.prg | 2 | 2727 | 80 |
| ppq.prg | 2 | 13391 | 446 |
| strikeiv.prg | 2 | 493 | 45 |
| sf.prg | 1 | 396 | 26 |
| Strikefleet (1987)(LucasArts).adf:bootblock | 1 | 10 | 1 |

## Cases handled

- strikefleet (1987)(lucasarts)/Strikefleet (1987)(LucasArts).adf:StrikeFleet/SF_MAP0.LZW: high-entropy data file (7.72 bits/byte), classified as packed data
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 27 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 26 immediate, 1 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longs_then_call`: Copies sixteen longwords from a fixed offset in the base record into the buffer passed in, when one is provided, then calls a second routine.

### assign

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_longwords_then_call`: Copies five consecutive longwords from a source block into a destination buffer when the destination pointer is non-null, decrementing a counter of five until the copy completes.
- `initialize_assignment`: Sets up assignment data by copying values between table entries and performing conditional operations on related structures, including clearing specific memory locations and updating pointers based on calculated offsets.
- `update_assignment_2`: Processes assignment data by copying values between table entries and performing conditional operations on related structures, including clearing fields based on specific conditions.
- `update_assignment`: Updates assignment data based on conditional checks and table lookups, then performs further operations on related structures.
- `update_assignment_data`: Updates assignment data by copying values between table entries and performing conditional operations on related structures, including clearing specific fields and modifying counters based on checks.
- `update_pointer_table`: Updates a pointer table by copying values between entries and clearing specific fields based on conditional checks.
- `allocate_and_store_result`: Calls a dispatch routine with operation code 20, passing fields from offset 32, 4, and 20 of the structure in a1 along with a pointer loaded from offset 192 of a2 into a4, then stores the returned value at offset 8 of that structure.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### iconx

- `run_iconx_program_entry`: Program entry for the iconx command.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking a parameter and a byte in a structure, then proceeds to allocate memory, parse decimal values, and perform various library calls including icon and exec functions.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: Allocates a buffer, walks a linked list of entries, copies entries with name bytes above 31 into the buffer using various helper routines, performs string replacements, and returns a value.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: Returns the number of bytes before the terminating zero in a zero-terminated string.
- `copy_null_terminated_string`: Copies bytes from a source pointer to a destination pointer until a null terminator has been copied.
- `skip_string_then_call`: Advances a pointer to the zero byte that ends a string, then calls a routine with that pointer and the second argument unchanged.
- `parse_signed_decimal`: Parses a signed decimal integer from a zero-terminated string, accepting an optional plus or minus sign and stopping at the first non-digit.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_with_stack_slot`: Calls a routine with the two parameters it receives, plus a pointer to a fixed stack slot.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_raw_format_routine`: Invokes the library's RawDoFmt routine through the global library base and returns.
- `store_byte_at_output_pointer`: Writes the low byte of D0 to the address held in A3.

### disk-validator

- `run_disk_validator_main`: Program entry of the disk-validator tool.

### ppp.prg

- `initialise_system_then_loop`: Program entry for the second loader: stores a plane pointer and a register value in globals, calls setup routines, then loops forever calling two routines.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `init_table_entries_with_delay`: Fills groups of table entries with fixed words, then busy-waits through a nested counting loop.
- `split_base_into_pointers`: Reads a 32-bit base address from a fixed structure and writes its high and low 16-bit halves into several pointer locations.
- `copy_table_and_combine_rows`: Copies 480 longs from one table to another, then runs four groups in which words from three source rows are combined by bitwise operations into a destination row.
- `process_audio_channel_requests`: Checks four per-channel request bits in a state word.
- `start_audio_channel_playback`: Starts playback on a free audio channel by choosing an entry whose state is not six, then storing its sample pointer, length and period fields.
- `process_matching_records`: Walks a table of records, and for each matching entry copies fields into a destination structure, sets status bits, and marks the record as consumed.
- `tiny_ori_ori_ori`: Small routine of 3 instructions that merges 0 into d0, then merges 0 into d0, then merges 0 into d0.
- `open_and_read_file_retrying`: Opens a DOS file, repeating the open until it returns a handle, then repeats the read until it succeeds, then closes the file and the library.
- `close_file_and_library`: Closes the DOS file and the library, then returns the value passed in.
- `open_write_and_close_file`: Opens a DOS file and writes to it when the open succeeds, then closes the file and the library.
- `open_dos_library_base`: Opens dos.library through Exec's OldOpenLibrary and stores the returned base in a global.
- `report_io_error_and_close`: Reads the DOS I/O error code, closes the file and library, and returns a failure value.
- `open_and_examine_file`: Opens a file and examines it, storing part of the examined result when both calls succeed.
- `frag_movem_move_movea_jsr_tst_beq_jmp`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then copies 3960 to d2, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `decode_raw_keyboard_code`: Decodes a raw keyboard code from the keyboard serial register into a character through a key table, ignoring released keys and recording two special codes in a flag.
- `clear_special_key_flag`: Clears the special-key flag when the low seven bits of the key code are 96 or 97.
- `install_hook_and_enable_interrupts`: Opens the graphics library, saves one of its fields and replaces it with a pointer, then writes interrupt control values and a handler address to hardware.
- `restore_dma_and_interrupt_state`: Calls one routine, then writes fixed control values to the DMA and interrupt registers, writes two saved values back, and finally sets interrupt enable bits with a fixed mask.
- `handle_channel_interrupt_queue`: Interrupt handler that acknowledges the first audio channel request.
- `queue_button_event_when_set`: Handles a button-state input passed in a register.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `update_mouse_position_deltas`: Converts the change in the mouse counter into signed deltas and adds them to two position values.
- `update_mouse_position_deltas_entry`: Same mouse delta update as its neighbour, entered with the counter already loaded from the caller.
- `store_mouse_counter_and_clamp`: Stores a new counter value from D0, adds an adjusted delta from D2 to the position with sign correction, clamps the ranges, and updates the second position.
- `update_mouse_port_position`: Reads the mouse port counter in JOY0DAT, computes the change since the last reading, and updates the horizontal and vertical position values with clamping.
- `clamp_mouse_position_values`: Adds a signed delta to a position word, clamps it to a range, raises it to a minimum from a record field, and caps the vertical value at 304.
- `clamp_position_counters`: Clamps the position counters to their fixed ranges, raising one to a table minimum and capping the other, with no other changes.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `forbid_task_switching_passthrough`: Calls Exec's Forbid routine to disable task switching, then returns the register pair unchanged.
- `swap_pointers_then_wait`: Disables one interrupt, swaps two saved longs in a structure, and sets a flag word to one.
- `wait_for_interrupt_then_reenable`: Polls the interrupt request register until bit 5 is set, then writes the value that re-enables that interrupt bit.
- `match_tag_and_decode`: Checks a 16-byte tag in a buffer against a stored pattern.
- `match_tag_decode_alt`: Same tag match and field decoding as its neighbour, writing the decoded values into a different set of globals.
- `match_tag_decode_second`: Same tag match and field decoding as the routine before it, with a separate set of destination globals.
- `match_table_and_decode`: Compares a source string against a table entry byte by byte and, on a full match, decodes several ASCII digit fields into numeric values while storing pointers and clearing two flags before returning.
- `match_tag_and_decode_2`: Compares a 16-byte tag in a buffer against a stored pattern byte by byte, and on a full match decodes several ASCII digit fields into numeric values stored in record fields.
- `dispatch_queued_handler_entry`: When the queued handler index differs from the read index, calls the handler from a 32-entry table and advances the index with wraparound.
- `store_value_in_record_field`: Stores its stacked argument in a fixed field of the record.
- `reset_and_jump_to_restart`: Calls the reset routine and then jumps to a fixed low address, without returning.
- `frag_movea_cmpi_blt_jmp`: Short code fragment that copies a fixed memory address to a6, then compares the memory at an offset from a6 with 36, then branches if the comparison was less, then jumps to another point in the code.
- `frag_lea_jsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine.
- `execute_initialization_sequence`: Executes a sequence of initialization routines including table setup, interrupt handling, and display state management.
- `program_blitter_from_state`: Waits for the blitter to finish, then programs its mask, modulo, pointer, control and size registers from positions in a state record and a table, and starts the operation through the size register.
- `reprogram_blitter_from_saved_pointer`: Waits for the blitter to finish, then reprograms its mask, control, modulo and pointer registers from a saved pointer in the state record, and starts the size register.
- `build_timed_entry_text`: Looks up a table record, derives a timing value by adding fixed increments for each count, copies up to 16 entries into a buffer, writes decimal digits into a text line, and waits before returning.
- `decompress_lzss_stream_2`: Decompresses a stream in the classic LZSS style.
- `update_timed_slot_entries`: Decrements timers on a record and advances or retires entries in a 12-byte-stride list of up to 16 slots, calling routine routines as entries expire.
- `format_three_digit_number_text`: Writes a 16-bit number as three decimal digit characters into a buffer.
- `split_pixels_into_four_arrays`: Looks up each masked value of 20 rows of 16 entries in a table, combines it with a fixed mask, and writes one byte to each of four byte arrays spaced 8000 bytes apart.
- `update_entry_flags_next`: Sets a flag bit on list entries that match a current index and clears it on the others, then selects the next item from a pointer list and updates a row byte from a table.
- `advance_frame_state_machine`: Handles the per-frame state for the active object: counts down several timers, updates the current selection and displayed status, and calls drawing routines when a condition holds.
- `start_text_sequence_entry`: Selects a text sequence by index, records its pointer and start time, then steps through its entries, calling routines for each one until the terminator byte is reached.
- `start_text_sequence_without_flag`: Starts a text sequence by index with the same stepping loop as its neighbour, without the initial position update.
- `add_decimal_digits_to_text`: Adds an eight-digit decimal table to the eight-character text at the pointer, carrying from the least significant digit and rewriting each character.
- `subtract_digit_pattern_from_string`: Subtracts a stored pattern of digits from an eight-character decimal string with borrow, wrapping each digit modulo ten and writing it back as an ASCII digit.
- `subtract_digit_string_with_table`: Same complement and subtract digit routine as its neighbour, reached from another caller.
- `step_timed_sequence_until_end`: Waits for each timer tick in turn and calls two routines per step until the sequence pointer reaches a zero terminator.
- `draw_text_glyphs_into_bitplanes`: Reads the next word of a sequence and, for each character of a string, either blanks eight rows for a space or draws an eight-row glyph into four bitplanes using a lookup table.
- `repeat_call_eleven_times`: Fetches the next word of a stream, saving a pointer when the word is the sentinel, then calls one routine eleven times.
- `repeat_routine_in_three_passes`: Calls one routine seven times per pass across three passes, with no other work.
- `fill_rows_when_state_changes`: When the current and target state values differ, counts the frames spent, calls a routine during the first three frames, and after that fills a 72-row column strip with solid bytes for eight or nine columns.
- `fill_block_with_register_byte`: Fills a block of bytes with the byte passed in a data register, using a table offset selected from the register value and the same stride as its neighbour.
- `initialise_display_state_and_labels`: Initialises display state: sets 594 word pairs to zero and 65535, copies a source table of 4000 words into four arrays spaced 8000 bytes apart, copies 8192 longs back, and sets a few flags and values.
- `pack_four_arrays_into_words`: Copies from four 16-bit arrays spaced 8000 bytes apart into one interleaved table, writing four words per entry for 84 rows of seven entries and advancing the source 20 words per row.
- `unpack_table_into_four_arrays`: Copies from an interleaved table of four words per entry back into four 16-bit arrays spaced 8000 bytes apart, for 84 rows of seven entries.
- `run_display_update_loop`: Initialises display buffers and entry lists from tables, then runs a per-frame loop that updates entries and text fields until its frame counter reaches zero.
- `initialise_display_buffers_and_pattern`: Initialises display state: copies 32 longs and a block of 4000 words into arrays, rearranges byte groups into four pattern arrays, and fills a 256-entry table with complement values.
- `draw_text_glyphs_to_planes`: Draws each character of a null-terminated text as eight rows of glyph bits into four byte arrays, combining the glyph with a masked source word.
- `blend_masked_planes_into_block`: Combines three masked source words into four byte arrays for three groups of eight rows, choosing its masks from a state value.
- `initialise_pattern_table_and_interrupts`: Initialises a pattern table, copies rows of data from four arrays into a working buffer, and sets position and clamp values.
- `read_fire_update_display`: Reads the fire and right-button bits from the CIAA_PRA and POTGOR registers to update a direction value, then updates the displayed position and timers and runs a text update when the state changes.
- `build_sprite_control_pair`: Computes the start and stop control words for a pair of hardware sprite entries from an object's screen X and Y position and the current frame index, then stores them in the sprite buffer.
- `load_object_speed_from_table`: Stores a value taken from a 16-bit lookup table, indexed by a register, into an object field.
- `load_object_offset_from_table`: Stores a value taken from a second 16-bit lookup table, indexed by a register, into an object field.
- `find_object_at_point_animate`: Walks a linked list of nine-word object records to find the first record whose rectangle contains the given point.
- `load_table_entry_into_state`: Looks up an 8-byte entry in a table using a field of its argument, copies the entry's two longs into state fields, and calls one routine.
- `merge_masked_rows_into_arrays`: Loops 16 times over two sets of four arrays spaced 8000 bytes apart.

### ppq.prg

- `copy_startup_block_then_loop`: Copies five longwords from a source block into the low memory area, records two pointer values in globals, and calls four setup routines.
- `init_table_entries_with_delay_2`: Fills six groups of table entries with fixed words, busy-waits through a nested counting loop, and if a flag global is nonzero writes fixed words to several locations and adds a scaled value to two series of table entries.
- `copy_table_row_to_destination`: Copies twelve words from a row of a table into a destination table.
- `split_base_into_pointers_2`: Reads a 32-bit base address and writes its high and low 16-bit halves into several pointer locations.
- `copy_table_and_combine_rows_2`: Copies 768 longs between two arrays, then runs groups of rows that combine four source words by bitwise operations.
- `process_audio_channel_requests_2`: Checks four per-channel request bits in a state word, and for the first channel also requires a signed value to be nonnegative.
- `claim_audio_channel_slot`: Picks an unused channel record from a small array, stores the requested sample's start address and length there, and records the audio enable value.
- `process_matching_records_2`: Walks a table of records, and for each matching entry copies fields into a destination structure, sets status bits, and marks the record as consumed.
- `load_dos_file_into_buffer`: Opens a DOS file and retries the open while it fails, then reads in a loop until the read returns a non-negative count.
- `read_dos_file_with_retries`: Opens a DOS file through the library and retries the open while it fails.
- `write_block_to_dos_file`: Opens a DOS file handle, and if that succeeds writes a block of data to it and returns the count written.
- `open_dos_library_base_2`: Opens the DOS library through the exec library's OldOpenLibrary call and stores the returned library base in a global.
- `report_dos_error_and_close`: Reads the DOS error code, closes the file handle, releases the library base, and returns a failure marker.
- `examine_dos_file_info`: Opens a file, examines it through the DOS library, and stores the returned information word in a global when the examine call succeeds.
- `frag_movem_move_movea_jsr_tst_beq_jmp_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then copies 4368 to d2, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `translate_keyboard_scancode`: Decodes a raw keyboard code read from the keyboard serial register.
- `update_shift_key_state`: Resets the shift-state flag when the low seven bits of the key code are 96 or 97, the two shift key codes, and returns its input unchanged.
- `open_graphics_library`: Opens the graphics.library library, saves its previous interface pointer, and installs a new interface pointer in place of the old one.
- `setup_interrupts`: Copies values between global variables, stores several constants into global variables, and enables interrupts via the interrupt register before returning.
- `verify_longword_table_or_halt`: Compares five longwords of one table against a second block of five longwords.
- `verify_longword_table_or_halt_2`: Compares five longwords of a table against a second block of five longwords and loops forever if any pair differs.
- `service_copper_and_vblank_interrupts`: Handles the copper interrupt by recording a status code and clearing its request.
- `service_vertical_blank_step`: Runs the vertical blank part of the interrupt work when the request bit is set.
- `encode_button_state_for_port`: Combines the fire and side button bits into a status byte and writes it with a position-derived value to a fixed location.
- `update_pointer_position_from_mouse`: Turns the change in a mouse counter since the previous call into a signed step.
- `refresh_pointer_from_mouse_counters`: Takes the change in the mouse counters since the previous call as a signed step.
- `apply_mouse_delta_to_pointer`: Turns the change in the mouse counters since the previous call into a signed step.
- `set_pointer_position_with_delta`: Stores a new horizontal position and adds a vertical delta to the vertical position word.
- `update_pointer_from_joy0_counter`: Reads the mouse counter from the joystick zero data register and computes its signed change against the previously stored value.
- `store_pointer_counter_and_clamp`: Stores a counter value as the new horizontal position word and adds a corrected vertical delta.
- `clamp_stored_values`: Clamps a stored value against lower and upper bounds, then clamps a second stored value against a bound read from memory before returning.
- `wait_for_blitter_done`: Spins in a tight loop until a bit in a global variable clears, polling the hardware status register via a move instruction to wait for the blitter or a related hardware operation to finish.
- `re_enable_task_switching`: Calls the exec Permit routine to re-enable task switching and returns the input registers unchanged.
- `disable_task_switching`: Calls the exec Forbid routine to disable task switching and returns the input registers unchanged.
- `swap_pointers_then_wait_2`: Disables one interrupt, swaps two saved longs in a structure, and sets a flag word to one.
- `wait_for_vblank_then_enable`: Busy-waits until the vertical blank request bit is set, then writes the interrupt enable word with its set bit.
- `parse_ascii_header_fields`: Compares a marker in the data with the buffer and, when it matches, decodes the ASCII decimal digits that follow it into numeric globals.
- `parse_header_timing_fields`: Compares a marker in the data with the buffer and, when it matches, decodes the ASCII decimal digits that follow it into numeric globals, storing a subset of the timing and pointer fields.
- `parse_header_pointer_fields`: Compares a marker in the data with the buffer and, when it matches, decodes the ASCII decimal digits that follow it into numeric globals, storing a subset of the pointer fields.
- `parse_header_numeric_fields`: Compares a marker in the data with the buffer and, when it matches, decodes the ASCII decimal digits that follow it into numeric globals, storing a subset of the numeric fields.
- `match_banner_and_parse_fields`: Checks the buffer for the credit banner text, DIGITAL PERSUASION, and when it matches decodes the numeric fields after it into globals.
- `drain_key_event_ring`: Takes the next code from a 32-entry ring buffer when the read index differs from the write index, then advances the index with wrap-around.
- `advance_index_and_check_code`: Reads an index from a state record, looks up a code in a table, and advances that index with wrap-around inside a thirty-two entry range.
- `store_longword_in_state`: Stores the longword passed on the stack into a fixed field of the state record.
- `reset_and_jump_low_memory`: Calls the reset routine and then transfers control to the low memory address 2, which is the program's fixed restart point.
- `dispatch_exec_or_reset`: Compares a stored count with 35.
- `open_library_then_reset`: Calls a library routine at offset -30, then resets and jumps through a dispatch table entry.
- `reset_and_dispatch_entry`: Calls the reset routine and then jumps through a dispatch table entry located from the program's data.
- `load_plane_addresses_from_view`: Opens the graphics library, reads the first bitmap plane pointer from the view structure, and derives the other plane addresses at 8000-byte spacing.
- `reload_plane_base_addresses`: Opens the graphics library, reads the bitmap pointers from the view structure, and derives the plane base addresses at 8000-byte spacing.
- `reload_plane_offset_table`: Opens the graphics library, reads the bitmap pointers from the view structure, and derives the plane offsets at 8000-byte spacing.
- `reload_plane_pointer_pair`: Opens the graphics library, reads the bitmap pointers from the view structure, and derives a pair of plane addresses at 8000-byte spacing.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 0 into d0, then merges 0 into d0.
- `reload_plane_stride_offsets`: Opens the graphics library, reads the bitmap pointers from the view structure, and derives the plane stride offsets from the 8000-byte plane size.
- `reload_plane_stride_pair`: Opens the graphics library, reads the bitmap pointers from the view structure, and derives a stride pair from the 8000-byte plane size.
- `reload_plane_end_offsets`: Opens the graphics library, reads the bitmap pointers from the view structure, and derives the end offsets of each plane at 8000-byte spacing.
- `open_graphics_library_2`: Opens the graphics library by name through the system open call and closes it again when finished.
- `initialize_state_and_planes`: Sets starting values in the game state and fills several tables with all-ones sentinels.
- `decompress_lzss_stream`: Unpacks an LZSS-style compressed stream.
- `deinterleave_words_into_planes`: Walks a list of table entries, storing a value at each entry's offset, then splits a block of four-word groups so that each group's words are written to four planes spaced 4000 words apart.
- `stub_immediate_return`: Empty routine that returns immediately without any work.
- `copy_memory_blocks`: Copies data between memory blocks in a loop, performing word-wise transfers with clearing operations and conditional addressing.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `copy_word_blocks`: Copies 4000-word blocks from one memory location to another with specific offsets, then copies 8000-long word values using a different loop.
- `copy_text_rows`: Copies text row data between multiple buffers using specific offsets and handles variant sequence building for text rendering.
- `write_byte_fields`: Writes 16-byte fields from a source structure to a destination buffer with byte-level bit manipulation and repeated pattern filling.
- `calculate_pointer_offsets`: Calculates pointer addresses by adding word values from a table to an initial address, storing the results in sequential memory locations.
- `initialize_row_data`: Copies byte data from a source to a row buffer, then initializes multiple rows with specific word patterns and writes fixed values to memory locations.
- `draw_object_list_by_type`: Walks an object list, converting each object's screen coordinates into a cell position.
- `pack_pixels_into_bitplanes`: Converts a run of source bytes into bit values using a lookup table and merges them into four bitplanes spaced 8000 bytes apart.
- `process_rotated_masked_data`: Processes byte data with rotated bit operations, performs lookups in a table, combines results with logical operations, and stores the modified bytes to two destination buffers.
- `process_shifted_masked_data`: Processes byte data with shifted bit operations, performs lookups in a table, combines results with logical operations, and stores the modified bytes to a destination buffer.
- `pack_row_into_bitplanes`: Converts a row of source bytes into bit values using a lookup table and merges them into four bitplanes spaced 8000 bytes apart.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_movem_rts`: Short code fragment that jumps to another point in the code, then restores saved registers from the stack, then jumps to another point in the code, then returns.
- `advance_position_accumulators`: Updates two 32-bit position accumulators by adding a 16-bit delta multiplied by a scale that depends on a mode value, and stores the step constants for that mode.
- `run_frame_sequence_until_limit`: Runs a per-frame loop of several update and draw calls, marking the state record as active.
- `run_state_update_sequence_2`: Returns early when a decremented state counter is negative, otherwise invokes another routine several times while clearing and setting state flags and copying a value between two state fields before resetting the counter.
- `run_fixed_step_sequence`: Runs the same fixed helper sequence as its neighbour without a counter check: it sets and clears two flags around the calls and then zeroes the pending counter.
- `record_cell_if_in_window`: Checks whether a record's position lies inside a rectangular window.
- `run_frame_state_machine`: Runs the frame state machine: it processes pending request flags in turn and updates the scroll and position state.
- `copy_object_and_wrap_position`: Copies position and display fields from one object record to another and clears a flag.
- `adjust_record_coordinates_modulo`: Adjusts the x and y coordinates of a record by subtracting the difference between each coordinate's remainder modulo 375 and a supplied offset.
- `clear_text_panel_spaces`: Fills three rows of a character buffer with space characters at fixed strides, then clears a short run in the following row.
- `compose_hud_status_text`: Builds a status text line in a buffer by copying name strings with a colon separator, then appending the literals Kts and a slash.
- `store_selector_and_result`: Stores a 16-bit selector into one state field.
- `scan_records_from_index`: Points a state record at the entry for a given index, sets fixed mode and flag values, then repeatedly calls a helper and advances through records until a terminating flag is found.
- `update_selector_history`: Stores a new selector value.
- `scan_records_with_mode_three`: Performs the same record scan as its neighbour but with a mode value of 3 and a different flag word, advancing through records until a terminating flag is found.
- `tiny_moveq_moveq`: Small routine of 2 instructions that loads 0 into d5, then loads 4 into d7.
- `tick_counter_fixed_passes`: Runs a counted loop in which each pass calls two helpers and advances a 16-bit counter, clamped at 4 and masked to keep its sign bit clear.
- `forward_single_call`: Calls a single routine and returns, with no other work.
- `store_byte_in_indexed_table`: Stores the low byte of an input value into a table entry chosen by doubling the value and offsetting it from a base table.
- `compose_status_name_line`: Fills two text rows with spaces and an attribute byte, then copies name strings from the object's string table into them.
- `write_three_digit_decimal`: Writes a 16-bit value into three character cells as decimal digits, hundreds first.
- `format_three_digits_zero_padded`: Writes an input number as three zero-padded ASCII digits.
- `format_two_digit_zero_padded`: Writes an input number as two zero-padded ASCII digits.
- `write_four_digit_decimal`: Writes a 16-bit value as four decimal digit characters, thousands first.
- `copy_planes_and_init_grid`: Copies four 4000-word planes back into a single block, sets default state values, and builds a grid table of 33 by 7 sequential values with a row step of 320.
- `build_spread_and_gray_tables`: Fills a 256-entry table with bit-spread words built from each byte value, and a 512-entry table with Gray-code words.
- `clear_text_block_with_spaces`: Fills a block of longwords with the space pattern, using 64 entries or 51 depending on a mode flag.
- `fill_text_rows_with_spaces`: Fills a block of text cells with space characters, using 63 or 50 entries depending on a flag.
- `draw_text_list_entries`: Walks a list of entries, each holding a colour byte, a row and column pair and a zero-terminated string.
- `render_text_cells_four_passes`: Runs four passes over a grid of text cells, drawing each cell's glyph into four bitplanes with a colour mask chosen by the pass number.
- `init_timer_pointers_and_accumulate`: Sets two buffer pointers in the state record, then resets the timer accumulators and limits when the mode is zero.
- `draw_text_string_glyphs`: Draws a zero-terminated string into the bitplanes one character at a time.
- `spin_wait_on_counter_offset`: Busy-loops while the sum of the input and the stored counter differs from the stored counter, so it returns only when the input is zero.
- `draw_text_rows_to_planes`: Optionally stores a position pair and calls a routine, then renders each character of a text list into the four bitplanes using the font.
- `reset_plane_state_and_copy`: Copies a 32-entry block and a block of about 1840 words of four-plane data, clears a 160-entry region with plane sentinels, and sets default counter constants.
- `render_indexed_text_string`: Looks up a text string in a table using a row index from the state record, then renders each character into the four bitplanes from the font.
- `run_object_update_frame_loop`: Runs a loop that records the frame counter, copies the pending state into the object's fields and calls a set of update routines on each pass.
- `blit_object_into_planes`: Blits an object's image into four bitplanes, combining masked source words with the destination planes over several rows.
- `overlay_masked_plane_block`: Overlays a block of seven rows by ten words of four-plane data onto a destination.
- `draw_inverse_text_glyphs`: Draws a zero-terminated string into the bitplanes like the plain glyph routine, but combines each glyph with the colour table in a complementary way so characters blend with the existing plane contents.
- `blit_masked_tile_block`: Copies an 8-by-8 block of four-plane tile data from a source map into the bitplanes at a computed position.
- `update_object_draw_list`: Walks the object list and computes a scaled size for each object, clamped to a minimum of 1.
- `draw_sprite_record_chain`: Walks a chain of sprite records, calling a draw helper for each one and updating a per-record link value.
- `clip_sprite_to_window`: Tests a sprite's column and row against a window of 40 columns by 240 rows.
- `sort_projected_sprites_by_depth`: Projects object records to screen values as its neighbour does, then runs swap-based passes that reorder the linked entries by a depth field.
- `apply_fractional_offset`: When a byte field is set, computes a fraction of a 16-bit value scaled by 64 minus that byte, stores the fraction, and subtracts it from a companion field.
- `update_sprite_geometry_from_table`: Recomputes a sprite record's size, position and step values from a table entry indexed by a stored byte, scaling by a divisor.
- `update_sprite_by_mode_table`: Recomputes sprite size, position and step values from a mode-indexed table for records with a visible flag.
- `update_sprite_from_fixed_table`: For records with a specific flag, recomputes size, position and step values from fixed offset tables indexed by a stored mode value, scaled by a divisor.
- `render_sprite_chain_queue`: Walks the sprite chain, drawing records whose position falls below a threshold through a helper, then waits until a pending counter reaches zero before returning.
- `clip_sprite_to_screen_area`: Tests a sprite against a 102-by-320 area.
- `advance_angle_timer_table`: Counts down a short timer and, when it expires, loads the next entry from a table.
- `clear_rectangle_in_planes`: Clears a rectangle in the bitplanes by writing zero to three planes and all-ones to the fourth.
- `run_routine_with_flag_once`: Sets the state record's flags, calls a routine once and marks a byte in the state record before returning.
- `draw_status_panel_planes`: Draws a fixed-layout panel into the four bitplanes.
- `walk_entry_list_and_mark`: Walks a list of entries from the state record and skips entries that do not match the current position.
- `test_tile_within_bounds`: Checks an offset pair against bounds that depend on the row, then computes a tile index and reads its entry from the map table.
- `frag_move_bra`: Short code fragment that copies 8 to d0, then copies 29784 to d1, then copies 65528 to d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 8 to d0, then copies 29784 to d1, then copies 65528 to d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 6 to d0, then copies 29792 to d1, then copies 65530 to d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 8 to d0, then copies 29798 to d1, then copies 65528 to d2, then jumps to another point in the code.
- `setup_blitter_masked_copy`: Writes a sequence of blitter-related words into the state record, then calls a wait routine and writes the DMA enable word.
- `setup_blitter_row_copy`: Writes a sequence of blitter-related words into the state record, then calls a wait routine and writes the DMA enable word.
- `setup_blitter_masked_copy_2`: Programs the blitter for the same four-plane block copy as its neighbour, with a different row size and mask values, and waits for the operation to finish through a flag-wait helper.
- `frag_move_bra_5`: Short code fragment that copies 4 to d0, then copies 29818 to d1, then copies 65532 to d2, then jumps to another point in the code.
- `configure_blitter_operations`: Sets up blitter registers for multiple operations by calculating parameters from input values, configuring hardware registers, and waiting for completion before repeating.
- `setup_blitter_multi_pass_copy`: Programs the blitter registers in three passes over the planes, then issues one more pass with a different control word and a size of 256.
- `reset_blitter_state_and_wait`: Clears two state fields, writes the interrupt mask value and calls two routines to wait for the blitter.
- `increment_state_counter`: Adds one to a 16-bit counter in the state record and returns the input registers unchanged.
- `poll_input_and_update_state`: Reads the fire button and the right and middle button inputs and records their state in the state record.
- `update_sprite_state_per_frame`: Records the current animation value and clears a pending state marker when it is set.
- `update_sprite_state_on_zero`: When the zero flag is set, it marks a pending clear or processes the object's table entry.
- `update_sprite_state_negative`: Stores the state value.
- `process_sprite_entry_when_clear`: When the flag is clear, processes the object's table entry by calling routines and comparing a scaled value with the stored limit before updating the state.
- `assign_free_sprite_slots`: Sets the slot counter and walks seven sprite slot entries.
- `compute_object_screen_position`: Derives screen X and Y values for an object by scaling a table entry with a shifted value.
- `claim_free_position_record`: Scans records of seven words until it finds one that is free, marked by the value -1.
- `store_object_screen_size`: Stores the object's scaled screen X with an offset of 80 and its Y with a lower clamp of 0 in the state record.
- `store_scaled_screen_position`: Stores the scaled screen X with an offset of 80 and the Y with a lower clamp of 0 and an offset of 3.
- `write_sprite_control_words`: Writes two input words into a sprite control buffer, choosing the second buffer when the flag is set.
- `select_and_run_wait_routine`: Selects a wait routine based on the state flags, calls it, and clears the state field.
- `advance_sprite_state_machine`: Advances a sprite state machine: the state value selects a branch that updates position fields and calls helper routines.
- `find_rect_containing_point`: Scans a list of rectangle records for the first one whose bounds contain the input X and Y, and stops at that match.
- `test_object_rect_hit`: When the state is 4 and the object is above the limit of 176, tests whether its rectangle overlaps a fixed hit area.
- `dispatch_handler_by_index`: Clears the handler field and calls a routine chosen from a jump table by the input index.
- `draw_sprite_frame_from_state`: Draws the current sprite frame when the sprite is active, choosing its source buffer and draw mode from the state record.
- `jump_to_step_cycle_index_for_label`: Jump stub: passes control straight on to step_cycle_index_for_label.
- `jump_to_toggle_flag_and_draw_entry`: Jump stub: passes control straight on to toggle_flag_and_draw_entry.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `run_state_handlers_by_index`: Calls the handler selected by the sprite state from a jump table, running it twice when the state is 5 or higher.
- `run_state_handler_hit_test`: Calls the handler selected by the state from a jump table.
- `advance_state_or_reset`: Resets the state to zero when the input is 8, otherwise advances it by one.
- `increment_sprite_state_and_store`: Advances the sprite state by one, clears a flag and records the input parameters in the state record.
- `test_rect_and_set_state`: When the object is above the limit of 176, tests its rectangle against a hit area.
- `set_hit_state_from_rect`: Tests the object's rectangle against a fixed hit area.
- `mark_flag_and_advance_state`: Sets a flag to one, advances the state by one, clears a flag and records the input parameters in the state record.
- `test_rect_and_set_hit`: Tests the object's rectangle against a fixed hit area, and on overlap records the hit values in the state record.
- `find_entry_containing_rect`: Scans table entries and returns the first one whose bounds contain the input rectangle.
- `store_pointer_value_and_advance`: Copies a word from the input pointer into the state record, sets a flag and advances the state by one.
- `copy_plane_block_to_buffer`: Copies an eight-row block of four-plane words from one buffer into a second buffer, 40 bytes per row, with plane spacing of 2000 words, after a helper call.
- `dispatch_index_with_zero_check`: Returns when the input is zero.
- `dispatch_table_with_special_index`: Calls a routine from a jump table, using a separate table entry when the input is 12 or 24.
- `call_fixed_table_slot`: Calls the routine at a fixed slot in a jump table and returns.
- `call_table_entry_by_index`: Calls the routine at the jump table offset given by the input value and returns.
- `call_slot_from_state_table`: Calls a routine from a jump table selected by a field in the state record.
- `call_handler_from_pending_entry`: Calls a handler taken from the pending entry, passing that entry's offset added to a base value.
- `draw_sprite_frame_by_mode`: Draws the sprite frame for the current mode, updating the frame buffer pointers and selecting the source frame from the record.
- `copy_name_until_colon`: Copies characters from an input string into a buffer until a colon or the length limit is reached.
- `step_cycle_index_with_wrap`: When the object is active, adds the step value to a cycling index that wraps to zero above four.
- `adjust_cycling_index_and_shift_table`: Adjusts a cycling index that wraps between zero and four based on a signed value, then, when a flag is negative, sets up a block of data and walks a list comparing values until a terminator is found.
- `toggle_flag_and_store`: When the object is active, toggles a flag byte in the object record.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `repeat_call_twenty_then_finish`: Clears the active flag and calls a routine twenty times.
- `call_three_routines_return`: Calls three routines in sequence and returns the input value unchanged.
- `call_two_routines_return`: Calls two routines in sequence and returns the input value unchanged.
- `call_routine_then_return`: Calls one routine and returns the input value unchanged.
- `return_routine_result`: Invokes another routine and then returns the value that routine placed in its result location without modifying it.
- `forward_helper_call_2`: Invokes another routine and returns the value that routine placed in its result location without modifying it.
- `forward_helper_call`: It invokes another routine and then returns the value that routine placed in its result location without modifying it.
- `call_routine_keeping_registers`: Calls one routine and returns the D0 and D1 register values unchanged.
- `swap_state_word_around_call`: Saves the state longword, replaces it with the value from the second input register for one call, then restores the saved value.
- `dispatch_jump_table_by_register`: Calls a routine from a jump table selected by the scaled value in the index register.
- `toggle_flag_and_draw_entry`: When the object is active, toggles a flag byte in the object record.
- `select_label_string_by_flag`: Looks up a label string from a table based on an object flag, then copies it into the output buffer character by character.
- `measure_and_copy_label_text`: Measures a zero-terminated string from a fixed table, then copies its characters into the output buffer from the end backwards.
- `copy_reversed_string_suffix`: Skips leading spaces in a string and measures the remainder.
- `copy_label_glyphs_reversed`: Measures a zero-terminated string and writes its characters from the end backwards.
- `step_cycle_index_for_label`: When the object is active, updates a cycling index that wraps to zero above four and stores it in the object record.
- `format_stop_status_text`: Chooses between the STOP label and a numeric status text based on a mode byte, then copies the selected text into the output buffer.
- `format_full_or_marker_text`: Selects the FULL label when the input is 4.
- `write_marker_then_label`: Writes two marker characters and a terminator to the output buffer, then copies the object's label text into it from the end backwards.
- `frag_tst_beq_move_bmi_lsl_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then tests the memory at an offset from a5, then branches if the last result was negative, then copies 2 to d2, then shifts d0 left by 1, then jumps to another point in the code.
- `initialize_ship_data`: Initializes ship-related data by setting a calculated value into a global structure, then performs a series of operations involving character rendering and bit manipulation using data from multiple tables and buffers.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_bchg_jsr_bne_lea_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then flips bit 0 of the memory at an offset from a2, then calls another routine, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `test_and_clear_flag`: Tests a word value at offset 1088 of a5, branches if zero to offset 3404, otherwise toggles a bit in a byte at offset 75 of a2 and tests it again, branching to offset 2124 if still zero.
- `frag_tst_bmi_move_andi_beq_clr_bra`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was negative, then copies the memory at an offset from a2 to d7, then masks d7 with 1024, then branches if the last result was zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `initialize_and_process`: Initializes a global variable to -1, checks a condition, and if true, processes data through a loop using bitwise operations on memory locations.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `update_game_state`: Updates a game state variable based on conditions involving global flags and counters, then performs a conditional operation using a lookup table before returning.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_beq_rts`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_move_bra_6`: Short code fragment that copies 1 to d0, then jumps to another point in the code.
- `update_object_state_2`: Updates object state fields based on conditions checked at specific offsets, then performs a lookup and stores results into another structure's fields.
- `frag_jsr_tst_bne_lea_bra`: Short code fragment that calls copy_label_glyphs_offsets, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_move_tst_beq_cmp_bne_bra`: Short code fragment that copies the memory at a2 to d0, then tests the memory at an offset from a5, then branches if the last result was zero, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_tst_bmi_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was negative, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_beq_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then compares d2 with the memory at a2, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a5, then copies d2 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_lea_move_jsr_cmp_bne_addq_br`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a6 into a0, then copies 50 to d0, then calls another routine, then restores saved registers from the stack, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then adds 4 to d1, then jumps to another point in the code.
- `update_state_and_process`: Updates a state byte and processes a data structure based on conditions, then calls another routine with specific parameters.
- `frag_jsr_tst_bne_lea_bra_2`: Short code fragment that calls copy_label_glyphs_offsets, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_tst_beq_move_andi_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then masks d0 with 1024, then branches if the last result was zero, then copies 11999 to the memory at an offset from a2, then jumps to another point in the code.
- `initialize_object`: Initializes object state fields with default values and processes the object, then updates several state fields based on a table reference.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `initialize_object_state`: Initializes object state fields with default values and calls another routine to process the object, then updates several state fields based on the processed data.
- `frag_movea_cmpi_bcs_bra`: Short code fragment that copies the memory at an offset from a5 to a2, then compares the memory at a2 with 9600, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_move_cmpi_bne_bra`: Short code fragment that copies 1024 to the memory at an offset from a2, then copies the memory at a0 to the memory at an offset from a2, then compares d0 with 0, then branches if the last result was not zero, then copies 26 to d0, then jumps to another point in the code.
- `initialize_projectile`: Copies data from one structure to another, including position, velocity, and status information, then performs calculations involving global lookup tables to update coordinates.
- `frag_lea_move_jsr_movem_ext_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies 50 to d0, then calls another routine, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_lea_move_jsr_movem_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies 50 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `check_target_flag`: Tests a global variable at offset 448 of a5, and if zero, branches to another routine.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies 40 to d0, then calls another routine, then returns.
- `format_signed_value_text`: Formats an input value as text, writing a dash for zero and otherwise converting the absolute value with a terminator.
- `copy_label_glyphs_terminated`: Writes a terminator, measures the label string, then writes its glyph offsets into the output buffer from the end backwards.
- `format_offset_value_text`: When the object is active it calls a routine first.
- `frag_tst_beq_movem_move_jsr_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 1 to d0, then copies 6272 to d1, then copies 80 to d2, then calls another routine, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `format_offset_value_with_flag`: When the object is active and its two state values differ, it calls a routine first.
- `format_offset_value_reset`: Clears the state flag, then formats the absolute value of the object's offset field as text, writing a dash when the value is zero.
- `render_signed_number_to_bitmap`: Converts a signed integer into its decimal text representation, writing a dash when the value is zero and otherwise encoding the absolute value digit by digit.
- `frag_tst_beq_movem_move_jsr_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 2 to d0, then copies 6272 to d1, then copies 82 to d2, then calls another routine, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `frag_tst_beq_movem_move_jsr_bra_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 3 to d0, then copies 256 to d1, then copies 88 to d2, then calls another routine, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `frag_tst_beq_movem_move_jsr_bra_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 5 to d0, then copies 96 to d1, then copies 94 to d2, then calls another routine, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `process_table_entries_until_end`: Walks table entries by an offset, copying fields from each entry into the state until an end marker.
- `xor_pixel_bits_into_plane`: Updates a plane byte by OR-ing and XOR-ing bit patterns computed from the input offset.
- `write_bitplane_words_with_clip`: Writes a set of longword and byte updates into the bitplane rows at offsets from the input value.
- `format_decimal_up_to_three`: Writes an input value as decimal digits with leading zeros suppressed.
- `format_one_or_two_digits`: Writes an input value as decimal digits, using two digits when the value is above nine.
- `copy_label_glyphs_offsets`: Measures a string and writes its glyph offsets into the output buffer from the end backwards.
- `sum_label_glyph_offsets`: Writes the glyph offsets of a string into the buffer from the end backwards while accumulating a running total of their values.
- `shift_glyph_rows_into_planes`: Walks a null-terminated list of glyph pointers and shifts each glyph's bytes into the bitplane rows by the computed bit offset.
- `unpack_three_plane_rows`: Reads pixel bytes from a source stream and a zero-terminated list of row counts, then writes each byte into three bitplane areas combined with OR, OR and XOR. It is a row-by-row bitplane unpacker.
- `stub_return_only`: This entry contains only a return and does nothing.
- `update_visible_terrain_grid`: Compares the viewer's current cell with the cached one.
- `compute_scaled_table_entries`: Computes a scaled offset from a table using fixed-point division, then reads two lookup values and fills a 16-entry table with the scaled results.
- `compute_triangle_edge_shading`: Computes screen-space offsets for a triangle vertex, then scales those offsets by per-edge brightness values to fill a small lookup table.
- `read_terrain_bits_into_grid`: Performs the same cell check and projection setup as its neighbouring grid routines, then reads one bit from each of three bitplanes per cell and stores a 0 or 100 value for it.
- `compute_grid_cell_screen_values`: Projects a 15 by 15 grid of cells to screen values using cached per-cell values and lookup tables, clamping the results to a fixed range and marking cells outside it as hidden.
- `fill_handler_grid_with_checks`: Fills a fifteen-by-fifteen grid of cell entries with per-cell screen values, computing a slope and offset for each cell and storing a handler pointer, or marking the cell invalid when the values are out of range.
- `draw_column_fill_lines`: Draws vertical fill lines into the planes for each column that has a valid start, writing a fill value upward with a 40-byte stride, and returns a short result.
- `mark_visible_edges`: Walks an edge list of three endpoint pairs and marks a slot as visible when the endpoints fall inside the clip area.
- `order_pair_and_test_flags`: Orders two coordinate values, then checks flag table entries at both ends to decide whether the edge is visible, returning a 32-bit value.
- `clip_edge_to_window`: Clips a line edge against a window by computing the intercept from halved deltas and storing the clipped endpoints.
- `order_pair_and_call_helper`: Orders two 16-bit values so the smaller comes first, then calls a helper and returns both values packed into one result.
- `build_row_offset_table`: Builds a table of 200 screen-row byte offsets in steps of 40 bytes, clears the work arrays and a list of records, then disables and re-enables the vertical blank interrupt through the interrupt enable register.
- `poll_buttons_and_advance_frame`: Advances the frame counter, reads the fire and right buttons from the controller port registers into a button-state word, and steps a phase counter when that state changes.
- `advance_frame_and_test_overlap`: Steps the frame state and places two sprite entries as in the neighbouring routine.
- `finish_frame_after_table_store`: Stores a value from a lookup table into the object record and negates the stored value for one table index.
- `store_entry_and_close_frame`: Stores a lookup-table value into the object record and negates it for one table index.
- `find_overlap_record_and_step`: Walks a list of records until it finds one whose box covers the given point, then updates that record's phase and value from a lookup table.
- `update_state_table_entry`: Looks up an entry in a state table using a 16-bit index, updates its fields through helper calls, and returns.
- `load_table_pair_into_state`: Loads a pair of 32-bit values from a table entry chosen by an index into fixed state fields, then calls a helper.
- `copy_word_block_between_pointers`: Copies a block of 32-bit words between buffers selected by pointers.
- `load_object_sprite_entries`: Reads an object's setup block and copies its position and attribute fields into the object record.
- `copy_sprite_frames`: Copies a block of sprite data into a per-object table, computing per-frame positions from a base coordinate and scaling factors, then applies the current frame selection.
- `copy_and_adjust_record`: Copies a block of fields from a source record into a destination record, adjusting two coordinate values by offsets scaled by 2000.
- `duplicate_records_from_block`: Copies a block of fields from one record into a series of fresh records, computing derived values from a table and clearing the rest of each copy.
- `set_empty_fields_to_value`: Walks sixteen 96-byte records and writes a supplied value into the field at offset 8 of each record whose field is still zero.
- `search_flagged_record_list`: Walks a list of records linked by relative offsets, testing each record's mask word against the search masks and the flag word.
- `search_record_list_by_mask`: Walks a list of records linked by two-byte relative offsets and tests each record's mask word against the search masks.
- `search_record_list_by_mask_2`: Walks a list of records linked by four-byte relative offsets and tests each record's mask word against the search masks.
- `setup_blitter_copy_registers`: Writes mask words, a control word, and address and modulo values to the blitter registers from state fields, then calls a helper.
- `setup_blitter_source_registers`: Writes mask words, control words, and source address and modulo registers for the blitter from state values, then returns.
- `emit_sprite_strip_entries`: Checks that an x position lies in the visible range, derives a control word and column selection from it, then writes sprite-style control words for a vertical strip into a list held by the object.
- `emit_character_table_entry`: Clamps a column index to a valid range, computes its screen position and width, then writes a series of character-drawing parameters into a per-character table for a fixed number of rows.
- `build_sprite_strip_descriptors`: Clamps a vertical position into a valid range, then fills a loop with sprite-strip descriptors that reference screen memory and a per-row lookup table.
- `emit_clamped_sprite_strip`: Clamps a vertical coordinate into a valid range, then indexes a lookup table to compute a destination pointer and a row offset.
- `fill_blit_descriptor_tables`: Clamps a vertical coordinate into range and derives a base pointer from it, then fills a block of per-entry descriptor tables with pointer, offset, size and flag fields, looping three times.
- `setup_blitter_column_copy`: Programs the blitter registers for copying one column of tiles, setting mask words, modulo, address and control values.
- `setup_blitter_four_pass_fill`: Runs a four-pass loop that writes constant values and all-ones masks into a table, calling helpers between passes, after setting a base pointer from the state.
- `write_offset_plane_blit_entries`: Chooses a row from an object value, defaulting it when negative, and sets the start address and a constant.
- `fill_blit_descriptor_tables_2`: Initializes blit descriptor fields with fixed mask, pointer and control values, then loops three times filling per-entry descriptor tables with bitplane blit data while advancing the destination pointer.
- `write_pair_plane_blit_entries`: Writes one entry at a fixed start position, then writes three full-mask plane entries at a second position computed from the object's offset.
- `write_height_plane_blit_entries`: Derives two start positions from an object field, writes one entry at the first, then writes three full-mask plane entries at the second.
- `write_three_plane_blit_entries_2`: Runs three times, each time writing a full-mask copy entry for one bitplane: masks, minterm control, source and destination pointers taken from the caller and the object, and a row word.
- `write_offset_indexed_plane_bytes`: Walks rows and columns over a table of offsets, writing a computed byte into each of several plane buffers at the offset the table gives.
- `stub_empty_decompile_body`: The decompiler produced only an empty body for this 324-instruction routine, so no behaviour can be recovered from the pseudo-code.
- `refresh_plane_buffers_with_mask`: Copies four bitplane rows from the object into working buffers, fills the edge rows with solid words and inverted mask words, then swaps two buffer pointers in the object.
- `swap_buffers_and_wait_flag`: Swaps the two buffer pointers held in the object, sets a ready flag, waits until a hardware status bit becomes set, and then re-enables that interrupt bit.
- `copy_planes_back_to_buffer`: Copies 1280 longwords from four separate plane buffers back into the interleaved destination image.
- `fill_checkerboard_mask_rows`: Clears a block of ten longwords in the state block, stores a value looked up from a table, and fills a region of rows with alternating checkerboard words.
- `compute_clipped_viewport_bounds`: Chooses one of two layout presets from a mode flag, then clamps the stored x and y position into the range allowed by that preset.
- `update_object_list_offsets`: Resets two list-head fields, then walks a linked list of object records in two passes.
- `turn_angle_toward_target`: Turns a record's current angle toward a target angle by a speed-limited step, taking the shorter path and wrapping at a full 360-degree circle.
- `advance_subpixel_position_by_table`: Multiplies a signed table value by a scale factor for each axis, adds the integer part to the record's position and stores the masked remainder as a sub-pixel byte.
- `compute_cordic_angle_from_deltas`: Runs a sixteen-step CORDIC-style iteration on the difference between the input point and the record's position, using step constants from a global table.
- `accumulate_scaled_differences`: Computes the signed differences between two coordinate pairs and takes their absolute values while recording sign flags.
- `compute_angle_to_target_vector`: Works out the angle from a record's position to a target point with an iterative shift-and-add approximation, applying quadrant correction from sign flags, then combines the results with fixed-point scaling constants.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (andi.b, movea.l, or.b) and then falls through into the code that follows, with no return of its own.
- `render_masked_spans_to_planes`: For each row, walks a list of horizontal spans and ORs table-driven mask bits into accumulators, then writes three bitplane words per column.
- `render_spans_to_four_planes`: For each row, walks a list of spans, builds four plane accumulators from table masks, and writes each finished byte into four bitplanes.
- `build_edge_span_table`: Builds a per-row table of span entries for a line between two points, stepping with a fixed-point accumulator in the style of a digital differential analyser.
- `update_target_index_state`: Returns the current target index with a status code.
- `reset_target_index_state`: Clears the stored state words, then returns the current target index with a status code by following the same checks as its sibling routine.
- `read_target_index_status`: Returns the input value when a block flag or stored state is set.
- `read_target_status_direct`: Reads the status of the current target without the block-flag check, returning zero for an empty target and otherwise deriving a code from the record's type and the global state tables.
- `walk_target_state_table`: Looks up the target's kind from its record and walks the matching table of entries, copying each entry's values into the global control words until a sentinel is reached.
- `stub_return_only_2`: Contains only a return and does nothing, so it is an empty stub called by one unnamed routine.
- `begin_target_transition_state`: When the target is valid and no transition is active, it searches a small table for the first entry not equal to six, copies that entry to a control word, and marks a transition as started.
- `begin_target_transition_indexed`: Uses the table entry selected by the index passed in, and otherwise follows its sibling: when a transition is due and not already active, it copies the first table entry not equal to six and marks the transition as started.
- `stub_return_only_3`: Contains only a return and does nothing, so it is an empty stub called by two unnamed routines.
- `reset_transition_phase`: Clears the transition phase word in the object and returns.
- `enqueue_transfer_record`: Stores the next input item into a free entry of a table of up to 32 twelve-byte records and gives it the next sequence number.
- `run_transfer_state_machine`: Advances a three-stage transfer state machine.
- `draw_text_string_to_planes`: Draws a zero-terminated string into the four bitplanes, one eight-row glyph per character.
- `format_number_as_decimal_digits`: Converts a value into decimal digits by repeated subtraction of powers of ten taken from a table, writing ASCII digits into a buffer and a minus sign for negative entries.
- `format_number_digits_scroll_text`: Converts each value in a list of signed numbers into a single decimal digit, writing the digit characters into a buffer and storing the remainder of each division.
- `draw_text_string_to_planes_2`: Draws a zero-terminated string into the four bitplanes, one eight-row glyph per character.
- `tick_countdown_and_spawn_record`: Lowers a countdown by a power-of-two step, and when it drops below a threshold it resets the threshold and starts a new record at the object's base.
- `decrement_and_reload_state`: Decrements a countdown field by one unit and clamps it at zero when it goes negative.
- `advance_record_chain_until_clear`: Negates the entry before the current position in a list of eight values, then advances through a linked chain of records until one has its end flag clear.
- `decrement_and_reload_state_2`: Decrements a countdown field by one unit and clamps it at zero when it goes negative, then walks a chain of records until finding a clear slot, storing the passed parameters there.
- `restore_record_state_words`: Stores three parameter words and one stacked value back into the object's state fields at fixed offsets and then returns.
- `stub_empty_decompile_body_2`: The decompiler produced only an empty body for this routine, so no behaviour can be recovered from the pseudo-code.
- `copy_twelve_bytes`: Copies twelve bytes from a source table into a destination table, advancing both pointers by one byte per iteration until every byte is transferred.
- `build_eight_variant_sequence_tables`: Copies 25 two-word entries from a staging table into a buffer, then builds eight variants of that buffer by selecting each source value or a transformed value depending on the variant index.
- `copy_background_image_to_planes`: When the setup flag is set and the state word is clear, copies a four-plane background image from the object's image buffer into the bitplanes.
- `add_decimal_digits_to_text_2`: Adds an eight-digit decimal table to the eight-character text at the pointer, carrying from the least significant digit and rewriting each character.
- `subtract_decimal_digits_from_text`: Subtracts an eight-digit decimal table from the eight-character text in place, carrying a borrow into the next digit.
- `unpack_picture_to_four_planes`: Expands packed picture bytes into four bitplanes row by row, handling odd-byte alignment and an optional inverted, scrambled mode.
- `wait_for_fire_button_cycle`: Polls the fire-button and second-button bits in the hardware input registers until the fire bit reads pressed with the second button set.
- `update_hit_flags_in_slice`: Advances a frame counter and walks the object list in time slices, selecting records by a phase value.
- `select_record_and_fill_buffer`: Marks the record as selected when it is the current one, copies its identifier and fills a 180-byte buffer with ones.
- `insert_record_into_sorted_list`: When a record is at the end of its list, saves the list state and finds the sorted position for its key.
- `search_list_for_matching_record`: Searches the record list for the current selection key by stepping through records with their offset field.
- `draw_marker_rows_with_blitter`: Chooses a horizontal offset from a table using the record's count value, then writes blitter-style register values for three rows of masked copies at that position.
- `find_record_in_proximity_box`: Returns the record's flags if it is already finished or selected.
- `reselect_finished_record`: When the record is marked finished, runs one step of the list scan in a specific mode.
- `animate_marker_entries_in_planes`: Runs a short countdown for the current selection, and while it is active it updates a table of up to eight three-byte marker entries.
- `spawn_pending_records_from_list`: Walks up to eight pending entries and marks each one as used.
- `update_nearby_object_damage`: Walks the object list and, for each record within 64 units of the current target, reduces its energy value and bumps its hit counters.
- `advance_object_state_timers`: Walks the object list and advances each record's timer and state byte through a set of thresholds.
- `clear_matched_pending_ids`: Compares the input identifier with two pending identifiers.
- `call_five_routines_in_order`: Calls five unnamed routines in sequence and returns, with no logic of its own.
- `repeat_call_until_zero`: Calls an unnamed routine and, while it returns a non-zero value, calls a second unnamed routine and repeats.
- `scan_region_list_for_point`: Walks a list of region entries until a terminator, testing each entry's flags.
- `advance_pseudo_random_seed`: Multiplies a 16-bit seed by 125 and reduces it modulo 65521, then stores the new seed.
- `append_region_entry_from_points`: Marks the source entry as used, then walks a list of point deltas, accumulating coordinates.
- `terminate_region_entry_list`: Writes a sentinel value into the next entry and moves the free-list pointer on by one 64-byte entry.
- `init_record_from_table_entry`: Stores a new record pointer, then fills the record from a type table: it copies the table's image and attribute words and a block of eight words from the entry's data.
- `init_record_defaults_and_flags`: Copies the entry's position and attribute words into the record, then sets default timer, speed and state values.
- `stub_return_only_4`: Returns its stacked argument unchanged and does nothing else, so it is an empty stub called by one unnamed routine.
- `request_transfer_in_mode_two`: Writes a transfer request block with mode two and a control value with its top bit set, then calls a helper to carry it out.
- `set_state_five_and_step`: Sets the object's state mode to five with a fixed set of control words, runs one unnamed call, and returns.
- `call_one_routine_and_return`: Calls one unnamed routine and returns, with the result left unchanged.
- `find_first_unflagged_list_entry`: Issues a request block to a helper, then walks a list of values ended by a sentinel.
- `store_state_words`: Stores a fresh set of state words into an object's state fields at fixed offsets and then returns unconditionally.
- `stub_return_only_5`: Contains only a return and does nothing, so it is an empty stub.
- `empty_return_routine`: This routine is empty.
- `store_two_longs_in_record`: Stores two longword values into the record's offsets 56 and 60 fields and returns.
- `increment_global_byte_counter`: Adds one to a byte in a global array at an index passed in a data register, then returns.
- `check_objects_within_proximity`: Walks the active object list and, for each live entry, checks whether its position lies within a threshold distance of a related entry's position using absolute differences.
- `check_objects_within_proximity_2`: Runs the same live-object walk as its neighbour, clearing a byte field on entries marked for it, and performs the proximity check on the others.
- `update_object_targets_and_flags`: Clears a status flag on every object entry, then for each active entry checks its kind and a global shift value, computes a distance to a related entry, and updates the entry's flags and state from the result.
- `mark_dead_and_check_range`: Walks a counted list of entries, marking any whose kind is the excluded value or whose state byte is set as dead.
- `mark_dead_and_check_range_2`: Walks a counted list of entries in the same way as its neighbour, entered at a point that skips the dead-marking step.
- `propagate_status_bits_to_flags`: If a status bit is set in the entry's word, copies it into the low flag bit and sets a second flag bit chosen by two other status bits.
- `do_nothing`: This routine contains no instructions and performs no operations.
- `store_value_in_free_slot`: Scans a list of one hundred entries for the first one that is negative and stores the value from the data register there.
- `tiny_move_movea_rts`: Small routine of 3 instructions that copies (a7)+ to d1, then copies (a7)+ to a0, then returns.
- `find_nearest_candidate_entry`: Sets an entry's state byte from its flags, and when it is still active it scans a list of candidates for the one with the smallest distance.
- `find_nearest_candidate_entry_2`: Scans a list of candidates for the one with the smallest distance, stores it in the entry and clears one flag.
- `compute_scaled_squared_distance`: Computes the squared distance between two points after scaling each axis difference by one thousand, returning the sum of the squared scaled differences.
- `check_range_for_kind`: Skips entries flagged as inactive, then computes the distance between the entry and a candidate.
- `try_assign_target_against_limit`: Checks a candidate's value against the limit in the data register.
- `stub_return_only_6`: Compares its input against one value and returns in both cases without changing anything, so it has no effect.
- `select_largest_priority_field`: Scans a list of entries and picks the largest value among four priority fields, skipping entries flagged with a bit.
- `select_largest_priority_field_2`: Performs the same largest-value field selection as its neighbour, starting from the list position already set by the caller.
- `find_nearest_kind_match`: Walks a candidate list, tracking the nearest entry of one special kind by distance.
- `find_nearest_kind_match_2`: Repeats the candidate walk of its neighbour, keeping the nearest entry of the special kind and stopping when a candidate passes the flag checks.
- `walk_linked_list_until_match`: Sets the object's state words, then walks a linked list of entries.
- `empty_routine`: This routine contains no instructions and performs no operations.
- `walk_list_until_offset_match`: Walks a list of entries, subtracting each entry's stored offset from the current value.
- `record_event_in_free_slot`: Finds a free slot in one of two eight-entry tables, chosen by the kind code, and stores the entry's values in it.
- `refresh_links_and_clear_stale`: Re-links each active entry to its target's position and clears slots whose flags show they are finished.
- `update_and_clear_entries`: Walks a fixed-size block of entries, updating linked positions and clearing flags based on target state.
- `relink_entries_and_clear_slots`: Walks the entry list, clearing slots whose flags mark them finished, and resets each linked entry's position from its target.
- `snap_entry_to_cell_edge`: Skips entries flagged with a bit, then compares the entry's grid cell with a neighbouring cell from a table and snaps one coordinate to the cell edge.
- `cell_to_world_position`: Converts two grid cell coordinates into world positions by multiplying each by the 6000-unit cell size.
- `find_nearest_cell_rectangle`: Searches a list of rectangles for the one nearest to a point, measuring the squared distance from the point to each rectangle's edges.
- `find_nearest_cell_rectangle_2`: Walks the same rectangle list from a different starting point and keeps the one with the smallest squared distance to the point.
- `find_nearest_cell_rectangle_3`: Walks the rectangle list again, comparing squared edge distances and keeping the nearest rectangle.
- `map_type_index_to_code`: Returns a fixed code for three special type values.
- `read_table_word_at_index`: Returns the word stored in a global table at the index passed in a data register.
- `tick_timer_with_link_swap`: When an object's timer has come due, swaps its link field with another value and runs helper checks, possibly decrementing a shared count.
- `select_timed_table_entry`: Returns early unless enough time has passed since its last run.
- `check_point_inside_rectangle`: Tests whether a point lies inside the rectangle given by four words at the input pointer.
- `start_table_driven_action`: Marks the input flag, and when the object's pending count is negative it sets an active flag, calls an unnamed routine with a table-indexed address for the object's kind, and clears the pending count.
- `start_table_driven_action_2`: Clears the input flag, then does the same table-driven start as its neighbour.
- `start_table_driven_action_3`: Performs the table-driven start with the table address passed in by the caller.
- `start_action_without_table`: When the object's pending count is negative, sets the active flag, runs two unnamed calls and clears the pending count.
- `load_kind_table_scale_value`: Looks up a byte in a five-byte-per-kind table for the object's kind, doubles it, and stores the result as the current scale word.
- `scale_kind_table_value`: Looks up a byte in the five-byte-per-kind table row for the object's kind minus two, multiplies it by a constant factor, and stores the result as the current scale word.
- `accumulate_weighted_kind_scores`: Looks up weight bytes for the object's kind and accumulates weighted values over a list of entries, dividing each by a per-entry byte.
- `accumulate_weighted_kind_scores_2`: Performs the same weighted accumulation as its neighbour, storing a scaled result for the entry it finishes on.
- `compute_index_from_divided_value`: Divides the data register value by a byte from the record, clamps the result at 12, and stores it unless it is the no-value marker.
- `set_state_and_step`: Sets the object's state to mode one with a fixed control word, runs one unnamed call, and returns.
- `return_helper_pair_values`: Invokes a helper routine that searches a flagged record list, then returns a pair of values taken directly from the incoming condition flags regardless of whether the flag is set.
- `increment_tally_for_flag_bit`: Finds the lowest set bit in a six-bit field of the entry's flags and increments the matching tally byte.
- `increment_tally_for_flag_bit_2`: Performs the same lowest-set-bit tally increment as its neighbour, on the table passed in by the caller.

### strikeiv.prg

- `start_music_playback_program`: Program entry: sets up the task, initialises the music player, installs the timer interrupt, waits for playback to be ended by the player, then restores the interrupt and stops the player.
- `Wait_For_End`: Loops until either the fire button or the right button is released, reading both from the controller port registers, then returns.
- `Set_Irq`: Programs the second CIA's interrupt control and timer registers with a fixed sequence of values, then points the interrupt handler at the new interrupt routine.
- `Return_Irq`: Writes a fixed value to the interrupt control register, restores the saved interrupt word, then writes a fixed value to the DMA control register.
- `Set_Task`: Finds the current task through the system library and sets its scheduling priority, using two library calls.
- `New_Interupt`: Runs on the timer interrupt: it clears the interrupt request and then calls the music routine for the next tick.
- `mt_init`: Initialises the ProTracker music replay: reads the song's pattern order table, sets up the sample pointers and resets the song position.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `mt_music`: ProTracker music replay tick, called once per frame: advances the song and feeds new notes and effects to the four Paula audio channels.
- `mt_wait`: Reads the vertical beam position register in a wait loop.
- `mt_nonew`: Calls a per-voice unnamed routine four times, then resets the speed and steps the song position forward, wrapping at 128 positions.
- `mt_playvoice`: Reads a four-byte note event for one voice from the current pattern and decodes its sample number.
- `mt_noloop`: Updates the voice's sample position and volume, then either sustains the current note, sets a slide target for the two slide effects, or starts the new note on its channel with the sample's start address and length.
- `mt_stopsound`: Applies one voice's effect command.
- `mt_setport`: Sets the voice's slide target from its period and resets the slide state.
- `mt_clrport`: Clears the voice's slide counter word, which stops any running slide.
- `mt_port`: Steps a voice's period up or down by its slide speed toward a target period.
- `mt_port2`: Performs the same slide step toward the target period as its sibling, stepping the voice period up or down and storing the result in the voice state.
- `mt_sub`: Lowers a voice's period by a given amount, stopping at the target period when it is reached, and stores the period in the voice state.
- `mt_vib`: Updates a voice's vibration speed and depth from its effect parameters, looks up a sine-table value for the current phase, and adds the scaled offset to the voice period.
- `mt_vib2`: Applies the same vibration offset as its sibling using the current phase and depth, without changing the stored speed or depth.
- `mt_vibsub`: Stores a period value minus an offset into the voice and advances the vibration phase by the speed part of the vibration state.
- `mt_arp`: Selects a note offset from the effect parameter for the current speed phase, then sets the voice period to the table period that the offset reaches from the current period.
- `mt_arp2`: Applies the arpeggio lookup using the low nibble of the effect parameter as the note offset, and falls back to the stored period when no table entry matches.
- `mt_arpfound`: Stores the period found by the arpeggio search into the voice state, reading it from the table entry at the given offset.
- `mt_normper`: Copies the voice's base period into its current period, cancelling any effect that changed it.
- `mt_com`: Reads a voice's effect command nibble and dispatches to the matching effect routine: arpeggio, slides, vibrato or volume combinations.
- `mt_portup`: Subtracts the effect parameter from the voice period, which raises the pitch, clamps the result at the lowest allowed period and stores it.
- `mt_portdown`: Adds the effect parameter to the voice period, which lowers the pitch, clamps the result at the highest allowed period and stores it.
- `mt_volvib`: Applies the vibration step, then slides the voice volume up by the upper nibble of the parameter or down by the lower nibble.
- `mt_volport`: Applies the slide toward the target period, then adjusts the voice volume by the parameter's upper or lower nibble with the same clamping as its neighbour.
- `mt_vol3`: Lowers the voice volume by the low nibble of the effect parameter, clamping it at zero, and stores the result.
- `mt_com2`: Applies the same effect-command handling as its sibling routines: a jump, a pattern break, a volume set or a speed set.
- `mt_filter`: Sets or clears the audio filter bit in the control register from bit 0 of the effect parameter, leaving the other control bits unchanged.
- `mt_pattbreak`: Sets the song position to one, which ends the current pattern early, and returns.
- `mt_songjmp`: Sets the song position to the effect parameter minus one, so playback moves to that song position after the current pattern.
- `mt_setvol`: Caps the stored volume byte at 64 and copies it into the channel volume field and the audio volume register of the voice.
- `mt_setspeed`: Reads the speed parameter, limits it to 31 and raises zero to 1, then stores it in the global speed variable.
- `mt_speed`: Small routine of 1 instruction that adds 0 to d0.
- `mt_songpos`: This routine is a music routine entry point that stores the value passed in register D0 into a global variable holding the current song position.
- `mt_samplestarts`: It writes the value 15 to a byte at a global variable address held in register D0, then stops.
- `mt_voice1`: It reads a byte from a location pointed to by register D0 and tests whether the low nibble of that byte is zero.
- `mt_voice2`: Reads a byte from the register passed in D0 and, based on its value, branches to one of two code paths.
- `mt_voice3`: It inspects the low bits of the byte passed in D0 and, depending on whether they are set, branches to one of two code paths.
- `mt_voice4`: It takes the byte in D0, ORs it with 8, and if the result is negative it branches to a data region that is not a valid instruction.

### sf.prg

- `start_program_entry_loop`: Program entry that writes a few globals and then loops forever calling the same routine.
- `open_read_close_dos_file`: Calls a helper, then opens a file through DOS; if the open succeeds it reads and closes the file before releasing the exec library.
- `write_dos_file_checked`: Opens a DOS file through a helper and writes to it through the DOS write entry, closing the file on success.
- `open_dos_library_base_3`: Opens dos.library through the exec old-open entry and stores the returned library base in a global variable.
- `fetch_io_error_and_close`: Fetches the DOS I/O error code, closes the file, closes the library base, and returns a failure status.
- `open_and_record_handle`: Opens a file and, when the open succeeds, calls one more library routine and stores its low-word result in a global.
- `frag_movem_move_movea_jsr_tst_beq_jmp_2_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then copies 4368 to d2, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `install_copper_and_mask_vblank`: Forbids task switching and opens the graphics library.
- `dispatch_copper_and_vblank_irq`: Interrupt handler that tests the interrupt request register.
- `handle_vblank_counter_tick`: Checks bit five of the passed flags and, when it is set, restores the saved copper list pointer, calls a routine and increments a counter.
- `fill_table_words_and_pause`: Fills eight entries of a four-word table with two fixed words, then waits through a nested countdown loop.
- `wait_vblank_then_enable_interrupt`: Polls the interrupt request register until the vertical blank bit is set, then writes the interrupt enable value with that bit set to re-enable it.
- `split_bitplane_addresses_into_words`: Splits a 32-bit buffer address into high and low words, and stores the pointer pairs for four bitplanes spaced 8000 bytes apart, ready for the display hardware to read.
- `forward_library_call_once`: Makes a single jump through a library vector at a fixed offset with no arguments of its own, then returns the unchanged input registers.
- `permit_multitasking`: Calls the exec Permit entry to re-enable task switching and returns no value.
- `disable_task_switching_2`: Calls the exec Forbid entry and returns no value, so its only effect here is to stop task switching.
- `run_routine_from_jump_table`: Gets a selector value from a library call.
- `restore_copper_and_write_output`: Restores the saved copper list pointer through the graphics library, then writes a short text to the DOS output stream.
- `copy_planes_from_buffer`: Reads four words per step from a 128-byte source buffer and writes one word to each of four bitplanes, repeating this for 4000 steps, effectively copying four planes of data from the buffer into memory.
- `write_eight_digit_characters`: Converts a 32-bit value into eight characters by mapping each four-bit nibble through a lookup table.
- `copy_four_planes_with_setup`: Makes several library calls, then copies 4000 words from a source offset 128 bytes in into four bitplanes, each plane 8000 bytes from the next.
- `copy_image_planes_to_buffer`: Performs the same plane copy as its neighbour without the leading helper call.
- `allocate_display_buffers`: Allocates a block of memory through the exec library and stores its base address.
- `free_screen_buffer_block`: Releases the memory block whose address is held in a global by calling the exec FreeMem entry.
- `load_strikeiv_program_file`: Runs two helper routines around a call into the DOS library, then closes the library.
- `decompress_lzss_stream_to_buffer`: Decompresses an LZSS-style stream: it first fills a 4096-byte window with spaces, then alternates between literal bytes and back-references copied from that window until the expected output length is reached.

### Strikefleet (1987)(LucasArts).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
