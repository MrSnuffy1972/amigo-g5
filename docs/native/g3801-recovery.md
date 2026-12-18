# Game 3801 (gfl championship football (1986)(activision)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03801). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901138 top-level bytes in 29 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 538 of 538 named (48 author symbols), 538 of 538 described (199 by rule, 267 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 9964 of 9964 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 3584 bytes, 3 functions |
| Independent decoder cross-check (Ghidra against capstone) | 18385 of 18385 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 415597 |
| code | 66364 |
| data | 144555 |
| padding | 6846 |
| unused | 267776 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| GFL Championship Football (1986)(Activision).adf:football | 223 | 18258 | 533 |
| GFL Championship Football (1986)(Activision).adf:bootblock | 1 | 10 | 1 |
| GFL Championship Football (1986)(Activision).adf bytes 827904-830464 (code never loaded by a reference run) | 1 | 70 | 2 |
| GFL Championship Football (1986)(Activision).adf bytes 888832-889856 (code never loaded by a reference run) | 1 | 43 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf: file sth (header 52128 bytes, blocks hold 17568): its blocks are judged as raw blocks outside the filesystem
- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf:whistle: high-entropy data file (7.74 bits/byte), classified as packed data
- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf: bytes 827904-830464 look like code no run loaded: recovered position-independently (load address unknown)
- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf: bytes 888832-889856 look like code no run loaded: recovered position-independently (load address unknown)
- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf: 2 logged loads cover 3584 bytes of the image
- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf: blocks 964-964 (bytes 493568-494080) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.58)
- gfl championship football (1986)(activision)/GFL Championship Football (1986)(Activision).adf: blocks 1628-1726 (bytes 833536-884224) outside the filesystem hold data, not code (opcode density 0.049, entropy 5.28)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 18 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### GFL Championship Football (1986)(Activision).adf:football

