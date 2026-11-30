# Game 1674 (strikefleet (1987)(lucasarts)[a]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01674). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 91 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 169 raw-word lines |
| Functions named and described | pass, 645 of 645 named (44 author symbols), 645 of 645 described (98 by rule, 124 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 81 of 81 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 19373 of 19403 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 479295 |
| code | 72524 |
| data | 146476 |
| padding | 24137 |
| unused | 178688 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 759 | 2 |
| assign | 2 | 435 | 7 |
| iconx | 12 | 806 | 37 |
| disk-validator | 1 | 386 | 1 |
| ppp.prg | 2 | 2727 | 80 |
| ppq.prg | 2 | 13391 | 446 |
| strikeiv.prg | 2 | 493 | 45 |
| sf.prg | 1 | 396 | 26 |
| Strikefleet (1987)(LucasArts)[a].adf:bootblock | 1 | 10 | 1 |

## Cases handled

- strikefleet (1987)(lucasarts)[a]/Strikefleet (1987)(LucasArts)[a].adf:StrikeFleet/SF_MAP0.LZW: high-entropy data file (7.72 bits/byte), classified as packed data
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 27 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 26 immediate, 1 jump target

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longwords_to_buffer`: Copies sixteen consecutive 32-bit words from a fixed offset of a base structure into a caller-supplied buffer when that pointer is non-null.

### assign

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_memory_block`: Copies sixteen bytes from a source address to a destination address pointed to by a stack value.
- `initialize_assignment_2`: Processes assignment structures by copying data between array elements based on conditional checks, updates linked object references, and sets specific fields in the structure.
- `initialize_assignment`: Processes assignment structures by copying data between array elements based on conditional checks, updates linked object references, and sets default values for assignment fields.
- `update_assignment`: Updates assignment data based on conditional checks and table lookups, then performs further operations on related structures.
- `update_assignment_data`: Processes assignment structures by copying data between array elements based on conditional checks, updates linked object references, and performs table lookups to modify assignment state fields.
- `reassign_object_links`: Reorganizes object link structures by copying data between array elements, clearing specific fields, and performing conditional operations based on object state flags.

### iconx

- `start_iconx_with_argument_vector`: Program entry that creates an IconX process record, links it into a task list and opens the DOS library.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking a parameter and a byte in a structure, then proceeds to allocate memory, parse decimal values, and perform various library calls including icon and exec functions.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: Allocates a buffer, walks a linked list of entries, copies entries with name bytes above 31 into the buffer using various helper routines, performs string replacements, and returns a value.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: Returns the number of bytes before the terminating zero of a string.
- `copy_null_terminated_string`: Copies bytes from a source string to a destination, one at a time, including the terminating zero.
- `advance_to_string_terminator`: Moves a pointer forward through a zero-terminated string until it reaches the terminator.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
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
- `forward_with_stack_frame_pointer`: Passes its two arguments to another routine and adds a pointer into the caller's stack frame as a third argument.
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
- `call_raw_do_fmt_vector`: Calls the exec formatting entry through a library pointer held in global data.
- `store_byte_through_pointer`: A tiny routine that writes the low byte of a data register to the memory address held in an address register, then returns.

### disk-validator

- `validate_disk_bitmap_count`: Program entry that walks a bitmap of 32-bit words, testing each bit against a stored pattern and counting the blocks that differ.

### ppp.prg

- `start_program_and_idle_loop`: Program entry that stores pointers to global data and a handler routine, runs several setup calls, then loops forever calling two routines.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `init_table_entries_with_delay`: Fills groups of table entries with fixed words, then busy-waits through a nested counting loop.
- `split_base_into_pointers`: Reads a 32-bit base address from a fixed structure and writes its high and low 16-bit halves into several pointer locations.
- `copy_table_and_combine_rows`: Copies 480 longs from one table to another, then runs four groups in which words from three source rows are combined by bitwise operations into a destination row.
- `process_audio_channel_requests`: Checks four per-channel request bits in a state word.
- `start_audio_channel_playback`: Starts playback on a free audio channel by choosing an entry whose state is not six, then storing its sample pointer, length and period fields.
- `process_matching_records`: Walks a table of records, and for each matching entry copies fields into a destination structure, sets status bits, and marks the record as consumed.
- `tiny_ori_ori_ori`: Small routine of 3 instructions that merges 0 into d0, then merges 0 into d0, then merges 0 into d0.
- `open_and_read_file_block`: Opens a file through the DOS library, retrying until a handle is returned, then reads into the buffer and retries while the read reports an error.
- `close_file_and_return_value`: Closes the DOS file handle, then closes the library base, and returns the value it was given unchanged.
- `write_output_file_with_cleanup`: Opens a file through the DOS library and writes data to it.
- `open_dos_library_base`: Opens the DOS library through the exec old-open call and stores the returned base pointer in global data.
- `report_io_error_close_files`: Fetches the DOS error code, closes the file and then the library base.
- `open_file_query_then_close`: Opens a file through the DOS library and, if the handle is valid, makes a further DOS call on it and keeps the result in global data.
- `frag_movem_move_movea_jsr_tst_beq_jmp`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then copies 3960 to d2, then calls close_file_and_return_value, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `decode_keyboard_scancode_to_char`: Decodes a raw keyboard serial byte by inverting it and checking its key-up bit.
- `reset_modifier_flag_for_keys`: Clears a modifier flag when the masked key code is one of two special codes, then returns its argument unchanged.
- `install_hook_and_enable_interrupts`: Opens the graphics library, saves one of its fields and replaces it with a pointer, then writes interrupt control values and a handler address to hardware.
- `restore_dma_and_interrupt_state`: Calls one routine, then writes fixed control values to the DMA and interrupt registers, writes two saved values back, and finally sets interrupt enable bits with a fixed mask.
- `handle_custom_interrupt_requests`: Interrupt handler that checks the request register.
- `queue_button_event_when_set`: Handles a button-state input passed in a register.
- `tiny_ori`: Small routine of 1 instruction that merges 0 into d0.
- `update_mouse_coordinates_within_bounds`: Converts the change in a mouse counter into signed movement on two axes, adds it to the stored coordinates and clamps each to fixed screen limits.
- `update_mouse_axes`: Calculates the difference between a current value and a previous value to update and clamp two separate coordinate variables.
- `store_mouse_counters_clamp_position`: Stores a new mouse counter value and adds a signed step to the horizontal position, with the sign chosen from a flag in the second register.
- `update_vertical_mouse_from_port`: Computes the signed change in the mouse port's vertical counter and adds it to the stored vertical position.
- `store_horizontal_position_with_clamp`: Stores an incoming horizontal value and adds a signed step to it, with the sign chosen from a flag.
- `clamp_position_counters`: Clamps the position counters to their fixed ranges, raising one to a table minimum and capping the other, with no other changes.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `forbid_task_switching`: Calls the exec Forbid routine to stop task switching, and returns its arguments unchanged.
- `swap_pointers_then_wait`: Disables one interrupt, swaps two saved longs in a structure, and sets a flag word to one.
- `wait_for_request_bit_enable`: Busy-waits until the request bit for one interrupt source is set, then writes the enable mask that re-arms that source.
- `match_record_parse_numeric_fields`: Compares a fixed-length input string against a stored record.
- `match_record_store_numeric_fields`: Compares a fixed-length input string against a stored record.
- `parse_string_data`: Compares a string against a global value and, if they match, extracts several numeric and pointer values from a table.
- `match_record_store_numeric_fields_2`: Compares a fixed-length input string against a stored record.
- `match_title_parse_fields`: Compares input against a stored title text and, on a full match, decodes fixed decimal and longword fields into global variables.
- `read_ring_buffer_or_reset`: Takes the next entry from a 32-entry ring buffer when it differs from the write index.
- `store_argument_in_context_slot`: Stores its stack argument into a fixed 32-bit slot of a global context structure and returns nothing.
- `reset_machine`: Executes the processor reset instruction and then jumps to the reset vector, restarting the machine.
- `frag_movea_cmpi_blt_jmp`: Short code fragment that copies a fixed memory address to a6, then compares the memory at an offset from a6 with 36, then branches if the comparison was less, then jumps to another point in the code.
- `frag_lea_jsr`: Short code fragment that loads the address of a location in the code into a5, then calls another routine.
- `initialise_display_system`: Initializes the display system by setting up memory pointers, resetting the processor, and calling several initialization routines in sequence before jumping to an indirect address.
- `program_blitter_from_state`: Waits for the blitter to finish, then programs its mask, modulo, pointer, control and size registers from positions in a state record and a table, and starts the operation through the size register.
- `reprogram_blitter_from_saved_pointer`: Waits for the blitter to finish, then reprograms its mask, control, modulo and pointer registers from a saved pointer in the state record, and starts the size register.
- `load_table_entry_accumulate_totals`: Looks up an entry in a fixed table and scales two of its fields by 6000.
- `decompress_lzss_stream_2`: Decompresses a stream in the classic LZSS style.
- `advance_timed_sequence_object`: Updates a sequence object by counting down several timers in its record.
- `format_three_digit_number_text`: Writes a 16-bit number as three decimal digit characters into a buffer.
- `split_pixels_into_four_arrays`: Looks up each masked value of 20 rows of 16 entries in a table, combines it with a fixed mask, and writes one byte to each of four byte arrays spaced 8000 bytes apart.
- `update_entry_flags_next`: Sets a flag bit on list entries that match a current index and clears it on the others, then selects the next item from a pointer list and updates a row byte from a table.
- `advance_cyclic_selection_index`: Advances a cyclic selection of fourteen positions by an offset taken from two counters.
- `select_sequence_and_run_steps`: Selects a sequence record from a table when the index is valid, then runs its steps.
- `start_sequence_at_index`: Stores a chosen sequence index, loads the first entry pointer and then runs the same frame-synced step loop until the entry is zero.
- `add_decimal_digits_to_text`: Adds an eight-digit decimal table to the eight-character text at the pointer, carrying from the least significant digit and rewriting each character.
- `subtract_constant_digits_in_place`: Subtracts a fixed table of digit values from a seven-digit numeric text in place, borrowing between digits.
- `subtract_digit_string_with_table`: Same complement and subtract digit routine as its neighbour, reached from another caller.
- `run_frame_synced_sequence_steps`: Loops over a sequence of entries, waiting on the frame counter before each step, until the next entry is zero.
- `draw_text_string_to_bitplanes`: Draws a zero-terminated string into four bitplanes one character at a time, using an eight-row glyph table.
- `repeat_call_eleven_times`: Fetches the next word of a stream, saving a pointer when the word is the sentinel, then calls one routine eleven times.
- `repeat_routine_in_three_passes`: Calls one routine seven times per pass across three passes, with no other work.
- `fill_panel_rows_on_change`: When a tracked state value differs from its previous value, it counts the change and calls a subroutine for the first few changes.
- `fill_block_with_register_byte`: Fills a block of bytes with the byte passed in a data register, using a table offset selected from the register value and the same stride as its neighbour.
- `initialise_display_state_and_labels`: Initialises display state: sets 594 word pairs to zero and 65535, copies a source table of 4000 words into four arrays spaced 8000 bytes apart, copies 8192 longs back, and sets a few flags and values.
- `pack_four_arrays_into_words`: Copies from four 16-bit arrays spaced 8000 bytes apart into one interleaved table, writing four words per entry for 84 rows of seven entries and advancing the source 20 words per row.
- `unpack_table_into_four_arrays`: Copies from an interleaved table of four words per entry back into four 16-bit arrays spaced 8000 bytes apart, for 84 rows of seven entries.
- `copy_screen_buffer_and_permit`: Copies a stored 32-longword block and then copies four bitplanes to the display buffer, clearing the remainder.
- `initialise_display_buffers_and_pattern`: Initialises display state: copies 32 longs and a block of 4000 words into arrays, rearranges byte groups into four pattern arrays, and fills a 256-entry table with complement values.
- `draw_text_glyphs_to_planes`: Draws each character of a null-terminated text as eight rows of glyph bits into four byte arrays, combining the glyph with a masked source word.
- `blend_masked_planes_into_block`: Combines three masked source words into four byte arrays for three groups of eight rows, choosing its masks from a state value.
- `initialise_pattern_table_and_interrupts`: Initialises a pattern table, copies rows of data from four arrays into a working buffer, and sets position and clamp values.
- `read_input_update_control_record`: Reads the fire buttons and a stored input state, then updates a control record's coordinates and frame counter.
- `write_sprite_control_words`: Computes a sprite's screen position from stored coordinates and writes its position and control words into two sprite buffers.
- `set_sprite_frame_advance_counter`: Looks up a frame value from a table by index and stores it in the record.
- `set_alt_sprite_frame_advance`: Looks up a frame value from a second table by index and stores it in the record.
- `check_overlap_advance_sprite_frames`: Scans a list of sprite records and skips any that lie outside a rectangle around a given point.
- `load_table_entry_into_state`: Looks up an 8-byte entry in a table using a field of its argument, copies the entry's two longs into state fields, and calls one routine.
- `merge_masked_rows_into_arrays`: Loops 16 times over two sets of four arrays spaced 8000 bytes apart.

### ppq.prg

- `copy_block_and_loop_forever`: Program entry that copies six longwords from a source block into a fixed area, then stores pointers to global data and a handler.
- `init_table_entries_with_delay_2`: Fills six groups of table entries with fixed words, busy-waits through a nested counting loop, and if a flag global is nonzero writes fixed words to several locations and adds a scaled value to two series of table entries.
- `copy_indexed_table_row`: Copies twelve 16-bit values from a row of a table, selected by a stored index, into a strided global buffer.
- `split_base_into_pointers_2`: Reads a 32-bit base address and writes its high and low 16-bit halves into several pointer locations.
- `combine_bitplane_mask_rows_2`: Copies a block of 768 32-bit words, then clears a set of rows and rebuilds them.
- `process_audio_channel_requests_2`: Checks four per-channel request bits in a state word, and for the first channel also requires a signed value to be nonnegative.
- `manage_active_entries`: Searches a list for an entry that does not match a specific value and, if found, initializes it with new data and pointers.
- `process_matching_records_2`: Walks a table of records, and for each matching entry copies fields into a destination structure, sets status bits, and marks the record as consumed.
- `execute_indirect_callback_chain`: Retrieves a pointer from a data structure and executes a sequence of indirect function calls.
- `manage_file_operations`: Uses library functions to open, read, and close files while handling return values in a loop.
- `handle_file_error`: Checks a return value from a function and performs library calls to close resources or handle errors based on the result.
- `open_dos_library_2`: Calls a function from a library retrieved via a pointer in a global variable.
- `close_library_resources`: Calls several functions using pointers stored in a global variable and a stack value.
- `handle_library_error`: Attempts to execute a function through a pointer and, if unsuccessful, calls several other functions to clean up resources.
- `frag_movem_move_movea_jsr_tst_beq_jmp_2`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then copies 4368 to d2, then calls close_library_resources, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `process_keyboard_input`: Manipulates a global variable using bitwise operations and compares the result against specific character values.
- `check_byte_mask`: Checks if the lower seven bits of a byte match specific values and sets a global variable to zero if they do.
- `open_graphics_library`: Opens the graphics.library library, saves its previous interface pointer, and installs a new interface pointer in place of the old one.
- `setup_interrupts`: Copies values between global variables, stores several constants into global variables, and enables interrupts via the interrupt register before returning.
- `verify_five_longword_signature`: Compares five longwords of stored data against five longwords taken from the routine's own code area, and loops forever on any mismatch.
- `verify_code_signature`: Compares five longwords from a table against five longwords in the current code area, entering an infinite loop if any mismatch is found.
- `process_interrupt_status`: Checks hardware status bits and, if certain conditions are met, updates a global variable and a table entry before calculating a value based on a global variable.
- `update_position_data`: Calculates a difference between a 16-bit value from a pointer and a global variable, then stores the result along with bitwise flags into a global variable.
- `encode_button_state_for_port`: Combines the fire and side button bits into a status byte and writes it with a position-derived value to a fixed location.
- `update_clamped_values`: Calculates differences between a global variable and other values, applies a signed offset, and stores the result in global variables after clamping them within specific ranges.
- `update_clamped_values_alt`: Performs arithmetic on global variables using differences from another value and stores the results in clamped ranges.
- `process_dual_clamping`: Performs arithmetic to update two separate global variables using differences from other stored values and applies clamping to both.
- `update_multiple_clamped_values`: Updates two different global variables by calculating differences from other values and applying range clamping.
- `update_clamped_position`: Calculates the difference between a global variable and a value from a hardware register, then updates a clamped global variable.
- `clamp_value_range`: Adjusts a value by adding an offset and then constrains it within a specific minimum and maximum range.
- `clamp_stored_values`: Clamps a stored value against lower and upper bounds, then clamps a second stored value against a bound read from memory before returning.
- `wait_for_flag_clear`: The routine spins until a global variable no longer has a specific bit set, then returns.
- `permit_task_switching`: Calls the exec Permit routine to allow task switching again, and passes its arguments back unchanged.
- `forbid_execution`: Calls a function through a pointer retrieved from a global variable.
- `swap_pointers_then_wait_2`: Disables one interrupt, swaps two saved longs in a structure, and sets a flag word to one.
- `wait_for_interrupt_flag`: Enters a loop that waits for a specific bit in a global variable to be set before updating that variable.
- `parse_data_string`: Compares a global variable to a string, and if a match is found, parses numeric values from the string into several global variables.
- `parse_data_string_alt`: Identifies a matching string and extracts numeric and pointer data from the string into various global variables.
- `parse_data_string_2`: Compares a global variable against a string in a table and, if a match is found, extracts several values from the table into global variables.
- `extract_string_values`: Identifies a matching string in a table and populates multiple global variables with parsed numeric values and pointers derived from that table.
- `parse_string_table`: Compares a global variable to a string and, upon a match, extracts numeric values and pointers from the string into several global variables.
- `increment_table_index`: Increments a global index and uses it to fetch a value from a table, potentially triggering a reset if a specific condition is met.
- `increment_table_index_2`: Increments a global index used to fetch a function pointer from a table and checks for a specific reset condition.
- `store_stack_value`: Stores a value from the stack into a memory location offset from a register.
- `execute_reset`: Calls a reset routine and then another routine.
- `dispatch_exec_version_or_reset`: Compares a word from the exec library base against a threshold.
- `call_dos_then_reset`: Makes a DOS library call, then resets the machine and jumps through a table that the decompiler could not recover.
- `reset_then_dispatch_through_table`: Resets the machine and then jumps through a table that the decompiler could not recover.
- `compute_bitplane_base_addresses`: Looks up a bitmap through the graphics library base and stores its first plane address and a second base address.
- `initialize_graphics_pointers`: Retrieves a pointer from a system structure and calculates several offsets and values based on that pointer to store in global variables.
- `store_upper_limit`: Calculates a value by adding a constant to a pointer retrieved from a system structure and stores it in a global variable.
- `store_base_pointer`: Retrieves a pointer from a system structure and stores it in a global variable.
- `tiny_ori_ori`: Small routine of 2 instructions that merges 0 into d0, then merges 0 into d0.
- `store_first_offset`: Calculates the difference between a calculated upper limit and a base pointer and stores the result in a global variable.
- `store_second_offset`: Calculates the difference between a second calculated upper limit and a base pointer and stores the result in a global variable.
- `store_final_offset`: Calculates the difference between a final calculated upper limit and a base pointer and stores the result in a global variable.
- `open_graphics_library_2`: Opens the graphics library by name through the system open call and closes it again when finished.
- `initialize_state_and_planes`: Sets starting values in the game state and fills several tables with all-ones sentinels.
- `decompress_lzss_stream_3`: Unpacks an LZSS-style compressed stream using a 4096-byte sliding window pre-filled with spaces.
- `deinterleave_words_into_planes`: Walks a list of table entries, storing a value at each entry's offset, then splits a block of four-word groups so that each group's words are written to four planes spaced 4000 words apart.
- `empty_routine_returns_immediately`: Does nothing and returns straight away.
- `copy_pattern_data`: Copies 12-word pattern data blocks from one memory location to another with specific offset calculations, handling both word and long word transfers in a loop with conditional pointer adjustments.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `copy_word_blocks`: Copies 4000-word blocks from one memory location to another with specific offsets, then copies 8000-long word values using a different loop with distinct memory addressing patterns.
- `copy_text_rows`: Copies text row data between multiple buffers using specific offsets and handles variant sequence building for text rendering.
- `write_byte_fields`: Writes 16-byte fields from a source structure to a destination buffer with byte-level bit manipulation and repeated pattern filling.
- `calculate_pointer_offsets`: Calculates pointer addresses by adding word values from a table to an initial address, storing the results in sequential memory locations.
- `initialize_row_data`: Copies byte data from a source to a row buffer, then initializes multiple rows with specific word patterns and writes fixed values to memory locations.
- `run_record_draw_loop`: Sets up a drawing record from a block of fields and chooses a buffer size of 32000 or 64000 bytes from a flag.
- `merge_source_bits_into_column`: Walks a column of source bytes, looks up a mask for each one and merges the result with the existing values in four bitplanes.
- `process_rotated_masked_data`: Processes byte data with rotated bit operations, performs lookups in a table, combines results with logical operations, and stores the modified bytes to two destination buffers.
- `update_pixel_mask`: Processes pixel data from a source buffer through bit manipulation and masking operations, updating corresponding entries in a destination buffer based on shift and rotate calculations.
- `merge_bitplane_data`: Iterates through a source buffer to perform bitwise operations and merge data into a destination table.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_movem_rts`: Short code fragment that jumps to another point in the code, then restores saved registers from the stack, then jumps to another point in the code, then returns.
- `advance_position_accumulators`: Updates two 32-bit position accumulators by adding a 16-bit delta multiplied by a scale that depends on a mode value, and stores the step constants for that mode.
- `run_frame_synced_status_loop`: Runs a frame-synchronised loop that toggles status words and calls subroutines, advancing in steps of three frames.
- `run_status_update_if_done`: Returns at once if a countdown field has not reached three.
- `run_fixed_step_sequence`: Runs the same fixed helper sequence as its neighbour without a counter check: it sets and clears two flags around the calls and then zeroes the pending counter.
- `record_cell_if_in_window`: Checks whether a record's position lies inside a rectangular window.
- `run_main_update_state_machine`: Runs the frame's main state machine.
- `copy_record_fields_and_wrap`: Copies position, size and flag fields from one record into another and clears the destination's active flag.
- `wrap_record_coordinates_modulo_375`: Wraps the two stored coordinates of a record by a modulus of 375, adjusting each by a supplied offset.
- `clear_text_panel_spaces`: Fills three rows of a character buffer with space characters at fixed strides, then clears a short run in the following row.
- `build_status_text_line`: Builds a status text line in a text buffer by blanking the cell area and copying a label string, followed by a colon and a second string.
- `store_selector_and_result`: Stores a 16-bit selector into one state field.
- `scan_records_from_index`: Points a state record at the entry for a given index, sets fixed mode and flag values, then repeatedly calls a helper and advances through records until a terminating flag is found.
- `update_selector_history`: Stores a new selector value.
- `scan_records_with_mode_three`: Performs the same record scan as its neighbour but with a mode value of 3 and a different flag word, advancing through records until a terminating flag is found.
- `tiny_moveq_moveq`: Small routine of 2 instructions that loads 0 into d5, then loads 4 into d7.
- `tick_counter_fixed_passes`: Runs a counted loop in which each pass calls two helpers and advances a 16-bit counter, clamped at 4 and masked to keep its sign bit clear.
- `call_subroutine_and_return`: Calls a single subroutine and returns.
- `store_byte_in_indexed_slot`: Writes a byte into a field of a table entry.
- `build_labeled_value_text_line`: Blanks a text area, then copies a label, a colon and a second text string into it.
- `write_three_digit_decimal`: Writes a 16-bit value into three character cells as decimal digits, hundreds first.
- `format_three_digits_zero_padded`: Writes a 16-bit number as three decimal digit characters by adding each digit to a template of zero characters.
- `format_two_digits_zero_padded`: Writes a 16-bit number as two decimal digit characters by adding each digit to a template of zero characters.
- `write_four_digit_decimal`: Writes a 16-bit value as four decimal digit characters, thousands first.
- `copy_planes_and_init_grid`: Copies four 4000-word planes back into a single block, sets default state values, and builds a grid table of 33 by 7 sequential values with a row step of 320.
- `build_bit_spread_lookup_tables`: Builds two lookup tables: the first holds bit-spread patterns for byte values, and the second holds Gray-code bit patterns for 512 values.
- `blank_text_rows_with_spaces`: Writes space characters across a block of text rows, with the number of rows chosen from a stored flag.
- `fill_text_rows_with_spaces`: Fills a block of text cells with space characters, using 63 or 50 entries depending on a flag.
- `draw_text_list_entries`: Walks a list of entries, each holding a colour byte, a row and column pair and a zero-terminated string.
- `render_text_cells_four_passes`: Renders a block of text cells across four passes, combining glyph bit patterns from lookup tables into the bitplanes and clearing cells as it goes.
- `update_timing_totals_for_mode_2`: Updates timing totals from two counters, scaling them by 6000 or 3000 depending on the mode.
- `draw_text_string_glyphs`: Draws a zero-terminated string into the bitplanes one character at a time.
- `wait_for_frame_count`: Busy-waits until the frame counter has advanced by the requested number of frames.
- `draw_status_string_with_update`: Copies a pending value into a display slot when a flag is set, then draws a text string into the bitplanes glyph by glyph using a stored mask.
- `reset_plane_state_and_copy`: Copies a 32-entry block and a block of about 1840 words of four-plane data, clears a 160-entry region with plane sentinels, and sets default counter constants.
- `render_string_to_bitplanes`: Iterates through a string to either clear bitplane data or write character patterns into bitplanes using a lookup table.
- `run_frame_update_for_display`: Per-frame update that records the frame counter, syncs state fields with their pending values and calls twenty-two subroutines to refresh the displayed items.
- `draw_current_item_entry`: Checks a per-item flag and, depending on whether the current position matches the stored one, selects and draws an entry.
- `overlay_masked_plane_block`: Overlays a block of seven rows by ten words of four-plane data onto a destination.
- `draw_inverse_text_glyphs`: Draws a zero-terminated string into the bitplanes like the plain glyph routine, but combines each glyph with the colour table in a complementary way so characters blend with the existing plane contents.
- `blit_masked_tile_block`: Copies an 8-by-8 block of four-plane tile data from a source map into the bitplanes at a computed position.
- `update_draw_visible_object_list`: Updates the list of visible objects by moving a stored value halfway toward its target each time.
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
- `initialise_object_state_and_update`: Sets a per-object state block to fixed start values: a counter of one, a flag word, and two cleared fields.
- `copy_bitplane_rows_between_buffers`: Copies rectangular blocks of four-plane bitmap data row by row from a source buffer into a destination buffer, moving each bitplane at its own fixed offset.
- `scan_object_list_and_mark`: Walks a chain of object records until its counter runs out, skipping the record whose index matches a stored value.
- `dispatch_cell_handler_by_position`: Tests whether a position lies inside a window, converts it into a grid cell using two base values, and reads a handler code from that cell.
- `frag_move_bra`: Short code fragment that copies 8 to d0, then copies 29784 to d1, then copies 65528 to d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 8 to d0, then copies 29784 to d1, then copies 65528 to d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 6 to d0, then copies 29792 to d1, then copies 65530 to d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 8 to d0, then copies 29798 to d1, then copies 65528 to d2, then jumps to another point in the code.
- `queue_block_draw_pass_set`: Issues four passes of parameter words to one shared memory-mapped target, advancing the source and destination pointers by one block width on each pass.
- `queue_draw_passes`: Sets up a series of parameters in a global structure and calls another routine multiple times in a loop.
- `setup_blitter_masked_copy`: Programs the blitter for the same four-plane block copy as its neighbour, with a different row size and mask values, and waits for the operation to finish through a flag-wait helper.
- `frag_move_bra_5`: Short code fragment that copies 4 to d0, then copies 29818 to d1, then copies 65532 to d2, then jumps to another point in the code.
- `configure_blitter_operations`: Sets up blitter registers for multiple operations by calculating parameters from input values, configuring hardware registers, and waiting for completion before repeating.
- `setup_blitter_multi_pass_copy`: Programs the blitter registers in three passes over the planes, then issues one more pass with a different control word and a size of 256.
- `reset_state_vblank_paused`: Clears two per-object state fields, then turns off the vertical blank interrupt, calls two helper routines, and turns it back on.
- `increment_frame_counter`: Adds one to a 16-bit frame counter stored in the current game-state block and returns with the register values unchanged.
- `poll_fire_button_input`: Increments the frame counter, then reads the fire-button register and the right and middle button register.
- `process_fire_button_state`: Stores the current fire input in a global and clears the held-fire state when the input matches a stored value.
- `fire_projectiles_from_free_slots`: When fire input is active and the trigger is ready, sets a trigger count to eight and fills free entries of a seven-slot projectile table.
- `launch_projectile_group_unchecked`: Runs the same projectile filling logic as its neighbour, but without the zero-flag test on entry.
- `spawn_projectile_group_secondary`: Handles the other branch of the fire-trigger case, computing spawn values from the owner's position and a lookup.
- `fill_projectile_slots_with_coords`: Sets the trigger count to eight, then writes a new projectile record into each free slot of a seven-entry table.
- `write_projectile_record`: Computes the position and angle components of one projectile from the owner's coordinates and a scaled lookup.
- `claim_free_projectile_slot`: Searches a table of seven-word projectile records for the first record whose first word is the free marker.
- `compute_object_display_position`: Computes an object's on-screen position from its stored coordinates, using a scaled lookup for the vertical component.
- `write_display_position_words`: Takes a position from the input registers, scales it through a lookup, and writes the packed position words into one of two display entries chosen from the object's state.
- `enable_sprite_dma_entry`: Writes the object's two position words into its sprite display entry and records that entry's address in globals.
- `run_phase_step_handler`: Runs the handler for the object's current phase.
- `check_rectangle_target_hit`: Runs one phase step for the object.
- `find_point_inside_rectangle_entry`: Walks a list of rectangle entries, each with four bounds, until it finds one that contains the given point.
- `check_object_overlap_box`: In phase four, and only while the object is below a fixed coordinate limit, it builds a bounding box around the object.
- `dispatch_indexed_handler_and_store`: Calls a handler chosen by the index in the data register and notes whether a follow-up flag is set.
- `prepare_object_record_pointer`: Resets a state counter.
- `jump_to_update_status_display_string`: Jump stub: passes control straight on to update_status_display_string.
- `jump_to_toggle_flag_and_draw_text`: Jump stub: passes control straight on to toggle_flag_and_draw_text.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `dispatch_phase_handlers_and_test`: Calls one or two phase handlers from a pointer table, depending on the object's phase number.
- `call_phase_handler_box_test`: Calls the phase handler selected by the index in the input value, then in phase four and within a coordinate limit builds the object's box.
- `advance_object_phase`: Advances the object's phase counter, or resets it to zero when the input value is eight.
- `increment_phase_and_store_values`: Issues a fixed control word, increments the object's phase counter, and clears a timer field.
- `find_overlapping_target_entry`: Builds a bounding box around the object, issues a control word, and walks a list of records until an active one overlaps the box.
- `scan_records_for_box_overlap`: Issues a control word, then builds a bounding box for the object and walks the record list.
- `mark_phase_started_and_advance`: Sets a started flag and calls a helper, then issues a control word.
- `match_box_against_record_list`: Issues a control word, builds the object's bounding box, and tests it against each record's bounds in turn.
- `scan_records_in_region`: Writes two fixed control values and a clear word, then walks a list of records.
- `load_target_and_advance_phase`: Copies a target value from the input record into the object state, sets a flag, increments the object's phase, and clears a timer field.
- `copy_plane_block_to_buffer`: Copies an eight-row block of four-plane words from one buffer into a second buffer, 40 bytes per row, with plane spacing of 2000 words, after a helper call.
- `dispatch_by_code_table_entry`: Returns at once for a zero code.
- `call_handler_for_code_group`: Calls one of two handlers from a table, choosing the first when the code is twelve or twenty-four and the second otherwise.
- `call_fixed_table_handler`: Calls the handler stored at one fixed offset in a pointer table, with no conditions.
- `call_handler_at_offset`: Calls the handler at the table offset given in the data register.
- `call_positioned_handler_from_record`: Looks up a handler through a pointer in the object record and calls it with the record's position field added to a base value.
- `call_handler_from_pending_entry`: Calls a handler taken from the pending entry, passing that entry's offset added to a base value.
- `activate_object_and_record_position`: Resets a counter, and when the object is active it points at the matching record and sets a mode value from the input.
- `build_glyph_list_from_text`: Copies a text string up to a colon separator into a buffer and measures it.
- `advance_record_cycle_and_lookup`: When the object is active it advances a small cycle index stored in the record by the input value, wrapping back to zero above four.
- `resolve_status_string_length`: Selects a status string based on a phase byte and calculates its length.
- `toggle_flag_and_lookup_key`: When the object is active it toggles a flag byte in the record.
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
- `repeat_helper_twenty_times`: Clears a state flag, calls a helper twenty times in a loop, and then restores the flag.
- `call_three_helpers_in_order`: Calls three helper routines one after another and returns the value passed through.
- `call_two_helpers_in_order`: Calls two helper routines one after another and returns the value passed through.
- `call_one_helper_passthrough`: Calls one helper routine and returns the value passed through unchanged.
- `dispatch_drawing_tasks`: Calls two separate routines to queue parameter sets for memory-mapped drawing operations.
- `queue_draw_parameters`: Calls a routine to prepare and queue four sets of parameter words for a memory-mapped drawing operation.
- `forward_helper_call`: Calls a single helper routine and returns its result unchanged.
- `call_helper_return_data_regs`: Calls one helper routine and returns the two data register values that were passed in.
- `call_helpers_with_saved_field`: Saves a field in the object state, sets it to a value taken from the address register, and calls two helpers.
- `call_indexed_handler_table`: Calls one entry of a pointer table, selected by the value in the data register and stepped in groups of four bytes.
- `toggle_flag_and_draw_text`: Toggles a flag in the object record while it is active, and looks up a matching key when the record's sentinel is set.
- `select_and_draw_label_text`: Chooses one of two text strings from the program data according to a flag in the record, skips leading spaces, and builds the glyph pointer list needed to draw it.
- `draw_fixed_label_text`: Measures a fixed text string from the program data, builds a glyph pointer for each character, and positions the string by its accumulated width.
- `format_and_draw_text_buffer`: Writes a fixed character and a terminator into a text buffer, skips leading spaces, and builds the glyph pointer list for the resulting string, positioned by its accumulated width.
- `draw_text_from_pointer`: Measures a text string passed in through the address register, builds a glyph pointer for each character, and positions the list by its accumulated width.
- `update_status_display_string`: Selects a status string based on a phase byte and calculates its length.
- `draw_status_label_text`: Chooses a status string according to a phase byte in the record, using a fixed label for phases zero and four.
- `draw_flag_text_glyphs`: Draws a text label chosen by the input value: a fixed label for one code, and otherwise a short two-character string written into the buffer.
- `draw_two_char_buffer_label`: Writes a two-character label into a buffer at the record, then builds the glyph pointer list for it, positioned by its accumulated width.
- `frag_tst_beq_move_bmi_lsl_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then tests the memory at an offset from a5, then branches if the last result was negative, then copies 2 to d2, then shifts d0 left by 1, then jumps to another point in the code.
- `update_score_display`: Updates a score value in a global variable, multiplies it by 2000, and prepares text rendering data for display.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_bchg_jsr_bne_lea_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then flips bit 0 of the memory at an offset from a2, then calls dispatch_by_code_table_entry, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `update_render_flags`: Tests a global variable and conditionally modifies a flag byte at offset 43 of a structure, then checks another global variable and updates a counter at offset 34 of the same structure.
- `frag_tst_bmi_move_andi_beq_clr_bra`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was negative, then copies the memory at an offset from a2 to d7, then masks d7 with 1024, then branches if the last result was zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `process_text_rendering`: Reads text data from a global structure, calculates a checksum, and performs bit manipulation on graphical buffers based on character data and the calculated checksum.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `process_helper_result`: Updates a global variable with the result from a helper routine, clears a flag if the result matches the variable's value, and calls another routine with updated data.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_cmp_beq_rts`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_move_bra_6`: Short code fragment that copies 1 to d0, then jumps to another point in the code.
- `update_record_entry`: Updates a record entry by modifying a global structure, testing conditions based on a2's contents, and performing bit operations on a global variable before returning.
- `frag_jsr_tst_bne_lea_bra`: Short code fragment that calls dispatch_by_code_table_entry, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_move_tst_beq_cmp_bne_bra`: Short code fragment that copies the memory at a2 to d0, then tests the memory at an offset from a5, then branches if the last result was zero, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then copies 65535 to the memory at an offset from a5 (2 times in a row), then jumps to another point in the code.
- `frag_tst_bmi_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was negative, then copies the memory at an offset from a5 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_beq_bra`: Short code fragment that copies the memory at an offset from a5 to d2, then compares d2 with the memory at a2, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a5, then copies d2 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_movem_lea_move_jsr_cmp_bne_addq_br`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a6 into a0, then copies 50 to d0, then calls dispatch_by_code_table_entry, then restores saved registers from the stack, then compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then adds 4 to d1, then jumps to another point in the code.
- `update_collision_mask`: Updates a collision mask entry based on object properties and performs bit manipulation on a global structure.
- `frag_jsr_tst_bne_lea_bra_2`: Short code fragment that calls dispatch_by_code_table_entry, then tests the memory at an offset from a2, then branches if the last result was not zero, then loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_lea_bra_4`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then jumps to another point in the code.
- `frag_tst_beq_move_andi_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then masks d0 with 1024, then branches if the last result was zero, then copies 11999 to the memory at an offset from a2, then jumps to another point in the code.
- `initialize_projectile_2`: Initializes projectile data by copying values from a structure, setting specific flags and coordinates, then calling a record chain walker routine.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `initialize_projectile`: Initializes projectile data by copying values from a structure, setting specific flags and coordinates, then calling a record chain walker routine to process the projectile's state.
- `frag_movea_cmpi_bcs_bra`: Short code fragment that copies the memory at an offset from a5 to a2, then compares the memory at a2 with 9600, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_move_cmpi_bne_bra`: Short code fragment that copies 1024 to the memory at an offset from a2, then copies the memory at a0 to the memory at an offset from a2, then compares d0 with 0, then branches if the last result was not zero, then copies 26 to d0, then jumps to another point in the code.
- `initialize_fragments`: Copies data from a source structure to a destination structure, initializes several fields including counters and flags, and performs arithmetic operations on a value at offset 90 of the source structure before calling a transfer record enqueue routine.
- `frag_lea_move_jsr_movem_ext_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies 50 to d0, then calls enqueue_transfer_record, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then sign-extends d0, then jumps to another point in the code.
- `frag_lea_move_jsr_movem_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies 50 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `check_and_set_flag`: Tests a global variable, branches if zero, loads a word from a structure, performs bitwise operations on the loaded value, and sets a byte in the structure based on the results.
- `frag_lea_move_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies 40 to d0, then calls another routine, then returns.
- `format_signed_number_text`: Takes the absolute value of the input number and writes it as decimal text.
- `clear_text_buffer_and_draw`: Writes a terminator at the start of a text buffer, then builds the glyph pointer list for the record's text, positioned by its accumulated width.
- `format_number_field_text`: Takes a number from one field of the record, corrects its sign, converts it to decimal text in a buffer, and builds the glyph pointer list for drawing it.
- `frag_tst_beq_movem_move_jsr_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 1 to d0, then copies 6272 to d1, then copies 80 to d2, then calls format_signed_number_text, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `format_record_count_text`: Formats a count field from the record as decimal text, with the sign corrected first.
- `format_signed_field_text`: Formats a signed field from the record as decimal text.
- `format_record_value_text`: Takes a value from a second field of the record, corrects its sign, and converts it to decimal text in a buffer.
- `frag_tst_beq_movem_move_jsr_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 2 to d0, then copies 6272 to d1, then copies 82 to d2, then calls format_signed_number_text, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `frag_tst_beq_movem_move_jsr_bra_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 3 to d0, then copies 256 to d1, then copies 88 to d2, then calls format_signed_number_text, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `frag_tst_beq_movem_move_jsr_bra_4`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then saves registers on the stack, then copies 5 to d0, then copies 96 to d1, then copies 94 to d2, then calls format_signed_number_text, then restores saved registers from the stack, then copies the memory at an offset from a2 to d0, then jumps to another point in the code.
- `process_table_entries_until_end`: Walks table entries by an offset, copying fields from each entry into the state until an end marker.
- `draw_bit_pattern_and_digits`: Toggles one bit in a bitplane byte, sets several bytes of a screen pattern, and writes up to three decimal digits of a value into a text buffer.
- `write_three_digit_value`: Writes a value as decimal digits into a text buffer, skipping leading digits that are zero, and updates a few screen bytes first.
- `write_decimal_digits`: Writes an unsigned value as decimal digits into a text buffer, skipping leading zero digits and always writing at least a units digit.
- `write_one_or_two_digits`: Writes a value as one or two decimal digits into a text buffer, writing a tens digit only when the value is above nine.
- `draw_text_centred_in_field`: Measures a text string from the address register, builds a glyph pointer for each character, and positions the list centred in a field using the accumulated glyph width.
- `render_glyph_list_to_bitplanes`: Draws a list of glyphs into four-plane screen memory.
- `draw_glyph_list_with_shift`: Draws a fixed number of glyphs from a list into four-plane screen memory, shifting each glyph's rows by a horizontal sub-byte offset and combining them into the planes.
- `render_glyph_strip_bitplanes`: Draws a strip of glyph rows into four-plane screen memory, counting down a glyph count and shifting each row by its offset before combining it with the planes.
- `return_immediately`: This routine is empty and performs no operations before returning.
- `refresh_grid_cell_cache`: Converts the object's coordinates into grid cells by dividing by a fixed scale.
- `update_edge_span_deltas`: Calculates and stores coordinate deltas for edge spans by performing fixed-point arithmetic and scaling based on object properties.
- `calculate_polygon_vertex_offsets`: Calculates and stores scaled vertex coordinates for a polygon by applying fixed-point multiplication to distance and slope values.
- `refresh_grid_cell_cache_2`: Converts the object's coordinates into grid cells by dividing by a fixed scale.
- `build_pairwise_range_table`: Fills a fifteen-by-fifteen table with projection values for pairs of entries from two lookup tables.
- `fill_handler_grid_with_checks`: Fills the same fifteen-by-fifteen grid as its neighbour, with extra checks on each cell before the handler pointer is stored.
- `draw_column_fill_lines`: Draws vertical fill lines into the planes for each column that has a valid start, writing a fill value upward with a 40-byte stride, and returns a short result.
- `mark_visible_edges`: Walks an edge list of three endpoint pairs and marks a slot as visible when the endpoints fall inside the clip area.
- `order_pair_and_test_flags`: Orders two coordinate values, then checks flag table entries at both ends to decide whether the edge is visible, returning a 32-bit value.
- `clip_edge_to_window`: Clips a line edge against a window by computing the intercept from halved deltas and storing the clipped endpoints.
- `order_pair_and_call_helper`: Orders two 16-bit values so the smaller comes first, then calls a helper and returns both values packed into one result.
- `build_row_offset_table`: Fills a table of two hundred words with the byte offset of each screen row, stepping forty bytes per row.
- `poll_input_and_move_object`: Increments a frame counter and reads the fire-button and secondary-button registers.
- `update_display_state_with_dma`: Updates the frame's display state by recording the current fire value and advancing the phase counter while fire is active.
- `advance_phase_modulo_ten`: Sets a record field from a table indexed by the input value, negating a second field for one specific input.
- `update_entity_animation_state`: Increments an animation frame counter and updates entity position and attribute structures based on specific state conditions.
- `update_record_near_point`: Searches a list of records for the first active one whose stored position lies within a small box around the input point.
- `update_state_table_entry`: Looks up an entry in a state table using a 16-bit index, updates its fields through helper calls, and returns.
- `load_table_pair_into_state`: Loads a pair of 32-bit values from a table entry chosen by an index into fixed state fields, then calls a helper.
- `copy_word_block_between_pointers`: Copies a block of 32-bit words between buffers selected by pointers.
- `copy_sprite_entries_from_list`: Reads a list of display entries terminated by a negative word.
- `populate_entity_data_list`: Iterates through a source data structure to populate an array of entity records with positional, attribute, and sprite-related information.
- `populate_entity_attribute_structures`: Iterates through a list of data entries to extract coordinate, sprite, and property information into a series of target structures.
- `populate_entity_records`: Iterates through a source list to extract coordinate, property, and attribute data into a destination table of records.
- `claim_empty_record_slots`: Walks sixteen records of 96 bytes each and sets a word field to the input value in every record whose field is zero, so every free record is claimed.
- `walk_record_chain_for_mask`: Walks a chain of records linked by a relative offset, stopping at the first record whose mask word passes the flag test.
- `search_linked_list`: Traverses a linked list of structures to find a node that matches specific bitmask and value criteria.
- `scan_masked_linked_entries`: Alternate entry of the masked list scan, stepping through the list with a different link offset.
- `setup_blitter_copy_registers`: Writes mask words, a control word, and address and modulo values to the blitter registers from state fields, then calls a helper.
- `setup_blitter_source_registers`: Writes mask words, control words, and source address and modulo registers for the blitter from state values, then returns.
- `compute_column_bit_mask`: For an x coordinate inside the range of minus fifteen to 319, computes a shift value and a bit mask for one column.
- `compute_column_bit_mask_alt`: Works like its neighbour for an x coordinate inside the range of minus fifteen to 319, but stores the computed mask and shift in alternate words.
- `populate_blit_parameter_structures`: Calculates memory offsets and bitmask values based on a global index to populate a series of data structures.
- `populate_blit_parameter_structures_2`: Calculates memory offsets and color data based on a global index and populates a series of data structures in a loop.
- `compute_column_bit_mask_alt_2`: For an x coordinate inside the range of minus fifteen to 319, computes a shift value and bit mask for one column.
- `setup_blitter_column_copy`: Programs the blitter registers for copying one column of tiles, setting mask words, modulo, address and control values.
- `setup_blitter_four_pass_fill`: Runs a four-pass loop that writes constant values and all-ones masks into a table, calling helpers between passes, after setting a base pointer from the state.
- `queue_clipped_blit_sequence`: Computes a start offset from a state value, using a default when that value is negative.
- `queue_fixed_blit_sequence`: Sets fixed start offset and size words, then runs four blit passes, advancing one bitplane per pass and waiting for the blitter before each start.
- `queue_two_stage_blit_sequence`: Issues one blit with a first set of offsets, then runs the four-pass blit loop with a second set of offsets.
- `queue_scaled_blit_sequence`: Sets the start offset and size words from a state value, runs one blit, then runs the four-pass loop with offsets computed from the same value.
- `setup_blitter_four_pass_copy`: Runs a four-pass loop that writes the blitter mask words, control word and address registers, calling a helper between passes.
- `render_tile_rows_to_screen`: Walks a range of tile columns and rows between two bounds, calling helper routines to draw each cell into the screen buffer.
- `render_graphics_frame`: Performs complex graphics operations including buffer swapping, line span table construction, and timing synchronization for frame rendering.
- `copy_planes_and_clear_rows`: Copies a block of four-plane screen data from one buffer into four working planes, then fills a band of rows with all-ones words.
- `swap_buffers_after_vblank`: Swaps the two buffer pointers stored in the object record and marks the record as updated.
- `copy_planes_back_to_buffer`: Copies 1280 longwords from four separate plane buffers back into the interleaved destination image.
- `fill_checkerboard_mask_rows`: Clears a block of ten longwords in the state block, stores a value looked up from a table, and fills a region of rows with alternating checkerboard words.
- `compute_clipped_viewport_bounds`: Chooses one of two layout presets from a mode flag, then clamps the stored x and y position into the range allowed by that preset.
- `update_object_list_offsets`: Resets two list-head fields, then walks a linked list of object records in two passes.
- `turn_angle_toward_target`: Turns a record's current angle toward a target angle by a speed-limited step, taking the shorter path and wrapping at a full 360-degree circle.
- `advance_subpixel_position_by_table`: Multiplies a signed table value by a scale factor for each axis, adds the integer part to the record's position and stores the masked remainder as a sub-pixel byte.
- `run_sixteen_step_division`: Takes the absolute differences between an input point and the record's position, then runs a sixteen-step shift-and-subtract loop that produces a fixed-point ratio of the two.
- `perform_fixed_point_division`: Calculates the quotient and remainder of two values using a loop-based division algorithm.
- `compute_angle_to_target_vector`: Same angle computation as the neighbouring entries: it works out the angle from a record's position to a target point with an iterative shift-and-add approximation and applies quadrant correction from the sign flags.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (andi.b, movea.l, or.b) and then falls through into the code that follows, with no return of its own.
- `render_masked_spans_to_planes`: For each row, walks a list of horizontal spans and ORs table-driven mask bits into accumulators, then writes three bitplane words per column.
- `render_spans_to_four_planes`: For each row, walks a list of spans, builds four plane accumulators from table masks, and writes each finished byte into four bitplanes.
- `build_line_span_table`: Steps a fixed-point line from one end to the other, writing an index and an accumulated position into a list for each step.
- `select_target_index_for_update`: Checks whether the object's current entry has changed since the last call.
- `select_target_index_reset`: Clears the change flags, then returns the current entry index when it has changed.
- `check_target_status_code`: Returns zero for an entry with no status, the status code from the entry when a shared condition is met, and a fixed code otherwise.
- `resolve_target_status_value`: Retrieves a status value from a target object's data structure, accounting for nested or indirect references.
- `check_target_status_flags`: Reads the entry's status from one of two sources and returns zero when it is empty.
- `execute_null_call`: This routine is empty and performs no operations.
- `start_target_sequence_from_table`: When the entry's status is nonzero and the state allows it, scans a table for an entry whose code is not six.
- `initialize_target_sequence`: Checks specific status flags and global conditions to determine if a new entry should be initialized.
- `nop_routine`: This routine is empty and performs no operations.
- `reset_sequence_phase_flag`: Clears one word in the object state, which resets the sequence phase flag, and returns.
- `enqueue_transfer_record`: Stores the next input item into a free entry of a table of up to 32 twelve-byte records and gives it the next sequence number.
- `advance_sequence_state_machine`: Runs a four-phase sequence.
- `render_text_row_to_bitplanes`: Draws a null-terminated text string into four-plane screen memory one character cell at a time.
- `format_long_as_decimal`: Converts a 32-bit value into decimal text by repeated subtraction against a table of powers of ten.
- `format_and_update_display_buffer`: Converts a sequence of integers into a decimal string representation within a buffer, handling negative signs.
- `render_text_to_bitplanes_2`: Iterates through a string of characters to write pixel data into bitplanes.
- `tick_timed_record_scan`: Subtracts a speed-scaled amount from a timer and, when the timer falls below its threshold, lowers the threshold and runs a record search with a mask.
- `update_state_and_scan`: Decrements a value in a structure and, if it falls below a threshold, performs a series of state updates and enters a loop that iterates through a list of short values, negating the first negative value found.
- `scan_entries_negating_first_negative`: Scans eight word entries for the first negative value, negates it, and calls the update helper until the record's flag shows the search is complete.
- `resume_negated_entry_scan`: Continues from the entry after the current one, negating the next negative value it finds.
- `store_state_values_and_return`: Stores three input values and one trailing value into the object state fields, then returns.
- `return_immediately_2`: This routine is empty and performs no operations before returning to its caller.
- `return_immediately_3`: This routine performs no operations and returns to its caller immediately.
- `build_eight_variant_sequence_tables`: Copies 25 two-word entries from a staging table into a buffer, then builds eight variants of that buffer by selecting each source value or a transformed value depending on the variant index.
- `copy_background_planes_to_screen`: When the object's flag is set and the mode is clear, it copies a four-plane background block into the screen buffer, writing each plane at its own fixed offset.
- `add_decimal_digits_to_text_2`: Adds an eight-digit decimal table to the eight-character text at the pointer, carrying from the least significant digit and rewriting each character.
- `subtract_decimal_digits_from_text`: Subtracts an eight-digit decimal table from the eight-character text in place, carrying a borrow into the next digit.
- `unpack_picture_to_four_planes`: Expands packed picture bytes into four bitplanes row by row, handling odd-byte alignment and an optional inverted, scrambled mode.
- `wait_for_fire_button_cycle`: Polls the fire-button and second-button bits in the hardware input registers until the fire bit reads pressed with the second button set.
- `update_hit_flags_in_slice`: Advances a frame counter and walks the object list in time slices, selecting records by a phase value.
- `select_record_and_fill_buffer`: Marks the record as selected when it is the current one, copies its identifier and fills a 180-byte buffer with ones.
- `insert_record_into_sorted_list`: When a record is at the end of its list, saves the list state and finds the sorted position for its key.
- `search_list_for_matching_record`: Searches the record list for the current selection key by stepping through records with their offset field.
- `draw_rotated_sprite_blit`: Chooses a frame from the object's angle, computes a source offset, and waits for the blitter.
- `find_record_in_proximity_box`: Returns the record's flags if it is already finished or selected.
- `reselect_finished_record`: When the record is marked finished, runs one step of the list scan in a specific mode.
- `animate_marker_entries_in_planes`: Runs a short countdown for the current selection, and while it is active it updates a table of up to eight three-byte marker entries.
- `fill_free_slots_from_table`: Fills up to eight free slots in a pending list with entries from the object's table.
- `update_nearby_object_damage`: Walks the object list and, for each record within 64 units of the current target, reduces its energy value and bumps its hit counters.
- `advance_object_state_timers`: Walks the object list and advances each record's timer and state byte through a set of thresholds.
- `clear_matched_pending_ids`: Compares the input identifier with two pending identifiers.
- `call_five_helpers_in_order`: Calls five helper routines one after another and returns the value passed through.
- `repeat_helper_until_zero`: Calls a helper repeatedly, calling a second helper after each call, until the first helper returns zero.
- `walk_flagged_record_list`: Walks a list of records that ends with an all-ones marker.
- `advance_pseudorandom_seed`: Advances a 16-bit pseudorandom seed by multiplying it by 125 and reducing the result modulo 65521, then returns.
- `append_list_entry_with_bounds`: Adds an entry to a list of bounding boxes.
- `reset_list_terminator`: Writes an all-ones terminator at the list's current end and moves the list pointer past it.
- `initialise_record_from_table_entry`: Fills a new record from a table entry.
- `finish_record_initialisation`: Copies the remaining attributes from the source record and sets the default state values.
- `return_passthrough_value`: Returns the value passed in without changing anything.
- `request_transfer_in_mode_two`: Writes a transfer request block with mode two and a control value with its top bit set, then calls a helper to carry it out.
- `call_mode_five_helper`: Sets the search mode to five with a fixed mask, calls the search helper once, and returns the value passed through.
- `call_helper_passthrough_value`: Calls one helper routine and returns the values passed through, with no change in either branch of the check.
- `find_first_unflagged_list_entry`: Issues a request block to a helper, then walks a list of values ended by a sentinel.
- `initialize_data_structure`: Stores a value from a memory location into a structure and initializes several fields with constant values.
- `return_immediately_4`: This routine performs no operations and returns immediately to its caller.
- `return_from_subroutine`: The routine is empty and performs no operations before returning.
- `store_two_longs_in_record`: Copies the D4 and D5 register values into two 32-bit fields of the record addressed by D2, 56 and 60 bytes in.
- `increment_global_byte_by_index`: Adds one to a byte of the global array selected by the D0 word index.
- `update_entry_table_proximity`: Walks a fixed table of 64-byte entries, skipping invalid or flagged ones, and calls per-entry update routines for active entries.
- `scan_entries_for_proximity`: Walks the same entry table and applies a per-entry flag test, then a proximity test with a 5000-unit limit.
- `mark_targets_in_range`: Clears a status bit on every table entry, then walks up to 100 target indices.
- `resume_target_range_scan`: Continues the target-list walk from the current position with the same validity, range and counter checks, overwriting invalid list slots with -1.
- `advance_target_range_scan`: Steps to the next target-list slot and returns when the count runs out.
- `update_entry_status_flags`: Copies a status bit from the entry's flag word into an active-state bit, and sets a further state bit according to two other flags.
- `stub_return_only`: Returns immediately without touching any state, so it is an empty handler.
- `store_value_in_free_slot`: Searches a 100-entry signed word table for the first negative (free) slot and stores the D0 value there.
- `tiny_move_movea_rts`: Small routine of 3 instructions that copies (a7)+ to d1, then copies (a7)+ to a0, then returns.
- `commit_entry_position_or_candidate`: Sets a state byte from the entry's flags, then either copies pending coordinates into the current ones and sets a settled flag, or, when a candidate flag is set, picks the candidate with the lowest key and clears its search flag.
- `choose_lowest_key_candidate`: Walks a candidate list for the entry with the lowest key and records it on the entry.
- `compute_scaled_squared_distance`: Takes the absolute x and y differences between two points, divides each by 1000, and returns the sum of their squares.
- `check_entry_action_cooldown`: Compares the time since an entry was last stamped with a threshold picked by a type byte.
- `try_assign_target_against_limit`: Checks a candidate's value against the limit in the data register.
- `compare_value_to_constant`: Compares the low word of the data register with the value 69 and returns either way, so the comparison has no effect.
- `select_highest_ranked_slot`: Scans a nine-slot pointer list for the largest value among three ranked fields of ordinary entries or a fourth field of flagged entries, records a pointer to the winning field, and calls two routines when a winner exists.
- `resume_highest_ranked_selection`: Continues the same ranked selection over the remaining slots from a given position, then calls two routines if a winner was recorded.
- `find_minimum_key_match`: Walks a linked list until its null terminator, keeping the entry with the smallest key that matches a stored code value, and stops early when a flag test passes.
- `scan_list_for_lowest_key`: Walks a linked list and tracks the lowest key among entries whose code matches a stored value, stopping early when a flag test passes.
- `initialise_scan_cursor`: Stores the current position in the object and sets four status words to fixed constants, then walks a list comparing values until the list end is reached.
- `return_void`: This routine performs no operations and returns immediately.
- `walk_word_list_subtracting`: Walks a list of words from a start pointer, subtracting each stored word from a value taken from the object's list head, and returns once the value reaches zero or goes negative.
- `record_event_in_free_slot`: Places a value into the first free slot of one of two small tables.
- `relink_and_compact_entry_table`: Updates each entry's link to its next position and clears child slots that are marked finished.
- `relink_entry_table_from_position`: Performs the same relinking and compaction as the full table routine, but its first pass starts from a given pointer rather than the start of the table.
- `advance_entry_or_compact_table`: Walks the entry table, clearing finished child slots and advancing each entry's link.
- `select_adjacent_grid_cell`: Looks up an entry's cell in a 6000-unit grid table and picks the neighbouring cell nearest the target coordinates, returning scaled grid coordinates for that cell.
- `convert_grid_cell_to_coordinates`: Converts two grid cell indices in D0 and D1 to world coordinates by multiplying each by 6000, with the first also offset by one more cell.
- `find_nearest_rectangle_to_point`: Scans a table of rectangles whose size is given in its header and computes the squared distance from a point to each rectangle's nearest edge.
- `scan_rectangles_for_nearest_edge`: Continues the rectangle scan from a given rectangle, measuring squared distance to each rectangle's edges and remembering the nearest one.
- `scan_rectangles_for_nearest_point`: Another variant of the nearest-rectangle scan, starting from a given rectangle pointer and updating the nearest-match globals when it finds a closer rectangle.
- `map_type_index_to_code`: Returns a fixed code for three special type values.
- `read_table_word_by_index`: Returns the word stored in the global table at the offset given by D0.
- `tick_timer_with_link_swap`: When an object's timer has come due, swaps its link field with another value and runs helper checks, possibly decrementing a shared count.
- `refresh_cached_slot_value`: Returns a cached value if it was refreshed less than 200 ticks ago.
- `test_point_in_rect_discard`: Tests whether the point in D4 and D5 lies inside the rectangle at the record pointed to by A0, but the result is discarded and the routine returns in every case.
- `trigger_pending_action_once`: Sets a flag, and when the object's pending counter is negative it triggers an action using a per-slot table value and resets the counter to zero.
- `clear_flag_and_trigger_action`: Clears the flag, then triggers the same pending action as the sibling routine when the counter is negative, and resets the counter to zero.
- `trigger_table_action_if_pending`: When the object's pending counter is negative, it sets a flag and triggers an action using a value from a per-slot table at the given base, then resets the counter to zero.
- `check_and_reset_value`: Checks if a short value at a specific offset is negative, and if so, sets a global byte to one and calls another routine twice before resetting that offset to zero.
- `store_scaled_slot_table_value`: Looks up a byte in a five-byte-stride table for the object's current slot, doubles it, and stores the result in a global word.
- `store_scaled_previous_slot_value`: Stores a byte from the previous slot's table entry, scaled by another value, into a global word.
- `compute_weighted_chain_score`: Computes a weighted score from table bytes for the current slot, the summed values along a linked chain, and a ratio of accumulated totals.
- `compute_weighted_chain_score_alt`: Performs the same score computation as its sibling, but stores the chosen value in a separate global slot.
- `compute_index_from_divided_value`: Divides the data register value by a byte from the record, clamps the result at 12, and stores it unless it is the no-value marker.
- `initialise_alt_scan_record`: Stores the current position in the object's scan record and sets four status words to constants.
- `pass_through_after_call`: Calls one routine and then returns the D0 and D1 register pair unchanged on both branches, so it has no visible effect of its own.
- `increment_flag_selected_counter`: Chooses a counter array, either a default or one from a matching list entry, and increments the byte selected by a bit field in the entry's flags.
- `increment_category_counter_in_table`: Increments the per-category counter in the table at the pointer, choosing the category from the lowest set bit of a flag field.

### strikeiv.prg

- `run_music_player_main`: Program entry point: sets the task priority, initialises the music player, installs the interrupt, waits for the end signal, then restores the interrupt and shuts the music player down.
- `Wait_For_End`: Polls the CIAA_PRA register and returns as soon as the fire bit reads low.
- `Set_Irq`: Writes a fixed sequence of values to the CIA-B control and interrupt registers, sets the timer high and low bytes, and stores the interrupt handler address.
- `Return_Irq`: Writes a fixed value to the CIA-B interrupt control register, restores a saved word, and writes a small fixed value to the DMA control register.
- `Set_Task`: Calls the Exec library to find the current task, then calls it again to set that task's priority.
- `New_Interupt`: Interrupt handler that touches the interrupt request register and calls the music playback routine.
- `mt_init`: Initialises the ProTracker music replay: reads the song's pattern order table, sets up the sample pointers and resets the song position.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `mt_music`: ProTracker music replay tick, called once per frame: advances the song and feeds new notes and effects to the four Paula audio channels.
- `mt_wait`: Contains an empty loop that never exits, so it never returns.
- `mt_nonew`: Runs the per-channel command routine for each of the four channels, then steps the song position forward, wrapping at 128 and reloading a stored value when it matches.
- `mt_playvoice`: Reads the next four-byte note entry for one audio channel, loads its sample, period and volume from tables, and applies the effect command: position jump, pattern break, speed change, or volume set.
- `mt_noloop`: Advances one channel's note state for a non-looping sample, sets its sample pointer and volume, and dispatches the effect command to the portamento, stop or speed and volume handlers.
- `mt_stopsound`: Applies a channel's effect command from its effect nibble: fine volume, pattern break, position jump, speed change or volume set.
- `mt_setport`: Sets a channel's portamento target from its note period and direction flag, then applies the same effect dispatch as the other channel handlers.
- `mt_clrport`: Zeroes the channel's portamento speed word.
- `mt_port`: Applies one portamento step to a channel's period.
- `mt_port2`: Performs one portamento step on a channel's period without latching a new speed, moving toward the target and writing the result out.
- `mt_sub`: Subtracts the D0 amount from a channel's period, clamps at the target value, and writes the result to the output period.
- `mt_vib`: Applies one vibration step.
- `mt_vib2`: Applies one vibration step using the depth already stored for the channel, adding the sine offset to the period and advancing the phase.
- `mt_vibsub`: Writes the difference between two inputs to the channel's output period, then advances the vibration phase by the upper nibble of the depth byte.
- `mt_arp`: Selects an arpeggio note by searching the period table for the first period not below the channel's base period, then offsetting it by a nibble of the effect byte.
- `mt_arp2`: Performs the same period search as the arpeggio routine, using only the low nibble of the effect byte as the offset.
- `mt_arpfound`: Writes the period table entry at the located index, offset by the D0 amount, to the channel's output period.
- `mt_normper`: Copies the channel's base period to its output period without changing any state.
- `mt_com`: Dispatches a channel's effect command by its effect nibble to the arpeggio, portamento, vibrato, volume slide or set-volume handlers and returns the resulting value.
- `mt_portup`: Lowers the channel's period by its slide amount, clamps it at the minimum period of 113, and writes it to the output period.
- `mt_portdown`: Raises the channel's period by its slide amount, clamps it at the maximum period of 856, and writes it to the output period.
- `mt_volvib`: Runs a vibration step and then a volume slide.
- `mt_volport`: Runs a portamento step and then a volume slide.
- `mt_vol3`: Lowers the channel's volume by the low nibble of its effect parameter, floors it at zero, and writes it to the output volume.
- `mt_com2`: Applies the effect commands that do not slide pitch: filter, pattern break, position jump, speed and set volume.
- `mt_filter`: Sets bit 1 of the global mirror of the CIAA_PRA register from the low bit of the effect parameter.
- `mt_pattbreak`: Sets the song position variable to 1, the value used to request a pattern break.
- `mt_songjmp`: Sets the song position variable to one less than the effect parameter.
- `mt_setvol`: Clamps the effect parameter to a maximum of 64 and stores it as the channel's volume and output volume.
- `mt_setspeed`: Sets the playback speed from the effect parameter, clamped to a maximum of 31 and raised to 1 when it is zero.
- `mt_speed`: Small routine of 1 instruction that adds 0 to d0.
- `mt_songpos`: Updates a global variable representing the current position within a music track.
- `mt_samplestarts`: This routine is called during the initialization phase to set up the starting parameters for audio samples.
- `mt_voice1`: This routine is called by music management functions to initiate a specific voice or sound sample playback.
- `mt_voice2`: Performs a bitwise OR on a byte in a register and checks if the result is negative.
- `mt_voice3`: Performs a bitwise OR operation on a byte from a register with a constant and checks the result against zero.
- `mt_voice4`: Modifies a byte value by performing a bitwise OR operation with a constant.

### sf.prg

- `start_program_main_loop`: Program entry point: stores initial pointers and values in globals, calls several setup routines, then loops forever calling two routines.
- `read_file_and_close_libraries`: Opens a DOS file, reads from it, closes the file, and closes the library.
- `write_file_and_close_library`: Opens a DOS file and writes to it when the open succeeds, then closes the file and the library.
- `open_dos_library`: Opens dos.library through Exec's OldOpenLibrary and stores the returned base in a global.
- `fetch_io_error_and_close`: Reads the DOS I/O error code, closes the file handle and the library, and returns a failure value.
- `open_dos_file`: Opens a DOS file using a library function, checks for errors, and stores the file handle in a global variable before returning.
- `frag_movem_move_movea_jsr_tst_beq_jmp_3`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then copies 636 to d2, then calls fetch_io_error_and_close, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `install_copper_and_mask_vblank`: Forbids task switching and opens the graphics library.
- `handle_audio_channel_interrupts`: Interrupt handler that checks the request bits for the first two audio channels in the interrupt request register.
- `count_flagged_interrupt_event`: When bit 5 of the D0 value is set, restores a saved pointer, calls a routine and increments a counter.
- `fill_table_words_and_pause`: Fills eight entries of a four-word table with two fixed words, then waits through a nested countdown loop.
- `wait_for_interrupt_then_enable`: Polls the interrupt request register until bit 5 is set, then writes the value that re-enables that same interrupt bit in the interrupt-enable register.
- `split_bitplane_addresses_into_words`: Splits a 32-bit buffer address into high and low words, and stores the pointer pairs for four bitplanes spaced 8000 bytes apart, ready for the display hardware to read.
- `execute_indirect_call`: Calls a function through a pointer retrieved from a memory location.
- `release_task_switching_lock`: Calls Exec's Permit routine to re-enable task switching, then returns the register pair unchanged.
- `forbid_task_switching_2`: Calls Exec's Forbid routine to disable task switching and returns the register pair unchanged.
- `run_routine_from_jump_table`: Gets a selector value from a library call.
- `restore_copper_and_write_output`: Restores the saved copper list pointer through the graphics library, then writes a short text to the DOS output stream.
- `empty_routine`: This routine is empty and contains no executable instructions.
- `write_eight_digit_characters`: Converts a 32-bit value into eight characters by mapping each four-bit nibble through a lookup table.
- `deinterleave_image_into_bitplanes`: Copies a four-plane image from a staging buffer, skipping a 128-byte header, into four separate bitplane buffers by moving one word from each of four interleaved positions per step across 4000 words.
- `copy_image_planes_to_buffer`: Performs the same plane copy as its neighbour without the leading helper call.
- `allocate_display_buffers`: Allocates a block of memory through the exec library and stores its base address.
- `free_frame_buffer_block`: Frees the memory block through Exec's FreeMem routine and stores the returned value in the block pointer global.
- `load_strikeiv_program_file`: Runs two helper routines around a call into the DOS library, then closes the library.
- `unpack_lzss_stream`: Decompresses an LZSS-style stream into a buffer.

### Strikefleet (1987)(LucasArts)[a].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