- `start`: Saves command-line arguments, stores the ExecBase pointer, and checks whether the task was launched from Workbench by testing offset 172 of the current task.
- `_XCEXIT`: Calls a routine to free linked memory blocks, then if a Workbench message pointer is non-zero, closes the console device and standard input handles via library calls, forbids tasks, replies to the Workbench message, restores the stack pointer from a global, pops all registers, and returns; otherwise it sets a task code of 100 in d7 and exits with return value 100.
- `waitmsg`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `openDOS`: Short code fragment that loads the address of a fixed memory address into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `process_play_result_display_message`: Computes yard gain or loss from position variables, updates a down-and-distance counter, triggers scoring or turnover logic based on thresholds, then displays play-result text strings (GAIN, LOSS, PENALTY, INTERCEPTED PASS, etc.) via string-copy calls and waits for the beam-position comparator before enabling DMA.
- `reset_state_and_call_handler`: Clears three global longwords to zero, copies one global into another, conditionally copies a fourth global into a fifth if it is nonzero, saves a sixth global onto the stack, clears it, calls another routine with argument 180, restores the saved value back into that global, and clears a seventh global.
- `wait_for_button_press_start`: Calls a routine at address 3644 with argument 240 to allocate memory, then calls another routine passing a pointer to a global variable.
- `render_scoreboard_statistics_panel`: Initializes two counters via helper calls, then draws a scoreboard panel by setting pen colors and calling TextOut at fixed screen positions for labels and formatted numeric values.
- `draw_team_name_lists`: Draws two side-by-side panels of nine rows each, filling each panel rectangle with pen 4 first.
- `trigger_timeout_event_once`: Checks whether a global flag is zero and a timeout counter at the indexed table entry is nonzero; if both conditions hold it sets the flag to 1, stores -1 in another global, initializes three state globals to 1, 2, and 1, decrements the timeout counter by 1, calls a helper routine with the parameter, plays a sound effect from a data pointer, and clears a global longword.
- `draw_field_marking_rectangles`: Reads a word from a table indexed by the parameter, computes a vertical position (either 52 or 62 depending on whether the parameter is zero), sets pen 4, then loops twice filling rectangles at that y-coordinate with width derived from the table value times 8 plus 199 and height 2.
- `draw_scoreboard_text_panel_2`: Loops twice, each time filling a rectangle from coordinates (16,101) to (303,111) with pen 4, then setting pen 1 and calling another routine to get a string length.
- `compute_play_outcome_selection`: Guards on several global conditions including a quarter value of 4, a period counter above 3, a game clock below 59, and a state below 3.
- `select_random_statistic_index`: Calls a helper to advance indices, generates a random number up to 20, then selects an offset of 6 or 12 into a byte table at a fixed address depending on two global thresholds.
- `advance_match_period_state`: Tests two global flags for early exit, then increments a period counter at offset 52 of a global table and copies a word from one global to another.
- `render_statistics_text_labels`: Loops twice, filling three rectangles with pen 4 at fixed screen positions, then setting pen 1.
- `format_and_copy_text_strings`: Calls a formatting routine with a stack buffer, width 3, and a parameter from the caller; if the returned length is 1 it calls a string-copy routine with a fixed source string and the destination, then calls another copy routine with the same destination; otherwise it calls only the string-copy routine with the formatted buffer.
- `compute_statistical_derived_values`: Reads a global word, subtracts it from 99, divides by 10 via a division routine, and stores the result.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers in d0 and d1 using multiple 16-bit multiplication and addition steps to produce a 32-bit result.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.
- `copy_string_until_terminator`: Copies bytes from the source string into the destination, including the terminating zero byte, and returns the destination pointer.
- `copy_string_until_null_or_count`: Copies bytes one at a time from a source pointer (offset 12 from a6) to a destination buffer (offset 8 from a6), looping up to a count stored at offset 16 from a6.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_to_buffer`: Copies bytes from a source string into a buffer at an offset found through a helper, stopping at the NUL byte or when the count runs out, writes a terminating zero and returns the first argument.
- `format_unsigned_decimal_text`: Converts an unsigned value into up to eleven decimal digit characters in a stack buffer, pads the result to a minimum width when it is shorter, copies the characters into the destination and zero-terminates it, returning the length.
- `_LoadRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `_InitRastPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_InitVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_MrgCop`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_MakeVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_LoadView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `_WaitBlit`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `_SetRast`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `_WaitTOF`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `_InitArea`: Library stub: loads a library base from a global variable and calls the library function at offset minus 282 of that base, returning its result to the caller.
- `_RectFill`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `_SetAPen`: Library stub: loads a library base from a global variable and calls the library function at offset minus 342 of that base, returning its result to the caller.
- `_InitView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_VBeamPos`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `_InitBitMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `_WaitBOVP`: Library stub: loads a library base from a global variable and calls the library function at offset minus 402 of that base, returning its result to the caller.
- `_FreeSprite`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `_FreeVPortCopLists`: Library stub: loads a library base from a global variable and calls the library function at offset minus 540 of that base, returning its result to the caller.
- `_FreeCprList`: Library stub: loads a library base from a global variable and calls the library function at offset minus 564 of that base, returning its result to the caller.
- `_TextOut`: Renders a null-terminated character string onto four 40-byte-wide bitplane layers by ANDing a mask table and ORing glyph data selected via a plane-enable bitmask, advancing through each character in a loop until the null terminator is reached.
- `initialize_graphics_display_system`: Opens graphics.library, initializes a RastPort, View, VPort, BitMap (320x200, 4 planes), and Area structures.
- `load_dual_copper_palette_entries`: Waits for a frame boundary, then twice sets copper-move registers to point at a display list and copies 16 RGB4 palette entries from a global color table into hardware registers via LoadRGB4.
- `clear_screen_and_draw_panel`: Sets the drawing pen to color 0 and fills a rectangle from x=0 to x=319, y=0 to y=199 on the graphics window.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `decode_rle_sprite_data_to_buffers`: Reads run-length-encoded byte streams from a global source pointer and expands them into up to five destination buffers selected by a double-buffer index.
- `flip_view_and_copy_table`: Toggles a global flag byte between zero and one, waits for the blitter, then reads a long from a table indexed by the new flag value and stores it into a separate global word-sized variable before calling another routine with a pointer to a view descriptor.
- `free_all_resources_shutdown`: Frees two memory blocks of 32000 and 64000 bytes respectively using their stored pointers, closes a graphics library handle, frees copper-list allocation structures via the coplist manager, and frees view-port cop-permutation lists from a global table pointer before returning.
- `frag_moveq_move_jsr_addq_rts_2`: Short code fragment that loads 4 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_3`: Short code fragment that loads 9 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_4`: Short code fragment that loads 8 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_5`: Short code fragment that loads 3 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_6`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address (2 times in a row), then loads 5 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_7`: Short code fragment that loads 3 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_8`: Short code fragment that loads 7 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `run_game_initialization_sequence`: Calls a long sequence of subsystem initialization routines (graphics, sound, sprite, file loading, palette setup) then enters a state machine driven by a global phase variable at offset 60 of a data table.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 4 into d0, then copies d0 to a fixed memory address, then loads 1 into d0, then copies d0 to a fixed memory address, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_jsr_tst_beq_moveq_move_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `run_match_phase_state_machine`: Implements a multi-phase state machine for match progression: initializes game globals including a timer set to 90, plays sound effects via stored constants, increments a frame counter, and branches on a difficulty or mode value at offset 144 against thresholds of 8.
- `initialize_game_state_variables`: Calls a sub-initialization routine, then clears several global variables to zero (including two longs at offsets 2680 and 2676, a word at offset 116, and a long at offset 36), sets a long at offset 112 to negative one, stores the value 5 into two words at offsets 1696 and 1694, and writes 40 into a word at offset 96.
- `initialize_four_entities_by_index`: Loops four times with an index from 0 to 3, pushing each index onto the stack and calling another routine that allocates and initializes a 38-byte entity structure for that index.
- `compute_display_nibble_from_state`: Reads a global state value and maps it through several ranges: values below 8 return zero, values 8-9 are reduced by subtracting 8 or clamped to 7, value 10 calls a random routine and computes 3 minus the result, and value 11 calls the random routine and adds 4.
- `frag_move_subi_blt_cmpi_bge_asl_jmp`: Short code fragment that copies a fixed memory address to d0, then subtracts 1 from d0, then branches if the comparison was less, then compares d0 with 5, then branches if the comparison was greater or equal, then shifts d0 left by 1, then jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `reset_field_display_state`: Stores the value 96 into two global words at offsets 128 and 98, writes 40 into a word at offset 96, then calls a routine with the constant 14 as its argument.
- `initialize_field_display_state`: Copies a global word from one offset to another, calls a helper with the constant 114, then computes 79 minus a global word and stores the result back.
- `configure_game_mode_settings`: Calls an initialization routine, then checks a global long at offset 60 of one table and returns early if it is between 1 and 4.
- `initialize_sprite_color_entries`: Clears a global counter, computes a source offset based on a global index and a multiplier routine, then loops 4 times reading bytes from a data area.
- `setup_entity_positions_by_mode`: Calls a sub-initialization routine, then branches on whether a global value at offset 120 exceeds 11.
- `update_scroll_position_with_bounds_check`: Reads a control word from a global variable, extracts direction bits, and adjusts a scroll position based on boundary comparisons against two limit parameters.
- `raise_task_priority_and_init`: Finds the current task using a global name pointer, sets its priority to 1000, then calls another routine to perform further initialization.
- `frag_link_move_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then removes the stack frame held in a6, then returns.
- `fill_word_array_with_value`: Loops up to ten times, storing a 16-bit value from the caller's argument into successive word slots of an array pointed to by a parameter, advancing the index each iteration.
- `initialize_match_configuration`: Toggles bit 0 of a global byte, calls a wait routine, sets two global counters to 1 and 10, and copies a global word.
- `add_delta_to_global_counter`: Reads a 16-bit global variable indexed through a base pointer at offset 1810 decimal, adds a signed delta from the caller's argument to it, writes the result back, and clears a separate long-word global at offset 2696.
- `adjust_and_clamp_global_value`: Subtracts or mirrors a parameter relative to constant 197 against a global word at offset 98 depending on whether the parameter is below 99, then clamps the result between zero and 98 inclusive.
- `reset_dma_and_compute_offset`: Checks whether a parameter equals 3 or whether two global conditions are met; when both pass, it writes 256 to the DMACON register to enable DMA channels, sets a global counter to negative 2, clears another global, and calls a setup routine.
- `initialize_state_globals_conditionally`: Tests bit 0 of a global byte; if set, writes 3 to two word globals at offsets 1806 and 1808.
- `free_sprite_wait_vbeam_set_stop`: Calls _FreeSprite with argument zero, then polls _VBeamPos in a loop until it returns 200.
- `swap_two_global_words_after_wait`: Calls a wait routine, then swaps the 16-bit values stored at global offsets 8 and 24 by saving one into a register, copying the other over it, and writing the saved value back.
- `add_value_to_accumulator_table`: Loops up to 32 times, adding a sign-extended 16-bit parameter to each 32-bit entry in a global accumulator table indexed by the loop counter.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `advance_circular_accumulator_indices`: Adds two entries from a global table at indices stored in separate global counters, stores the sum back to the first index position, then increments both counters modulo 32.
- `compute_circular_buffer_difference`: Doubles the parameter at offset eight of the frame, adds one, and passes the result to another routine that advances circular accumulator indices.
- `count_string_bytes`: Scans forward from a pointer byte by byte until it reaches a zero byte, counting the bytes examined, and returns that count as the length of the string.
- `setup_interrupt_handler`: Initializes an interrupt server by finding the current task, allocating a signal, storing the task pointer and signal bitmask into global variables, configuring interrupt priority and flags in the structure, setting a handler routine address, and registering the server with the operating system at interrupt priority 5.
- `process_input_and_update_timers`: Reads joystick input via a subroutine, detects key-press transitions (scancodes 227 and 99) to set or clear a toggle flag at offset 2 of a global structure, stores the current scancode into a global variable and conditionally writes a 7-bit value when bit 7 is set.
- `read_and_clamp_counter_value`: Loads a 16-bit word from a global variable into a local stack slot, stores the original value locally, and if it is not already equal to 127, writes 127 back to that global.
- `read_keyboard_serial_data_register`: Reads the CIAA keyboard serial data register at address a fixed address into a local variable, checks bit 0 to set a status flag byte to -128 if set, then computes a result by sign-extending and shifting the register value right by 1, ORing with 128, inverting the long result, and combining it with the status flag via bitwise OR before returning.
- `decrement_nested_timer_countdowns`: If a global timer at offset 132 is zero, decrements a countdown at offset 140; when that reaches zero, either clears the flag at offset 136 or decrements a secondary counter at offset 144 and reloads offset 140 with 59.
- `start_scheduled_sound_effect`: Allocates an inactive sound slot by multiplying a parameter from the stack frame by 12 to index into a table, then pushes five arguments including a constant of 160 and a word read from offset 10 of the entry onto the stack and calls a playback routine.
- `play_default_sound_effect`: Stores the value 55 as a word into a global at offset 78, then pushes five arguments onto the stack including constants -1 and 160 along with pointers to two data addresses and a global buffer, and calls a playback routine.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then returns.
- `allocate_and_build_indexed_subtable`: Loads a data table via a helper, iterates two entries decrementing a count field, then allocates four word-aligned memory blocks sized from a value read from a local stack variable.
- `load_and_build_sprite_index`: Loads a resource file into a global pointer, reads a count of items from it, then allocates four arrays (two word-sized and two longword-sized) scaled by that count.
- `load_stadium_graphics_layout`: Opens the stadium.sth file via a helper, reads four 16-bit values (two computed as high-byte times 256 plus low-byte pairs) from a byte-stream reader backed by that file, then reads eight more 16-bit fields into local stack variables.
- `copy_data_rows_via_byte_reader`: Loops a number of times equal to a count parameter shifted left by 2, calling a byte-table reader routine each iteration with a source pointer and stride.
- `load_bytes_from_file_into_buffer`: Opens a file via a helper using two filename pointers from global data, then reads up to 770 bytes one at a time into a buffer starting at offset 1890 of a global area.
- `load_file_data_into_allocated_buffer`: Opens a file via a helper using two filename pointers, reads 212 bytes by decrementing a count field in the file structure, then allocates a memory block of the size read from the file data.
- `load_chalkboard_screen_data`: Loads a chalkboard screen by decompressing data from two global source pointers into a buffer, iterating up to 212 times to advance through the compressed stream.
- `load_title_screen_data`: Loads a title screen by decompressing data from two global source pointers into a buffer, iterating up to 212 times.
- `load_credits_screen_data`: Loads a credits page by decompressing data from two global source pointers into a temporary buffer over up to 212 iterations.
- `find_table_entry_and_dispatch`: Walks a global table of 24-byte entries until it finds one whose flag field is empty or reaches the table end.
- `parse_command_string`: Parses a short command string whose second character selects a mode and whose first character selects a code, then calls one routine with the derived flags.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `read_byte_table_with_refill`: Reads bytes from a table pointed to by a pointer in memory, advancing the pointer and refilling the table from a source when the table is exhausted.
- `visit_global_table_indices`: Loops twenty times calling one routine to get an index and passing the global table address offset by that index to a second routine.
- `_AddIntServer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_FindTask`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `_SetTaskPri`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `_SetSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `_AllocSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `_CloseLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `_OpenLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `read_control_structure_byte`: Checks the status bits of a control structure and, when it is usable, calls a helper to obtain a value and updates the structure's status bits.
- `write_byte_with_retry`: Writes a byte from its first argument into a buffer tracked by a state byte and a count field, updating the buffer position and counter.
- `allocate_stream_buffer`: Returns minus one when the stream is already flagged.
- `copy_memory_block`: Copies a block of bytes from source to destination.
- `initialize_field_display_variables`: Calls a helper routine, then copies several global words into paired destination globals for field position and dimension values.
- `draw_field_line_bands`: Loops twice, each iteration drawing four horizontal bands across the screen width of 320 pixels using graphics library calls to set the pen color and fill rectangles.
- `update_camera_and_render_frame`: Selects one of three camera parameter sets based on a global index compared against thresholds 33 and 66, computes a smoothed horizontal scroll position by averaging toward a target, updates a direction flag, then calls stadium drawing, entity rendering, scoreboard display, and field-zone routines before storing the current view parameters into a per-team state array indexed by a global team byte.
- `draw_masked_horizontal_band`: Reads a pointer and a width parameter from its arguments, clamps the width to 320 pixels maximum starting at y-coordinate 0.
- `update_scoreboard_display`: Reads a target value from a two-entry table indexed by a global flag and compares it to a stored previous value, resetting both to zero or 319 on boundary conditions.
- `draw_field_zone_lines`: Clamps a horizontal range from a global variable against 160, then draws three horizontal lines across the play area by calling _RectFill and _SetAPen.
- `collect_and_draw_active_entities`: Loops over up to 20 entity slots of 38 bytes each, checking two long fields at offsets 18 and 22; if both are nonzero it clears them and records the slot index and a word from offset 16 into a temporary four-byte-per-entry table.
- `draw_active_field_zone_rectangles`: Loops up to twenty entries from a table base obtained by adding an offset to a global pointer, each entry thirty-eight bytes apart.
- `fill_field_zone_rect`: Clips a rectangle defined by four parameters against three global boundary values and fills it with up to three colored horizontal bands using different pen colors (10, 9, 11) depending on which zone each part of the rectangle falls in.
- `sort_pairs_by_second_word`: Sorts an array of four-byte entries in a global table using bubble sort, comparing the second 16-bit word of each pair and swapping entire pairs when out of order.
- `dispatch_on_global_counter_value`: Reads a global word at offset 116, sign-extends it to long, tests whether it is positive, then checks that it is less than 8.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_move_moveq_bra`: Short code fragment that copies 0 to the memory at an offset from a6, then loads 1 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_bra_2`: Short code fragment that copies 144 to the memory at an offset from a6, then loads 9 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_bra_3`: Short code fragment that copies 288 to the memory at an offset from a6, then loads 8 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_bra_4`: Short code fragment that copies 0 to the memory at an offset from a6, then loads 10 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_bra_5`: Short code fragment that copies 432 to the memory at an offset from a6, then loads 2 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_bra_6`: Short code fragment that copies 0 to the memory at an offset from a6, then loads 6 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_moveq_bra_7`: Short code fragment that copies 576 to the memory at an offset from a6, then loads 4 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `draw_header_panel_and_sprite`: Stores a pointer to a data block on the stack frame, sets a global variable to 5, then fills a rectangle from x=130 to x=190, y=184 to y=191 with pen color 0.
- `compute_wrapped_table_offset`: Reads a global index value and computes an offset into a base table by dividing it by five via a division routine, shifting the quotient left by four bits, and adding a second division result when the index exceeds 23.
- `draw_scoreboard_text_panel`: Sets pen zero on the graphics window and fills a rectangle from coordinates (two hundred sixty-eight, one hundred eighty-nine) to (three hundred fifteen, one hundred ninety-nine).
- `draw_single_entity_at_offset`: Computes a base address into an entity array at offset 114 decimal, reads a word from offset 14 as an index, then looks up two coordinate values from tables indexed by that value.
- `draw_single_field_zone_rectangle`: Allocates a memory block of seven hundred sixty bytes, adds offset one hundred fourteen to the returned pointer to reach a single entry.
- `scroll_window_with_clipping`: Decrements a height parameter by one, then checks whether the source rectangle defined by four global boundary values overlaps the destination region; returns zero if no overlap.
- `blit_scrolling_window_rows`: Builds a 21-entry word table at a global address by computing sub-pixel offsets from two source coordinates, then loops four times issuing two Amiga blits per iteration: one from a sprite/source buffer and one from a background buffer, both writing into a destination bitmap using the computed row offsets as BLT convention and modulo values.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address (2 times in a row), then copies 319 to a fixed memory address, then copies 199 to a fixed memory address, then loads 15 into d0, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `apply_bitmask_to_display_planes`: Computes a destination address from coordinate parameters and two nibble-indexed mask table lookups, then loops four times applying bitwise AND or OR operations across three 16-bit words per plane to set or clear pixel regions in the display buffer.
- `update_entity_positions_and_draw`: Reads a global entity index and a byte from a data table, calls a random-number routine to compute a scaled offset stored in d6, then reads position words from the entity structure at twice the entity index.
- `draw_entity_with_computed_offset`: Stores the value 14 into a global variable, then reads an entity index from its third parameter and uses it to look up position words from two coordinate tables and sprite data from two other tables.
- `draw_clamped_field_rectangle`: Reads a player index from a global byte, checks it against two word-sized tables (one at offset 154 and one at offset 0 of the data area), and exits early if the table value is non-positive or greater than or equal to 319.
- `frag_move_movem_rts`: Short code fragment that copies the status register to a fixed memory address, then copies several registers to or from memory, then returns.
- `frag_movem_move_rts`: Short code fragment that copies several registers to or from memory, then copies a fixed memory address to the condition codes, then returns.
- `_draw_Stadium`: Updates a global sub-pixel scroll offset by adding a scaled value from a table indexed by a camera position, then copies 4 bitplane chunks of 20 words each (19-word inner loop plus one final word) from the stadium source bitmap into the destination bitplanes, applying a left or right bit-shift to each 32-bit source long word based on the fractional scroll amount before writing it as a 16-bit word.
- `draw_options_menu_screen_2`: Sets the graphics pen to color 10 and draws filled rectangles using two drawing routines, then calls a local helper three times with arguments 0, 1, and 2.
- `draw_options_menu_screen`: Sets the drawing pen to color 2 and fills a rectangle, then sets pen to 6 and fills two smaller rectangles as borders, then sets pen to 10 and draws text from a global string pointer at a computed screen position; depending on the parameter value (0, 1, or 2) it selects different menu label strings and either calls a text-drawing helper with two string pointers or branches to a local subroutine.
- `select_item_from_menu_loop`: Sets up a stack frame, retrieves a parameter from offset 8 of the frame, then repeatedly calls a menu-display subroutine and an input-handling subroutine until the input result is non-negative.
- `select_item_from_list_with_input`: Sets pen color to 2 and fills a rectangle from coordinates (36, 122) to (83, 208).
- `draw_seven_row_name_list_panel`: Sets pen color to 2 and fills a rectangle from coordinates (18, 88) to (302, 146).
- `format_name_and_digit_string`: Copies characters from a source string into a global buffer until a period is found, pads with spaces up to 34 characters, then converts 8 bytes from a second parameter by adding 48 and stores each as a character spaced 3 bytes apart in another global buffer, clearing a terminator byte.
- `select_item_from_list`: Renders a rectangular selection panel and two labeled menu items ("CANCEL", "SELECT") via text-drawing helpers, then enters a polling loop that reads joystick input to navigate a scrollable list of entries.
- `handle_two_option_menu_selection`: Renders two labeled menu items at fixed screen positions using a text-drawing helper, then enters a polling loop that reads input via a joystick/keycode routine.
- `format_name_string_from_table`: Takes three parameters (a destination offset, a row index, and a count), scans forward through a string buffer skipping characters until it finds a period delimiter for each of the count entries.
- `copy_bytes_to_global_buffer`: Loops 18 times copying bytes from a second allocated buffer into a global buffer at a fixed address, advancing both source and destination pointers each iteration.
- `render_text_with_pen_colors`: Sets pen color to 2, outputs text at coordinates from two global variables using a graphics library call, then sets pen color to the value at offset 20 of the parameter structure (or 10 if zero) and outputs a second string with swapped x and y coordinates.
- `handle_two_item_toggle_selection`: Draws four text labels at fixed screen positions using a text-drawing helper, calling an intermediate routine between the second and third label draws.
- `read_joystick_and_map_keycode`: Reads joystick direction flags when a global timer is zero, maps bit 0 to keycode 76, bit 1 to keycode 77, or bit 4 to keycode 68; if no directional bit is set it calls another routine for the result, and sets the global timer to 20 when a key was found.
- `process_entity_slot_states`: Decrements a global countdown, then loops over four entity slots checking type values against constants 39, 49 and 182 to assign new states or toggle flags.
- `check_entity_boundary_condition`: Reads a global byte flag, negates it if zero to produce an index, allocates a 38-byte structure via memory allocation, reads the word at offset 8 and adds 24 to it, then stores the result through the pointer at frame offset 12.
- `update_entity_positions_from_scroll`: Reads a global word at offset 110, shifts it right by 1 into d6 as a delta.
- `process_pending_slot_actions`: Checks that a global flag is negative and increments it toward zero; then loops over four slots reading a type word from one table and a status word from another, computing an index by adding an offset when the status equals 30.
- `check_entity_zone_and_set_state`: Reads a word from a table indexed by its parameter; if it equals 33, calls another routine to get a value, adds 30 to it, then checks whether the result falls within two global boundary pairs.
- `copy_entity_state_between_structures`: Reads a global byte flag, negates it if zero to produce an index, then allocates two 38-byte structures via memory allocation calls.
- `initialize_entity_and_clear_arrays`: Loops twice allocating a 38-byte structure via memory allocation calls, copying offset 8 to offset 0 and offset 10 to offset 4, computing horizontal position from a table indexed by offset 14 doubled and scaled by 8 into offset 2, vertical position from a second table into offset 6, and setting offset 22 to 1 as a long.
- `initialize_twenty_entities_by_index`: Loops twenty times with an index from 0 to 19, pushing each index onto the stack and calling another routine that allocates and initializes a 38-byte entity structure for that index.
- `decrement_entity_slot_counters`: Checks whether a global counter is nonzero; if so, resets it to 5 and loops over five indices.
- `assign_entities_to_free_slots`: Loops over up to five slot indices checking for empty entries marked by minus one in a global word table.
- `assign_entities_by_priority_match`: Reads a global byte flag, negates it into a local variable, and sets a target value of two.
- `frag_link_tst_bmi_move_bra_neg_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the last result was negative, then copies the memory at an offset from a6 to d0, then jumps to another point in the code, then copies the memory at an offset from a6 to d0, then negates d0, then removes the stack frame held in a6, then returns.
- `initialize_and_assign_formation_slots`: Initializes 7 entries of stride 38 bytes (indices 4 through 10) by copying values from source structures, computing derived offsets scaled by 8 and adding table lookups, then assigns a vertical position based on a running counter incremented by 64 each iteration.
- `initialize_sprite_entries`: Loops over rows indexed from 4 to 10 and two sub-iterations per row, allocating memory for each entry via a helper routine and populating fields including horizontal position offset by increments of 64, vertical position at 128, a computed x-coordinate scaled by 8 from a global table, a y-coordinate summed from another global table, and a type field set to 7.
- `reset_four_word_entries_to_minus_one`: Loops four times using a stack counter, writing the value -1 as a 16-bit word into consecutive entries of a global table starting at a fixed base address.
- `initialize_player_entity_positions`: Loops twice over an outer counter and seven times over an inner counter from 4 to 10, allocating a 38-byte structure each iteration via a memory allocation call.
- `reset_match_state_and_entities`: Loops over two teams of 20 entities each, resetting fields at offsets 8 through 22 to default values (1, -100, 0, 0, 0, 0).
- `reset_slots_and_dispatch_by_state`: Loops four times writing -1 as a word into consecutive entries of a global table, clears a global longword, calls a subroutine, then reads another global value; if it is between 1 and 4 inclusive it doubles the value and jumps through a PC-relative offset table to dispatch to one of several handlers.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_jsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code, then calls another routine, then jumps to another point in the code.
- `frag_jsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a6, then returns.
- `frag_link_move_subi_blt_cmpi_bge_asl_jm`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to d0, then subtracts 1 from d0, then branches if the comparison was less, then compares d0 with 4, then branches if the comparison was greater or equal, then shifts d0 left by 1, then jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `copy_and_clear_word_arrays`: Loops from index 0 to 3, copying a 16-bit word from a source table at one global base address to a destination table at another global base address (both indexed by the loop counter times 2), then clearing a word at a third global offset to zero.
- `copy_word_and_clear_field`: Copies a 16-bit word from one global address to another, clears a second global word to zero, then branches forward past two additional store instructions that would copy another global word and add 9 to it before storing; the routine ends by clearing two more global words to zero and returning.
- `update_entity_slots_and_spawn_new`: Decrements a global delay counter, then loops over four entity slots: for each slot with a positive countdown it decrements that counter; for each empty slot it computes an index from a global offset, copies coordinates and state words from source tables into a newly allocated 38-byte structure via memory allocation calls, and increments the slot's active counter.
- `update_scroll_position_counters`: Computes a structure pointer from a global flag and a base address, then checks a global state variable.
- `decrement_countdown_with_direction`: Checks whether a global countdown is negative or a separate timer is nonzero before proceeding.
- `increment_counter_store_offset`: Increments a global longword counter by 1, then computes a structure pointer from a global flag and a base address.
- `frag_moveq_move_jsr_addq_bra`: Short code fragment that loads 4 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_moveq_move_rts_2`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then returns.
- `initialize_two_data_structures`: Loads two global data structures with fixed values: word fields at offsets 8, 10, and 14 are set to 43, 82, and 116 respectively, a long field at offset 18 is set to 1, and long and word fields at offsets 22 and 16 are cleared to zero.
- `frag_cmpi_beq_bsr_bra`: Short code fragment that compares a fixed memory address with 3, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_beq_bsr_bra_2`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_tst_bne_bsr_bra`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_jsr_rts_2`: Short code fragment that calls another routine (3 times in a row), then returns.
- `run_match_setup_and_loop`: Initializes match state by setting formation slot values, entity positions, camera parameters, and timers based on a game-mode variable, then enters a main loop that decrements countdown timers, checks whether a timer has reached zero to trigger entity state changes, updates scroll position with boundary clamping, and calls rendering and DMA routines each iteration until a global condition ends the loop.
- `evaluate_conditions_set_flag`: Calls a helper routine three times with arguments 1, each time testing the result; if any call returns nonzero it clears a local flag variable, otherwise the flag remains 1.
- `update_scheduled_sound_state`: Checks two global flags; if both are nonzero and a third global word counter is also nonzero, it copies a fourth global word into that counter and sets a fifth global long to either 1 or 2 depending on whether a sixth global long exceeds 8, then returns 1.
- `setup_entity_with_side_dependent_values`: Calls another routine with arguments from a data address, then stores 182 at a global array offset indexed by the parameter doubled.
- `initialize_slot_state_fields`: Takes an index parameter from the stack, doubles it, then writes -1 as a word into one global table, 160 as a word into a second table at the same doubled offset, and finally clears the first table entry back to zero.
- `update_entity_direction_and_scroll`: Computes a delta by subtracting a global word at offset 96 from another global at offset 352, storing the result at offset 348.
- `initialize_entity_with_type_dispatch`: Stores minus one into a word in a global table indexed by the entity number, calls another routine to look up type information, and if found toggles bit zero of a byte at offset three in a second table and adds 128 masked to eight bits to the same word.
- `initialize_entity_with_fixed_state`: Stores minus one into a word in a global table indexed by entity number, calls another routine to look up type information, and if found toggles bit zero of a byte at offset three in a second table and adds 128 masked to eight bits to the same word.
- `adjust_entity_word_by_threshold`: Calls another routine passing an entity index and a pointer to a local variable, then compares the returned value against thresholds of 340 and 396.
- `initialize_game_phase_state`: Reads a global game phase variable and branches on its value (less than 3, equal to 1, equal to 2, or 3 and above) to set music track numbers, sound effect IDs, entity spawn counts, camera parameters, and field display variables accordingly.
- `swap_entity_pair_with_subroutine_setup`: Compares a parameter against a longword at offset zero of a table indexed by entity number; if equal it copies a word from one global array to another, otherwise it adds 128 masked to eight bits.
- `update_entity_state_and_spawn`: Takes an entity index and a new value; compares the new value against a stored long at a table indexed by four times the entity number, and if they differ increments a byte in a word-indexed table by 128 masked to 8 bits, otherwise copies the old value unchanged.
- `initialize_single_entity_defaults`: Loops twice allocating a structure via memory allocation at a fixed offset from a global base plus 38 bytes.
- `initialize_two_entity_structs`: Loops twice using a local counter, each iteration allocates 760 bytes via a memory allocation routine, computes a pointer by adding an offset of an address to the returned address, and initializes three fields at that pointer: clears a longword at offset 22, stores 1 as a longword at offset 18, and stores 8 as a word at offset 16.
- `process_game_phase_transitions`: Decrements a global timer by a frame counter, then manages game phase state transitions using sound effect calls and entity spawning.
- `reset_entity_tables_and_defaults`: Stores the first parameter into a global word, clears several global words to zero, sets one global word to one, calls another routine, stores four into a state word, copies a global longword into two other globals, sets constants 20 and 252 into additional globals, stores 68 and 50 into two entity arrays, calls another routine, and finally clears two more global words to zero.
- `initialize_play_formation`: Allocates memory for two entity structures of 760 bytes each, then initializes fields at offsets 10, 16, 18, and 22 within each structure, setting a timer to 200, a formation type based on the loop index (5, 3, or 4), and default values for the remaining fields.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then copies 3 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_adda_bra`: Short code fragment that copies 4 to the memory at an offset from a5, then adds 1 to the memory at an offset from a6, then adds 38 to a5, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `frag_moveq_move_cmpi_bge_movea_adda_clr`: Short code fragment that loads 1 into d0, then copies d0 to a fixed memory address, then loads 119 into d7, then compares d7 with 123, then branches if the comparison was greater or equal, then copies d7 to a0, then adds 1549 to a0, then clears the memory at a0, then adds 1 to d7, then jumps to another point in the code.
- `frag_clr_moveq_move_tst_beq_jsr_bra`: Short code fragment that clears a fixed memory address, then loads 30 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code.
- `initialize_match_positions_and_wait_2`: Checks two global flags and, if both are zero, sets a global word to minus one.
- `initialize_match_positions_and_wait`: Checks two global flags and, if both are zero, sets a global word to minus one.
- `initialize_slots_and_wait_for_input`: Checks that a global counter is zero, that the difference between two global values is less than 15, and that another global flag is nonzero; if all pass it sets a pointer to 146, stores 15 into the counter, then loops five times writing the running pointer into a table of words while advancing by 15 each iteration.
- `initialize_slots_with_flag`: Calls another routine, then loads 36 into d7 and compares it against 42; since the comparison is not greater-or-equal it falls through, copies d7 into d0 and a doubled d1, adds an offset to get a pointer into a table, writes 1 as a word at that address, increments d7, and branches back to repeat.
- `initialize_entity_slot_fields`: Loops with a counter from zero up to two, calling an allocation routine each iteration with the counter and a size of seven hundred sixty.
- `frag_move_ext_sub_cmpi_bge_jsr_bra`: Short code fragment that copies a fixed memory address to d0, then sign-extends d0, then copies d0 to the memory at an offset from a6, then copies a fixed memory address to d0, then sign-extends d0, then subtracts the memory at an offset from a6 from d0, then compares d0 with 18, then branches if the comparison was greater or equal, then calls another routine, then jumps to another point in the code.
- `check_globals_and_call_reset`: Tests whether a global longword is zero; if so it checks another global flag, and when that flag is nonzero it pushes the value three onto the stack and calls another routine.
- `set_globals_and_call_subroutines`: Stores 1 into a global longword, tests it (always nonzero so the branch is not taken), calls another routine, then stores 30 into a second global longword, tests that value (nonzero so the branch is taken), calls a third routine, and branches back to retest the second global in a loop.
- `frag_jsr_moveq_cmpi_bge_movea_adda_move`: Short code fragment that calls another routine (2 times in a row), then loads 119 into d7, then compares d7 with 123, then branches if the comparison was greater or equal, then copies d7 to a0, then adds 1549 to a0, then copies 1 to the memory at a0, then adds 1 to d7, then jumps to another point in the code.
- `frag_moveq_move_movem_unlk_rts`: Short code fragment that loads 1 into d0, then copies d0 to a fixed memory address, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `initialize_referee_entity_fields`: Loops twice allocating a 38-byte structure via a memory allocation call at a fixed offset from a global base.
- `reset_entity_position_with_state_check`: Reads a global byte flag, negates it if zero to produce an index, allocates a 38-byte structure via a memory allocation call, then copies the word at offset 8 to offset 0 and offset 10 to offset 4.
- `reset_entity_position_variant_twelve`: Reads a global byte flag, negates it if zero to produce an index, allocates a 38-byte structure via a memory allocation call, then copies the word at offset 8 to offset 0 and offset 10 to offset 4.
- `frag_moveq_move_jsr_addq_rts_9`: Short code fragment that loads 11 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_moveq_move_jsr_addq_rts_10`: Short code fragment that loads 11 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `compute_binary_weighted_sum`: Takes two integer inputs and returns an integer result.
- `handle_game_event`: The routine is 21 instructions long but ends with an immediate return, performing no observable work on data or registers.
- `initialize_match_state_and_run_timers`: Calls two setup subroutines, then loops twice allocating 760-byte blocks via a memory allocator and initializing entity fields at offsets 16 (to 5 or 4), 18 (to 1), and 22 (to 0) in each block.
- `initialize_sprite_structures`: Loops over two outer iterations and an inner loop from index 4 to 14.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_match_quarter_setup`: When a global phase counter equals 3, reads a clock value into a game-clock variable clamped at 79 and returns early if a sign flag is negative; otherwise advances the clock by 55 (clamped to 99), waits through a loop of up to five frames while incrementing the clock, then calls several initialization subroutines.
- `allocate_and_initialize_sound_buffers`: Loops 10 times reading two bytes from a data descriptor via a pointer-and-count structure, allocating a small memory block for each iteration, storing the pointer in a global array indexed by the loop counter, writing half the first byte as a word at offset 4 of the allocation, and freeing the descriptor after each pass.
- `display_team_selection_screen`: Sets pen color 3 and fills a rectangle on screen, then copies three longs from one global block to another.
- `draw_scoreboard_with_team_names`: Computes string lengths for two text pointers from its arguments, fills a full-width rectangle of height 100 with pen color 3, then conditionally draws an inner rectangle (x=60 to 260, y=72 to 83) with pen color 1 when a flag is nonzero.
- `draw_two_text_strings_via_textout`: Computes a width as 20 minus a parameter, then calls _TextOut twice to render two lines of text.
- `initialize_bitmap_font_descriptors`: Calls a helper routine three times to set up font/bitmap descriptor structures, passing source and destination addresses along with width parameters of 59, 20, and 36 pixels paired with heights of 8, 20, and 12.
- `allocate_and_initialize_bitmap_buffers`: Calls an external routine with a pointer and a global address, then allocates memory sized by multiplying two parameters by 4 using _AllocMem.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies 4720 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then copies 1728 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then returns.
- `open_close_intuition_window`: Opens a workbench screen and an intuition window sized 640 by 200 pixels, then immediately closes both the window and the workbench screen and returns.
- `frag_movea_move_bsr_moveq_rts`: Short code fragment that copies a fixed memory address to a0, then copies 255 to the memory at a0, then calls another routine, then loads 1 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `stop_sound_channel_playback`: Takes a sound index parameter, multiplies it by 16 to index into a table at a fixed address, and checks if the entry is active.
- `frag_link_clr_move_cmpi_bge_bsr_addq_br`: Short code fragment that creates a stack frame in a6, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then compares d0 with 4, then branches if the comparison was greater or equal, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_clr_move_cmpi_bge_bsr_addq_bra`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then compares d0 with 4, then branches if the comparison was greater or equal, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `clear_state_and_copy_word_value`: Clears a long at an offset in a table indexed by parameter times 28, then reads a 16-bit word from a global array at twice the parameter index and stores it into a hardware register pointer.
- `snd_active`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then shifts d0 left by 4, then copies d0 to a0, then adds 112 to a0, then copies the memory at a0 to d0, then removes the stack frame held in a6, then returns.
- `chan_active`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then loads 28 into d1, then calls another routine, then copies d0 to a0, then adds 0 to a0, then copies the memory at a0 to d0, then removes the stack frame held in a6, then returns.
- `start_sound_channel_playback`: Scans up to four entries in a table indexed by multiples of 16 to find the first inactive slot.
- `initialize_audio_channel_parameters`: Defaults two pointer parameters to a global address if null, clears a state long in a table entry indexed by parameter times 28, populates volume and period fields from the source structure, calls a calculation routine twice to compute values stored through pointer tables, writes an adjusted word to a hardware register, and sets the active flag to 1.
- `update_audio_volume_for_channels`: Checks two sub-channel indices at offsets 4 and 8 of a 16-byte-per-entry table; for each index that is not negative one, it stores the volume parameter into the active channel structure and calls a calculation routine whose result is written through a pointer table.
- `update_audio_period_for_channels`: Checks two sub-channel indices at offsets 4 and 8 of a 16-byte-per-entry table; for each index that is not negative one, it stores the period parameter into the active channel structure and calls a calculation routine whose result is written through a pointer table.
- `update_audio_channels_and_timers`: Loops over four audio channel structures advancing playback position by reading delta values from sub-structures at offsets 4 and 12, clamping against end positions, then calls a calculation routine to compute volume or period values stored through pointers.
- `frag_move_bsr_swap_ext_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to d1, then calls another routine, then swaps the halves of d0, then sign-extends d0, then returns.
- `multiply_32bit_by_16bit`: Performs signed multiplication of a 32-bit value in d0 by a 16-bit value in d1; if d0 fits in 16 bits it uses the hardware muls instruction, otherwise it computes the product via partial unsigned multiplications and applies the correct sign to the result.
- `copy_sprite_data_blocks`: Uses a global index byte to select an entry from a table of offsets, then loops 65 times copying 40-byte blocks between two source-destination pairs in chip memory, followed by a second loop of 9 iterations copying additional longword data from a caller-supplied pointer.
- `initialize_down_distance_fields`: Loops twice over two teams, and for each of four players sets offset 22 to zero, offset 18 to one, and offset 16 to a value from three, four, one, or two depending on the player index.
- `frag_cmpi_bne_movea_move_bra`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then copies 4 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_bne_movea_move_bra_2`: Short code fragment that compares the memory at an offset from a6 with 2, then branches if the last result was not zero, then copies the memory at an offset from a6 to a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_movea_move_addq_addi_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 2 to the memory at an offset from a0, then adds 1 to the memory at an offset from a6, then adds 38 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_addq_bra_2`: Short code fragment that adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `reset_play_state_and_initialize_downs_2`: Clears two global word variables, sets a global to 2, computes a value as another global minus 2, then enters multiple wait loops comparing frame counters against stored snapshot values with thresholds of 3, 4, 5, 8, and 10 frames.
- `reset_play_state_and_initialize_downs`: Clears two global word variables, sets a global to 2, computes a value as another global minus 2, then enters multiple wait loops comparing a frame counter against stored timestamps with thresholds of 3, 8, and 10.
- `compute_camera_pan_and_wait`: Computes a smoothed horizontal scroll offset from a global frame counter, selects one of three camera parameter sets based on thresholds 33 and 66, then enters wait loops that call update_camera_and_render_frame until elapsed time reaches thresholds of 8 or 12 frames.
- `copy_counter_set_timer_and_dispatch`: Copies a 16-bit global value into another global variable, calls a routine via an indirect pointer, stores 16 into a global timer, then tests a signed global flag and conditionally branches to a subroutine call before calling two more routines via indirect pointers.
- `run_play_sequence_controller`: Reads a global frame counter as a starting point, checks whether another global flag is nonzero and whether the difference between two global counters is less than 8, then calls three subroutines in sequence.
- `dispatch_gameplay_update_phase`: Tests bit 4 of a global byte and branches away if set, then computes a difference from a global word and a base pointer value.
- `compute_play_transition_offset`: Reads a 16-bit global value, sign-extends it to 32 bits, and subtracts the long word at offset negative 4 from a6, storing the result into a global variable.
- `initialize_play_transition`: Initializes transition variables by setting a global offset to 4 (or 0 if a game mode variable equals 8), reading coordinates from an entity structure, and calculating a countdown value based on the current quarter.
- `run_play_transition_sequence`: Sets a global value to 3, then enters a loop that repeatedly calls camera update, entity slot management, countdown decrement, and transition state routines until a frame counter reaches 8.
- `update_transition_state_and_wait`: Calls a subroutine, copies a word from a global variable into another global, reads a signed word from a table indexed by a global counter and stores it sign-extended as a scroll offset, then computes a transition flag by comparing the counter against 11 and checking two bitmask tables for overlap with a proximity condition.
- `check_transition_and_wait_frame_2`: Sets a global variable at offset 94 to 1, then compares two global values (a counter and another variable plus 3) to decide whether to proceed.
- `check_transition_and_wait_frame`: Sets a global flag to 1, then compares two global values (a counter and another variable plus 3) to decide whether to proceed.
- `reset_camera_and_wait_frame`: Reads two words from a structure pointed to by a negative offset of a6 into global variables, sets camera-related globals to fixed values (70, -96, 88), calls the camera and render routine, then enters a wait loop that repeatedly calls entity update, countdown, and timer routines until a global frame counter minus a stored reference reaches 12.
- `frag_clr_tst_bne_bpl_jsr_bra`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not negative, then calls another routine (3 times in a row), then jumps to another point in the code.
- `initialize_play_sequence_state`: Sets a global flag to 1, calls two subroutines with argument 3, then conditionally calls another routine if a global at offset 60 equals 2.
- `frag_moveq_move_jsr_addq_tst_beq_bra`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then tests a fixed memory address, then branches if the last result was zero, then calls another routine (3 times in a row), then jumps to another point in the code.
- `initialize_camera_and_wait_sync`: Reads two words from offsets 10 and 8 of a structure at negative offset 16 from a6 into global variables, then sets several camera-related globals to fixed values (-16, -26, 10, 20) and copies another global into a word-sized variable.
- `wait_for_frame_interval`: Reads a global word into a local variable stored at negative offset 4 of a6, then loops by calling three subroutines (entity update, countdown handler, and timer routine) until the difference between another global word and that stored value reaches 16 or more.
- `frag_jsr_tst_beq_cmpi_bne_moveq_move_br`: Short code fragment that calls another routine, then tests a fixed memory address, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was not zero, then loads 1 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `clamp_value_and_initialize_entities`: Copies a word from a global at offset 128 into a global at offset 98, then clamps that destination to a maximum of 79 if it exceeds that value.
- `frag_link_tst_bmi_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was negative, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `check_bit_and_range_condition`: Tests bit 3 of a global byte and branches away if set.
- `propagate_value_across_slots`: Computes an index by subtracting one global word from another and subtracting 2, stores that result in a global variable, then reads a word from a table at that index into another global.
- `conditionally_increments_global_counter`: Clears a global word variable, then checks two global counters; if the first counter exceeds 3 and the second exceeds 4 it increments the second counter, and if the first counter exceeds 6 and the second equals 4 it resets the second counter to 5.
- `initialize_match_player_slots`: Allocates memory via an allocation routine for two teams of four player entries each, then initializes each entry's fields: stores zero at offset 22, one at offset 18, and 200 (decimal) at offset 10.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares the memory at an offset from a6 with 1, then branches if the last result was not zero, then copies 3 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_addq_adda_bra_2`: Short code fragment that copies 4 to the memory at an offset from a5, then adds 1 to the memory at an offset from a6, then adds 38 to a5, then jumps to another point in the code.
- `frag_addq_bra_3`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `reset_match_state_and_wait`: Calls several sub-routines, clears a word counter, sets a 16-bit field to minus one, stores one into two global flags, then waits in a loop until the difference between a current frame counter and a stored target reaches eight.
- `frag_moveq_move_tst_beq_jsr_bra`: Short code fragment that loads 7 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code.
- `initialize_first_entity_state`: Reads a word from a global source, adds 16, and stores the result into a global variable while clearing another global word to zero.
- `frag_clr_jsr_addq_moveq_move_tst_beq_br`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then loads 10 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_jsr_moveq_move_tst_beq_bra`: Short code fragment that calls another routine, then loads 10 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `initialize_second_entity_state`: Calls a subroutine via bsr, then reads two global words adding 20 to each and storing them into separate globals.
- `frag_jsr_moveq_move_tst_beq_bra_2`: Short code fragment that calls another routine, then loads 10 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_jsr_addq_moveq_move_tst_beq_br_2`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then loads 20 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `initialize_third_entity_state`: Calls a routine with argument 1 then another routine, stores 6 into a global variable, reads a global word adding 16 and stores it to another global, and sets a word to 20.
- `frag_tst_beq_btst_bne_jsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_move_subq_tst_bpl_neg_bra`: Short code fragment that copies a fixed memory address to d0, then subtracts 4 from d0, then tests d0, then branches if the last result was not negative, then negates d0, then jumps to another point in the code.
- `reset_player_slot_table_entries`: Reads a global value at offset 2688, subtracts 4, and stores the result into a global at offset 148.
- `reset_match_state_variables`: Stores -1 as a word into a global table entry indexed by d7, calls another routine to process it, then pushes 3 and calls a local subroutine.
- `check_entity_distance_threshold`: Reads two global words, subtracts one from the other, and compares the result to 13.
- `frag_moveq_move_jsr_addq_tst_beq_bra_2`: Short code fragment that loads 3 into d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then loads 70 into d0, then copies d0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_jsr_movem_unlk_rts`: Short code fragment that calls another routine (2 times in a row), then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `initialize_two_object_entries`: Loops twice allocating objects from a table of 760-byte entries indexed by counter, then stores 1 at offset 18, clears the long at offset 22, and writes 200 as a word at offset 10 of each object.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `read_joystick_direction_flags`: Reads a joystick port register selected by a mode byte at offset 11 of the stack frame, stores -1 into a global variable, and tests bits for left/right and up/down directions to build a direction value in a local variable.
- `frag_link_move_asl_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to d0, then shifts d0 left by 3, then removes the stack frame held in a6, then returns.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `find_node_by_distance`: Walks a linked list of nodes from a global head, moving by the requested distance and updating a global counter.
- `frag_link_move_bsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `insert_or_update_list_node`: Inserts a node into a list anchored by a global variable at a position derived from a global counter, or updates an existing node.
- `allocate_and_init_block`: Allocates a block sized to the input plus a constant, stores that size inside the block, passes the global block and the block address to another routine, and returns the block address plus a constant offset.
- `frag_link_move_bsr_addq_tst_beq_unlk_rt`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_movea_move_unlk_rts`: Short code fragment that copies an address to a0, then copies a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies d0 to a fixed memory address (7 times in a row), then returns.
- `free_linked_memory_blocks`: Walks a singly linked list whose head is held in a global, freeing each node with the size stored at its offset and following the next pointer until the list ends.
- `append_node_to_list`: Appends a node to a list whose head and tail pointers are held in the first structure: the node's next pointer is cleared, the previous tail is linked to it, and it becomes the tail, and also the head when the list was empty.
- `frag_link_movea_tst_bne_move_bra`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_field_and_store_pointer`: Loads a pointer from offset 12 of the stack frame into a1, dereferences it into a0, and copies the long at offset 4 from the source structure to offset 4 of the destination.
- `frag_movea_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at a1 to the memory at a0, then removes the stack frame held in a6, then returns.
- `check_flag_and_return_pointer`: Optionally calls a helper, then, if the index provided in a parameter is in range and the table entry has its flag bit set, returns a pointer into the table; otherwise it stores an error code and returns a null pointer.
- `open_file_and_set_flags`: Finds a free file table entry, writes its flag bits from the mode argument, and opens the file with the matching access mode, storing the handle in the entry.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_with_error_handling`: Obtains a file handle and reads the requested number of bytes into the buffer.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_handle_if_flag_clear`: Obtains a structure from its argument and returns success without closing when its flag bit is set.
- `delete_file_check_error`: Calls an external file deletion function with a filename pointer passed on the stack, then tests the result.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_report_error`: Calls Rename with two string arguments pushed from the stack, and if it returns zero (failure), retrieves the I/O error code into a global OS error variable, sets a separate global flag to 5, and returns -1.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `read_console_byte_with_checks`: Tests a global flag and conditionally calls another routine, then checks whether the console device pointer is null.
- `frag_moveq_move_pea_jsr_lea_unlk_rts`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_beq_move_clr_andi_unlk_rt`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then clears a fixed memory address, then copies d0 to the memory at an offset from a6, then masks d0 with 255, then removes the stack frame held in a6, then returns.
- `frag_bsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a6, then returns.
- `write_single_byte_file`: Writes a single byte argument to an output file handle after checking for error conditions.
- `frag_link_tst_beq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `read_file_via_dispatch`: Runs the signal check and dispatch routine when a global flag is nonzero, opens the file if its handle is zero, then reads up to 255 bytes into the buffer and writes a zero terminator after the bytes read, returning the buffer pointer.
- `write_string_to_file`: Runs the signal check and dispatch routine when a global flag is nonzero, opens the file if its handle is zero, then computes the byte count of the string argument and writes that many bytes to the file.
- `_Open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `_Close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `_Read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `_Write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `_Input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `_Output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `_Seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `_DeleteFile`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `_Rename`: Library stub: loads its arguments and the dos library base, calls Rename and returns its result to the caller.
- `_IoErr`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `check_signal_and_dispatch`: Calls another routine and, if the result masked with 12288 is non-zero, checks a global variable and calls another routine with either 67 or 68, then calls another routine with 10, and finally loops from 0 up to a global count to call another routine with each index.
- `expand_format_string`: Copies a format string into a bounded output buffer through a count-checked store, handling doubled percent signs and escape sequences.
- `parse_string_table`: Splits a command string into tokens separated by spaces, keeping double-quoted text as one token and storing a pointer to each token in a table.
- `_CloseWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `_CloseWorkBench`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `_OpenWindow`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_AutoRequest`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `close_active_handles`: Loops over a table of six-byte entries up to a global count, closing each entry that is non-zero and does not have flag bit four set, then calls another routine with its original parameters.
- `parse_format_string_specifier`: Parses a format string character by character: it checks for a leading minus sign to set a negative flag, then reads digit characters using a font-table lookup to decide whether each byte is numeric, accumulating an integer value via multiplication by 10.
- `frag_ori_andi_bra`: Short code fragment that merges 24576 into the memory just below a6 (moving a6 down), then masks the memory at an offset from a6 with 0, then jumps to another point in the code.
- `frag_ori_andi_bra_2`: Short code fragment that merges 24576 into the stack, then masks the memory at a0 with 0, then merges 24576 into the memory just below a3 (moving a3 down), then masks the memory at an offset from a2 with 0, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 24576 into the memory at an offset from a7, then merges 120 into d0, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 24576 into an indexed entry from a5, then merges 100 into d0, then jumps to another point in the code.
- `frag_tst_beq_movea_addq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to a1, then copies the memory at a1 to a0, then adds 4 to the memory at a1, then copies the memory at a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_addq_move_tst_bpl_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at a1 to a0, then adds 4 to the memory at a1, then copies the memory at a0 to the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `read_long_from_input_stream_pointer`: Tests a local variable at offset minus 20 of the frame for zero and branches past if nonzero.
- `format_signed_integer_to_buffer`: Reads a 32-bit signed integer from a pointer stored at offset 16 of the structure in a6, converts it to decimal digits into an 11-byte local buffer starting at offset -72, prepending a minus sign if the value is negative and a flag at offset -24 equals one.
- `check_and_load_word_via_pointer`: Tests a 32-bit value at offset -20 from a6; if zero, branches forward.
- `decode_hex_nibbles_to_buffer`: Reads a 32-bit word from a pointer stored at offset 16 of the frame, advances that pointer by 4, then extracts nibbles (low 4 bits first) from the word into a local buffer starting at offset -72, shifting right by 4 each iteration until the word is zero.
- `check_flag_advance_stream_pointer`: Tests a global flag at offset negative twenty from a6; if zero, branches away.
- `decode_bitstream_to_output_buffer`: Reads a four-byte word from an input stream pointer stored at offset 16 of the frame, then extracts bits from it in a loop to produce bytes with values between 48 and 55 into a local buffer.
- `format_text_with_padding`: Reads a null-terminated string pointer from a linked list at offset 16 of the context structure, measures its length up to a maximum (defaulting to 200 if unset), then copies it into an output buffer at offset 12 of the context, padding with a fill character before or after depending on a left-align flag.
- `read_byte_set_source_pointer`: Sets a length counter at offset -12 from a6 to 1, reads a longword through a pointer stored at offset 16 from a6 and advances that pointer by 4, stores the low byte of the read value at offset -48 from a6, and sets the source pointer at offset -48 from a6 as the address of that byte.
- `frag_moveq_move_bra_2`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a6, then jumps to another point in the code.
- `frag_moveq_move_bra_movem_unlk_rts`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `copy_bytes_to_output_buffer`: If the source pointer at offset -48 from a6 is nonzero, copies bytes from the source buffer to the output buffer at offset 12 from a6 in two loops, padding with a constant byte when needed.
- `fill_buffer_with_constant_byte`: Loops by decrementing a counter at offset -24 from a6 until it becomes negative.
- `copy_bytes_with_countdown_loop`: Decrements a counter at offset -24 from a6 and tests if it has gone negative to exit.
- `copy_bytes_from_source_to_buffer`: Loops by decrementing a counter at offset -12 from a6 until it becomes negative.
- `frag_movea_move_addq_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to the memory at a0, then copies the memory at an offset from a6 to a0, then adds 1 to a0, then copies a0 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `frag_cmpi_bne_moveq_move_blt_bra`: Short code fragment that compares the memory at an offset from a6 with an address, then branches if the last result was not zero, then loads 6 into d0, then copies d0 to the memory at an offset from a6, then compares the memory at an offset from a6 with 20, then branches if the comparison was less, then loads 19 into d0, then jumps to another point in the code.
- `format_scientific_stat_display`: Calls a formatting routine to convert a 32-bit fixed-point value into scientific notation, then computes the total display width by counting digits in the mantissa and exponent.
- `format_fixed_point_scientific`: Formats a 32-bit fixed-point value at offset -40 of the frame into scientific notation at the output pointer stored at offset 12, producing a mantissa with a decimal point followed by an 'E' and a signed exponent.
- `frag_move_addq_add_tst_bpl_neg_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then adds 6 to d0, then adds d0 to the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was not negative, then copies the memory at an offset from a6 to d0, then negates d0, then jumps to another point in the code.
- `format_fixed_point_number`: Formats a 32-bit fixed-point value at offset -40 of the frame into a decimal string at the output pointer stored at offset 12.
- `format_float_to_string`: Formats a fixed-point number stored as a 32-bit value at offset -40 of the frame into a decimal string at the output pointer at offset 12, writing an optional leading minus sign from a flag at offset -24, then either a digit sequence with a decimal point (when a mode flag at offset -44 is nonzero) or a zero followed by a decimal point and fractional digits.
- `copy_bytes_between_buffers_in_loop`: Decrements a counter at offset -12 from a6 and exits when it goes negative.
- `frag_movea_move_addq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 48 to the memory at a0, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `copy_characters_with_digit_padding`: Loops while a countdown counter at offset -40 of the frame is positive, copying bytes from a source pointer at offset -48 into an output buffer at offset 12 and incrementing both pointers each iteration; when the secondary delay counter at offset -12 reaches zero it writes a zero byte (decimal 48) as padding before resuming the copy.
- `frag_movea_move_addq_bra_2`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 48 to the memory at a0, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `emit_periodic_characters_to_buffer`: Writes a period character (decimal 46) into the output buffer pointed to by offset 12 of the frame, then loops decrementing a counter at offset -28; each iteration decrements a second counter at offset -12 and either writes a zero byte when that counter goes negative or copies one byte from a source pointer at offset -48 into the output buffer, advancing both pointers.
- `frag_movea_move_addq_bra_3`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 48 to the memory at a0, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `decrement_counter_copy_byte`: Decrements a 32-bit counter at offset -12 of the frame pointer by one, then branches forward if the result is negative.
- `format_signed_decimal_with_exponent`: Writes a leading zero and decimal point into the output buffer at offset 12 of the frame, then emits up to 10 digits from a digit-source pointer at offset -48 (padding with zeros if the digit counter at offset -12 goes negative), followed by an exponent marker character.
- `frag_movea_move_addq_bra_4`: Short code fragment that copies the memory at an offset from a6 to a0, then copies 48 to the memory at a0, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `write_dash_sign_for_negative_value`: Writes a dash character (decimal 45) into the output buffer pointed to by offset 12 of the frame and advances that pointer, then checks whether the value at offset -40 is non-negative; if it is negative, it writes another dash character, advances the pointer again, and negates the value in place.
- `format_number_with_plus_sign`: Writes a plus sign (decimal 43) into the output buffer, then converts the value at offset -40 of the frame to decimal digits by repeatedly dividing it by 10 via a division subroutine and storing each ASCII digit into a temporary table starting at offset -72.
- `fill_buffer_from_source_byte`: Checks that a mode flag at offset -16 of the frame is equal to 1 and that a remaining count at offset -4 is less than an available count at offset -36, then subtracts the remaining count from the available count.
- `frag_movea_move_addq_movem_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to the memory at a0, then copies the memory at an offset from a6 to a0, then adds 1 to a0, then copies a0 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `format_bcd_score_display`: Calls a helper routine to obtain a 32-bit value, then performs multi-digit BCD division by repeatedly shifting left and applying add-three corrections to produce decimal digits.
- `format_bcd_counter_with_carry`: Increments a 32-bit BCD counter stored at offsets 4 and 8 of the structure in a1, normalizing each nibble by adding 3 and propagating carries through a loop that shifts right until no carry remains.
- `frag_bsr_addq_bra`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `multiply_bcd_digit_by_ten`: Adds 4 to a word at offset 4 of the structure in a1, calls a short shift-and-decrement fragment, then calls a routine that multiplies a 64-bit value in d0 and d1 by ten.
- `multiply_bcd_with_exponent_check`: Clears register d6, then ORs d0 and d1 together to test whether the 64-bit value is zero, branching out if it is.
- `format_bcd_number_with_padding`: Fills a 20-byte BCD buffer at offset 10 of the structure in a1 with ASCII digit characters derived from a value, then right-aligns the result into an output buffer pointed to by offset 28 of the structure in a0, padding with spaces as needed.
- `frag_lsr_roxr_sub_bne_rts`: Short code fragment that shifts d0 right by 1, then rotates d1 right through the extend flag by 1, then subtracts 1 from d2, then branches if the last result was not zero, then returns.
- `multiply_64bit_by_ten`: Multiplies a 64-bit value held in d0 and d1 by ten using shifts and adds with carry, producing the high word in d0 and the low word in d1.
- `shift_bits_into_decimal_digits`: Runs a 64-iteration loop that shifts a 64-bit value in d0 and d1 left one bit at a time, moving each bit into a 16-bit accumulator in d6 and subtracting ten with a carry into d1 whenever the accumulator exceeds nine.
- `parse_floating_point_string`: Initializes four 16-bit fields at offsets 0, 2, 4, and 6 of the structure pointed to by a1 to zero, then calls a number-parsing routine with the string in d6.
- `parse_number_string`: Parses a character string pointed to by d6 into a numeric value stored in the structure at a1, handling an optional leading minus sign (sets bit 15 of the word at offset 4), digit accumulation with decimal point tracking (decrementing the count at offset 2 per fractional digit), and an optional exponent suffix marked by 'E' or 'e' with its own sign (bit 12) and mantissa built by shifting and adding.
- `frag_bsr_move_andi_add_clr_addx_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a1 to d6, then masks d6 with 15, then adds d6 to d1, then clears d6, then adds d6 and the extend flag to d0, then jumps to another point in the code.
- `frag_cmpi_bne_tst_addq_bra`: Short code fragment that compares d6 with 46, then branches if the last result was not zero, then tests the memory at an offset from a1, then branches if the last result was not zero, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `parse_decimal_input_accumulate`: Reads characters from register d6, accepting an optional sign ('E', 'e', '+', '-') that sets bit 12 of the word at offset 4 of the structure pointed to by a1, then accumulates decimal digits into the 16-bit value at offset 0 of a1 by shifting it left three positions (multiplying by ten) and adding the digit.
- `frag_move_andi_bne_movea_clr_bra`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 8192, then branches if the last result was not zero, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then jumps to another point in the code.
- `normalize_and_shift_value`: Reads a 16-bit count from offset 0 of the structure in a1, negates it if bit 12 is set in the word at offset 4, and adds the result to the word at offset 2.
- `frag_tst_beq_bmi_moveq_add_bsr_subq_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then branches if the last result was negative, then loads 4 into d2, then adds d2 to the memory at an offset from a1, then calls another routine (2 times in a row), then subtracts 1 from the memory at an offset from a1, then jumps to another point in the code.
- `frag_bsr_addq_bra_2`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a1, then jumps to another point in the code.
- `store_value_set_done`: Stores a 64-bit value through a result pointer held in the frame and sets the done flag in the result record to one.
- `frag_move_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d6, then branches if the last result was zero, then copies 0 to the memory at an offset from a0, then returns.
- `invoke_handler_and_update_state`: Saves registers d0-d5 and a0-a2 on the stack, loads a function pointer from offset 16 of the structure in a0, and calls it via jsr.
- `frag_move_andi_beq_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to the stack, then masks the top of the stack with 2048, then branches if the last result was zero, then loads 255 into d6, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `frag_move_and_bne_moveq_bra`: Short code fragment that copies d0 to d2, then masks d0 with an address, then branches if the last result was not zero, then loads 0 into d0, then loads 0 into d1, then loads 0 into d2, then jumps to another point in the code.
- `shift_sign_bits_to_result`: Shifts the value in D1 left ten times, moving the bit shifted out of D1 into D0 at each step, then returns D0 with its top bit set.
- `normalize_extended_floating_point`: Normalizes a 96-bit floating-point mantissa held across d0, d1, and d3 with an exponent in the low word of d2.
- `normalize_floating_point_mantissa`: Decrements an exponent in d2 by 1, shifts a 64-bit mantissa left by one bit across d0 and d1, and tests bit 14 of d0 to determine if the mantissa is already normalized.
- `frag_move_jsr_moveq_bra`: Short code fragment that copies 1 to the stack, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_jsr_swap_or_clr_lea_moveq_bra`: Short code fragment that copies 2 to the stack, then calls another routine, then copies 32752 to d0, then swaps the halves of d2, then merges d2 into d0, then swaps the halves of d0, then clears d0, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d1, then jumps to another point in the code.
- `init_intuition_request`: Opens the intuition library, stores the handle in a global variable, and performs an auto request with fixed dimensions.
- `frag_link_cmpa_bcc_jmp`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `copy_block_and_program_cia_chip`: Copies 20 bytes from a global buffer into a caller-provided destination, writes a bit mask to the CIAA Data Direction Register A and sets CIAB data direction and peripheral registers to 255, stores a computed bit-shifted value and a longword into the output buffer, then writes several fixed values to custom chip blitter and display registers.
- `frag_link_movem_cmpa_bcc_jmp`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `set_ciab_disk_select_from_parameter`: Sets bit 7 of CIAB port B, then clears the bit selected by the parameter byte and its inverted second byte, writing the result back to CIAB port B.
- `frag_link_cmpa_bcc_jmp_2`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_move_ori_unlk_rts`: Short code fragment that copies a fixed memory address to d0, then merges 120 into d0, then copies d0 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `frag_cmpa_bcc_jmp`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_link_cmpa_bcc_jmp_3`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_move_asr_subq_tst_beq_bsr_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then shifts d0 right by 2, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_cmpa_bcc_jmp_4`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_movea_tst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then tests the memory at an offset from a0, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `update_flag_and_call_helpers`: Sets byte at offset 1 of a caller-supplied structure to 1, then calls three subroutines in sequence: one with the structure pointer, one with the same pointer again, and one with the constant an address.
- `frag_link_cmpa_bcc_jmp_5`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `pulse_ciab_motor_line_low_then_high`: Reads CIAB port B, clears bit 0 to drive the motor line low, then sets bit 0 high again and calls a delay routine with 3000 before returning.
- `frag_link_cmpa_bcc_jmp_6`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `wait_for_fire_button_release_press`: Clears a word at offset 6 of a parameter structure, sets bit 2 in CIAB_PRB to disable fire buttons, waits in a loop until any fire button is pressed by polling CIAA_PRA, then sets bit 1 to enable fire buttons and waits until all fire buttons are released, calls another routine with value 15000, and returns.
- `set_fire_button_and_check_port`: Reads the CIAA Peripheral Data Register A, sets bit 1 to enable fire buttons, writes it back, then reads CIAB Peripheral Data Register B and clears bit 4; if the result is nonzero it branches away, otherwise it pushes a stack parameter and calls another routine.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies 15000 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_movem_cmpa_bcc_jmp_2`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `control_floppy_drive_motor_track`: Compares a new track value from parameter offset 12 against the current word at offset 6 of a structure pointed to by offset 8.
- `control_floppy_motor_direction`: Compares two stack locals to decide whether to set or clear bit 2 of the CIAB port B register, then calls a delay routine with argument 200.
- `pulse_motor_with_direction`: Sets bit 2 of the CIAB port B register, calls a delay routine with argument 200, then compares two stack locals.
- `set_ciab_bit_and_delay_loop`: Sets bit 1 in the CIAB port B register, then computes a difference between two stack locals as a countdown value.
- `wait_then_store_record_word`: Calls a delay helper with the constant 15000, then takes a word from the second stack parameter and stores it at offset 6 of a record pointed to by the first parameter, and passes that record pointer to another subroutine.
- `frag_link_movem_cmpa_bcc_jmp_3`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `poll_joystick_fire_button`: Stores the Custom chip base address and a data pointer into a structure, sets a word at offset 156 to 2, and stores the data pointer at offset 32.
- `poll_ciaa_fire_button`: Reads a word from offset 30 of a structure pointed to by a frame local, then tests bit 1 of a flag byte.
- `frag_link_cmpa_bcc_jmp_7`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_movea_tst_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_movea_clr_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at an offset from a0, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_cmpa_bcc_jmp_8`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_move_movea_or_unlk_rts`: Short code fragment that copies an address to the memory at an offset from a6, then copies 32767 to d0, then copies the memory at an offset from a6 to a0, then copies d0 to the memory at an offset from a0, then copies 49152 to d1, then copies the memory at an offset from a6 to d0, then merges d1 into d0, then copies d0 to the memory at an offset from a0, then removes the stack frame held in a6, then returns.
- `frag_link_movem_cmpa_bcc_jmp_4`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `extract_and_compare_shifted_values`: Masks the low 4 bits of the long at offset 16 from a6 into d0 and stores it as a byte at offset -5 from a6, then arithmetic-shifts the same long right by 4 and stores the result at offset -10 from a6.
- `frag_move_subq_tst_beq_addq_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from the memory at an offset from a6, then tests d0, then branches if the last result was zero, then adds 2 to the memory at an offset from a6, then jumps to another point in the code.
- `read_bits_from_compressed_stream`: Reads a word from a pointer at frame offset 12, shifts a parameter right by 4 to get a count, and stores it locally.
- `shift_and_advance_bit_reader`: Shifts d7 left by 16 bits, advances a pointer in the stack frame by 2, and increments a local counter.
- `traverse_binary_search_tree_2`: Adds a word from a pointer at stack offset 12 to register d7, then shifts d7 left by a count stored in a byte at offset negative 5 from a6.
- `traverse_binary_search_tree`: Doubles a register value each iteration, increments a byte counter at offset -5 from a6, and when that byte reaches 10 resets it to zero and advances a pointer at offset 12 by 2.
- `frag_moveq_movea_move_add_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d0, then adds d0 to d7, then jumps to another point in the code.
- `frag_link_movem_cmpa_bcc_jmp_5`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `iterate_nibble_pairs_with_loop`: Reads a longword from offset 12 of the frame, masks the low nibble into a byte at offset -9, shifts the longword right by 4 bits and stores it at offset -14.
- `combine_shifted_words_with_bit_offset`: Reads two consecutive 16-bit words through the pointer at offset 8 from a6, advancing that pointer by 2 after the first read.
- `frag_link_cmpa_bcc_jmp_9`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `allocate_memory_block_via_library`: Stores 11 into a local frame variable at offset minus 24, pushes two constants (a fixed address and 28400) onto the stack, calls an external library function via an absolute-address jump-subtract-register, adds 8 to the stack pointer, stores the returned pointer into a global long, and tests it for zero before returning 1.
- `decompress_and_load_file_data`: Calls a sequence of subroutines passing a global pointer and stack arguments to process file headers and metadata, storing intermediate results in locals.
- `compute_checksum_and_free_memory_2`: Adds 16 to a stack local, pushes four arguments including constants 3778 and 924A along with a global pointer, and calls a routine via bsr.
- `compute_checksum_and_free_memory`: Computes a difference between two stack locals, calls two library routines with constant 5000 in d1, and stores the second result.
- `xor_checksum_over_data_block`: Loops over a data block by calling another routine with incrementing addresses (starting at an offset stored at -16 from a6, stepping by 1 each iteration).
- `frag_move_eor_movea_jsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then exclusive-ors d0 into the memory at an offset from a6, then copies a fixed memory address to a0, then copies 28400 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_movea_jsr_move`: Short code fragment that copies a fixed memory address to a7, then calls another routine, then copies 20 to the stack, then calls another routine.
- `frag_asl_addq_rtr`: Short code fragment that shifts d6 left by d2, then adds 8 to the memory at a0 (2 times in a row), then adds 8 to a6, then restores the condition codes and returns.

### GFL Championship Football (1986)(Activision).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### GFL Championship Football (1986)(Activision).adf bytes 827904-830464 (code never loaded by a reference run)

- `negate_value_and_call_library`: Negates the sum of a 16-bit value pointed to by a1 and the zero-extended byte in the condition code flags register, storing the result back through a1.
- `call_library_vector_156`: Library stub: loads a library base from a global variable and calls the library function at offset minus 156 of that base, returning its result to the caller.

### GFL Championship Football (1986)(Activision).adf bytes 888832-889856 (code never loaded by a reference run)

- `cleanup_and_reply_message`: Calls another routine at an absolute address, then if a global message pointer is non-null, conditionally closes two library handles via function pointers at offsets -36 from a6, calls Forbid on the Exec library, replies to the message using ReplyMsg with that pointer, and restores registers d1-d6/a0-a6 and the stack frame before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_link_move_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a fixed memory address, then removes the stack frame held in a6, then returns.
