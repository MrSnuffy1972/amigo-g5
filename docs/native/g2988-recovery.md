# Game 2988 (bubble pop memory (1997)(software of sweden)(aga)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02988). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908788 top-level bytes in 18 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 285 of 285 named (0 author symbols), 285 of 285 described (69 by rule, 177 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 298 of 298 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9353 of 9353 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 412901 |
| code | 36144 |
| data | 184176 |
| padding | 4207 |
| unused | 271360 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:SetMap | 13 | 653 | 31 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:256 | 1 | 350 | 11 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MegaEcho | 2 | 192 | 11 |
| QUARTZ | 1 | 3 | 1 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryAGA | 10 | 3830 | 107 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:. | 2 | 233 | 8 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryECS | 10 | 3822 | 107 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 2 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:.#unpacked | 3 | 217 | 6 |

## Cases handled

- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 35 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- bubble pop memory (1997)(software of sweden)(aga)/Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:.: PowerPacker 3.0 (xfd) stream found by ancient scan (3300 -> 6884 bytes) but only 0 of 2 sampled windows are in reference RAM: not used
- .: code lead from fmtread (6884 bytes, hunk exe), 0 of 2 windows confirmed in reference RAM (hunk exe, relocatable: no RAM confirmation needed): recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 immediate

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:SetMap

- `parse_command_line_and_init`: Allocates 412 bytes of clear memory for a work structure, opens dos.library (alerting with code an address on failure), then parses a command-line string into argument tokens stored in the structure, handling quoted strings and escape sequences where *N becomes newline and *E becomes ESC.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_switch`: Library stub: loads its arguments and the exec library base, calls Switch and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_super_state`: Library stub: loads its arguments and the exec library base, calls SuperState and returns its result to the caller.
- `invoke_optional_handle_routines`: Calls a routine with each of several global handle values when they are set, passing one global by reference, then always calls it with a fixed handle and the incoming argument.
- `store_arguments_and_call_helpers`: Stores its two arguments into two global variables, then calls one helper with a fixed set of arguments that includes a global address and constants.
- `resolve_keymap_name_and_open`: Chooses a keymap name from the icon tool types, a command-line argument or the default, and converts it to lower case.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_240`: Library stub: loads a library base from a global variable and calls the library function at offset minus 240 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `call_library_vector_498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `call_global_library_function`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `format_buffer_and_checksum`: Calls RawDoFmt with a format string and argument list to produce a formatted string into a 140-byte stack buffer, then computes a rolling checksum over the buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:256

- `close_libraries_and_restore_stack`: Saves registers d2-d7 and a2-a6 on the stack, stores the stack pointer into a global variable, calls two sub-routines for initialization, then conditionally closes two libraries via exec.CloseLibrary if their global pointers are non-zero, before restoring the saved registers and returning.
- `parse_command_and_dispatch`: Reads four bytes from a buffer in d7 into a local table, then compares them (after byte-swapping and lowercasing) against command strings 'on', '*ffo', and 'info'. On a match it calls the corresponding handler routine; otherwise it exits early.
- `open_libraries_and_initialize`: Finds the current task via exec.FindTask, checks a field at offset 172 of the task structure, then opens two libraries sequentially via exec.OpenLibrary, storing each base pointer into a global variable.
- `send_message_and_wait_reply`: Calls a library function with parameters from global variables at offsets 160, 0, and 0 of the base pointer in a5, then links two static nodes into a doubly linked list and stores a value derived from a table address shifted right by 2 into offset 20.
- `allocate_tagged_data_node`: Walks a linked list starting from offset 120 of the structure in a2, checking each node for the tag value a fixed address at offset 4 and a flag equal to 1 at offset 96.
- `remove_linked_list_node`: Traverses a linked list starting from a pointer at offset 120 of a structure in a2, following next-pointers until a node whose field at offset 96 equals 1 is found.
- `search_linked_list_for_tag`: Walks a linked list starting from the pointer at offset 120 of a2, checking each node for the four-byte tag 'DAS\0' at offset 4 and a version field equal to 1 at offset 96.
- `copy_struct_fields_via_calls`: Copies word-sized fields from a source structure in a2 into a destination buffer pointed to by a4, making three library calls through a global function table at offsets -168, -288, and -414/-420.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `filter_linked_list_nodes`: Copies fields from offsets 32 and 54 of the source structure in a2 into a destination buffer pointed to by a4, clearing them in the source.
- `close_window_and_cleanup`: Clears specific bits and sets the lowest two bits of a flags field at offset 24, unlinks seven nodes from a doubly linked list starting at offset 96, copies dimensions to offsets 32 and 54, calls graphics library routines to move and size the window, then frees resources.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MegaEcho

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `parse_command_line_arguments`: Stores incoming parameters into global variables, then loops reading characters from an input buffer: it skips spaces, matches tokens against patterns using a case-insensitive comparison routine, and parses decimal numbers via a helper.
- `parse_decimal_from_input_line`: Reads characters from a global input buffer pointer, skipping spaces until a non-space is found or a newline terminates parsing.
- `frag_movem_bsr_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `write_and_compare_until_match`: Loops by calling a write routine with a buffer in d2, then calls dos.Delay using a global delay value.
- `frag_movea_tst_bne_move_sub_subq_rts`: Short code fragment that copies d2 to a0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then copies a0 to d3, then subtracts d2 from d3, then subtracts 1 from d3, then returns.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `open_dos_and_get_streams`: Calls exec.OpenLibrary with a name for dos.library and stores the resulting library base in a global variable.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `match_pattern_case_insensitive`: Compares characters from a global input buffer against a pattern in a4, masking each input byte with 95 for case-insensitive matching.
- `frag_tst_bne_addq_rts`: Short code fragment that tests the memory at a4 (advancing a4), then branches if the last result was not zero, then adds 1 to a4, then returns.

### QUARTZ

- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryAGA

- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `wait_for_port_then_reply`: Finds the current task and, when its message-port field is empty, waits on the port and fetches a message.
- `initialize_main_game_loop`: Opens graphics.library and intuition.library, sets task priority to 127, installs a custom vertical-blank interrupt handler saving prior INTENA and DMACON values, then enters a state machine dispatching on a mode byte at offset 6 of a global structure comparing against values 240 and 241.
- `run_main_game_loop`: Contains a large state machine that dispatches on a mode byte at offset 6 of a global structure (comparing against values decimal 240 and 241) and multiple global word variables to select display layouts.
- `lock_screen_and_set_display_mode`: Calls intuition.LockPubScreen to obtain a Workbench screen pointer.
- `restore_screen_and_unlock`: Checks if a global screen pointer is non-null; if so, it restores a saved display mode value into the tag list, calls graphics.VideoControl on the screen's ViewPort ColorMap, then calls intuition.MakeScreen and intuition.UnlockPubScreen to release the locked public screen.
- `frag_move_bsr_rts`: Short code fragment that copies 800 to a fixed memory address, then copies 8582 to a fixed memory address, then calls another routine, then returns.
- `store_byte_to_offset`: Stores the value 32 into a word at offset 92 of a structure, then restores the saved registers and returns.
- `initialize_coordinate_tables`: Fills multiple global tables with coordinate data: writes zero or 256 into alternating word fields of an eight-entry table at offset 6, then loops seven times writing incrementing values (starting from zero, step 40) into two-word pairs in another table.
- `frag_cmpi_bne_dbra_rts`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `set_blitter_source_dimensions`: Stores a source width of 159 pixels and a source height of 255 pixels into fields at offsets 64 and 68 of the structure in a6, clears the field at offset 100, then sets blit source pointers and dimensions (width 200, height 20) at offsets 80, 84, and 88.
- `setup_display_from_indices`: Reads two index values from global variables, checks bit 6 of a status byte at offset 2 of the structure in a6, and if clear sets a color value to red and two other fields to a dark color.
- `compute_sprite_source_dimensions`: Computes two source coordinates by reading a global value divided by eight and another global shifted left by two, indexing into a lookup table with the latter to add offsets to both base pointers.
- `initialize_display_sprite_list`: Checks bit 14 of a status word at offset 2 of the structure in a6; if set, returns immediately.
- `initialize_display_object_table`: Checks bit 14 at offset 2 of the structure pointed to by a6, and if set writes red (a fixed address) at offset 68 and two values of a fixed address at offsets 96 and 100.
- `process_memory_pair_matching`: Checks whether two cards are active and not yet matched, compares their type values from an array of 8-byte entries, and if they match clears both entries and decrements a remaining-pairs counter; if they do not match, it writes sprite rendering data (color, dimensions, graphics pointers) into a structure at offset 64 in a6 for each card to display them temporarily before resetting.
- `render_two_digit_score_display`: Reads a 16-bit value from the address in a0, divides it by 10 to get the tens digit and takes the remainder for the ones digit, converts both to ASCII by adding 48, and stores them as a two-character string.
- `init_sprite_display_list`: Initializes two sets of display parameters by iterating over nested loops (3 rows, 7 columns each), computing source addresses from lookup tables indexed by row and column offsets.
- `initialize_display_layout_parameters`: Calls several initialization subroutines in sequence, then stores the value 21760 into a global pointer variable.
- `setup_object_from_table`: Computes an address by indexing into two lookup tables using d0 and d2, then stores it along with related pointers and constants into fields at offsets 64 through 100 of the structure pointed to by a6.
- `configure_sprite_display_entries`: Configures three groups of sprite display entries through the structure pointed to by a6: one entry with white color, 24 loop iterations setting red color from successive table indices, and one final entry with white color.
- `initialize_display_objects`: Computes screen positions from lookup tables and stores object properties (color red, dimensions, coordinates, sprite pointers) into a structure at offsets 64 through 88 of the base pointed to by a6, repeating for a single object, then looping 128 times to initialize additional objects with varying vertical offsets, and finally storing one more object before returning.
- `set_memory_layout_variant_zero`: Reads two global index values and a toggle flag, selects one of two data addresses based on the toggle, computes a screen position from the indices via lookup tables, then writes that position, the selected address, and constants into fields at offsets 64 through 88 of the structure in a6.
- `setup_display_with_bit14_check`: Reads two global indices to compute a bitmap pointer via lookup tables, then checks bit 14 of the word at offset 2 in the structure pointed to by a6; if clear, sets fields at offsets 68 (to -1), 96 and 100 (both to an address), stores two derived height values at offsets 66 and 64, and writes the computed bitmap pointer, palette addresses, and control word 9219 at offsets 72 through 88.
- `shuffle_table_entries_randomly`: Loads a base address of a word-entry table, then loops 99 times.
- `initialize_memory_grid_layout`: Runs a nested loop (outer 4 iterations, inner 8 iterations) that computes screen positions from global index tables and writes each cell's position, data pointer, and control word 18947 into the structure in a6 at offsets 64 through 88.
- `copy_tile_pattern_data_periodically`: Decrements a global countdown word; when it reaches zero, resets it to 55 and copies either 16 or 8 words (depending on whether a global index is negative) from a source table at offset 23698 into two destination tables spaced 320 bytes apart, indexed by the current pattern number.
- `build_coordinate_lookup_tables`: First zeroes 200 longwords in a table at offset 20156, writing each entry as an incrementing multiple of 320.
- `process_two_indexed_table_entries`: Calls a synchronization routine, then reads a global word index at offset 1AF6, shifts it left by 2 to index into a pointer table at offset 1AF8, loads the resulting address into a0 and sets a1 to a fixed data area, then calls three subroutines with those pointers.
- `decode_lz_compressed_block`: Decodes one LZ-compressed block by reading tokens from a packed bit stream via the depacker bit-reader helpers, writing decoded bytes downward into an output buffer pointed to by a1.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `initialize_display_entity`: Selects display parameters based on a mode value in d2, then iterates over a null-terminated character string starting at a global pointer indexed by d3.
- `read_mouse_port_axes`: Reads two bytes from the JOY0DAT register at custom chip offset decimal 10 and decimal 11, computes signed deltas from previously stored values with wraparound correction at plus or minus 128, accumulates each axis into a running position clamped between 0 and 192 for the first axis and 0 to 288 for the second, then stores the inverted remaining distance to the upper bound into global variables.
- `build_moves_display_grid`: Copies bytes from a source data block into a destination buffer in a nested loop (9 rows by 11 columns with stride adjustments), then converts single-byte values at offset 12 of each source row into two-digit ASCII pairs (tens and ones) placed into the destination buffer.
- `open_dos_library_and_query`: Calls OldOpenLibrary with a library name string to open dos.library, stores the returned base pointer in a global variable, then calls two function vectors at offsets minus 54 and minus 60 from the library base to retrieve two values stored into separate globals, before branching to another routine.
- `call_library_vector_48_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `poll_keyboard_for_key_75`: Checks CIAA interrupt control register bit 3 for a keyboard interrupt, then reads the serial data register and pulses the CIAA control register bits 6 and 5 to acknowledge.
- `cycle_table_and_poll_keyboard`: Waits for byte at offset 6 of the structure in a6 to equal decimal 63 then decimal 79, decrements a countdown counter and when it reaches zero copies a word from a table into a global variable cycling through 32 entries.
- `read_keyboard_scancode_buffer`: Reads the CIAA keyboard serial data register when bit 3 of the interrupt control register indicates a keyboard event, pulses bit 6 of the CIAA control register to acknowledge it, then maps the raw scancode byte through a long comparison chain to an ASCII character and appends it to a null-terminated buffer tracked by a global index.
- `initialize_display_counters_and_scan`: Stores a control word at a global variable, then loops 16 times over 8 blocks of data starting at increasing offsets from a chip-memory table, calling a nibble-matching scan routine for each block and finally another routine with d0 set to 1.
- `count_matching_nibbles_in_words`: Loops over a count in d5, reading 16-bit words from a1 and testing each of three nibbles (masked by d2) against a threshold in d7.
- `decrement_counters_and_reset_control`: Loops 16 times over the same 8 data blocks as R1, calling a decrement-nibble-counter subroutine for each block and then another routine with d0 equal to 1, after which it stores a different control word at the global variable used by R1.
- `decrement_nonzero_nibble_counters`: Loops over a count in d5, reading a 16-bit value at offset 2 of each 4-byte structure in a0.
- `frag_cmpi_bne_dbra_rts_2`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `compute_pseudo_random_value`: Reads a global accumulator word, multiplies it by the value at offset 6 of the structure in a6, adds decimal 39, and stores the result back.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_move_bsr_lea_addq_lsl_adda_rts`: Short code fragment that merges 0 into d0, then copies 17 to d1, then calls another routine, then loads the address of a location in the code into a0, then adds 4 to a0, then shifts d0 left by 2, then adds an indexed entry from a0 to a2, then loads the address of a location in the code into a4, then copies an indexed entry from a0 to the memory at a4, then returns.
- `build_rectangular_grid_table`: Fills a table starting at a global address with entries of five words each in a nested loop of 3 outer rows and 7 inner columns.
- `find_containing_grid_cell_index`: Iterates over 33 entries of a table at a global address, each entry being five words defining an active flag and a bounding box.
- `fill_sprite_entry_table`: Fills a global table with 3 rows of 3 entries, each entry being 8 words.
- `initialize_display_layout_parameters_2`: Calls two subroutines for grid and sprite table setup, then fills a ten-entry longword table with values starting at 0 incrementing by 4, followed by another ten-entry table starting at 11840 also incrementing by 4.
- `check_flags_then_branch_out`: Tests three word-sized values at PC-relative offsets: the first must be nonzero, the second must also be nonzero, and the third (at a different offset) must equal zero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `find_first_matching_table_entry`: Scans up to 4 entries of a global table, each 10 bytes wide, testing whether a computed x coordinate (from a global value plus 4) falls between the entry's two x bounds and a global y value falls between its two y bounds.
- `find_single_matching_table_entry`: Tests only the first entry of a global table against a computed x coordinate (from a global value plus 4) and a global y value using four signed range comparisons.
- `write_display_parameters_and_initialize`: Stores five 16-bit values (1, 136, 174, 173, and 190) sequentially into a global data area using post-increment addressing.
- `setup_name_entry_display_screen`: Calls a setup routine, fills 12 bytes of a buffer with space characters (ASCII 32) and zeroes a following word, then calls a display-entity initializer and draws three text strings at positions (60, 64), (68, 78) and (112, 128) by calling a text-drawing routine for each.
- `setup_main_menu_display_screen`: Calls several initialization subroutines, then draws four menu items by passing mode values 62, 82, 102 and 122 to a display-entity initializer, followed by placing four text labels at positions (136, 64), (107, 84), (103, 104) and (138, 124) via a text-drawing routine.
- `initialize_rectangle_region_table`: Writes 3 entries of 5 words each into a global table.
- `set_display_window_parameters`: Computes a pointer from several global base addresses and offsets, then writes color registers, coordinate bounds, pointer values, and a control word into fields of the structure pointed to by a6.
- `setup_display_sprite_blocks`: Sets up three groups of display sprite blocks by writing color values (red at offset 68, two dark-color pairs at offsets 96 and 100), position coordinates at offsets 64 and 66, source/destination pointer addresses at offsets 72 through 84, and a control word at offset 88 into the structure pointed to by a6.
- `setup_display_element_records`: Reads width and height values from two indexed lookup tables using parameters in d0 and d2, then writes three display element records into a structure pointed to by a6 at offsets 68 through 88, setting color fields to red and green constants, storing the table-derived dimensions, bitmap pointers, and type flags of 1032, 520, and 1544 respectively.
- `configure_sprite_display_entries_2`: Configures three groups of sprite display entries by writing color values, position offsets, bitmap pointers, and control words into consecutive fields at offsets 64 through 88 of a structure pointed to by a6.
- `initialize_display_entry_variant_one`: Computes a pixel-data pointer from two lookup tables indexed by constants 50 and 178, then waits until bit 6 of the status byte at offset 2 in a6 is clear.
- `initialize_display_entry_variant_two`: Computes a pixel-data pointer from two lookup tables indexed by constants 102 and 15, then waits until bit 6 of the status byte at offset 2 in a6 is clear.
- `setup_display_sprite_entries`: Sets up display sprite entries by writing color, dimension, position, and bitmap pointer fields into a structure pointed to by a6, repeating for three groups: one entry, a loop of 120 entries with incrementing offsets, and a final entry.
- `setup_display_sprite_entries_2`: Sets up three display sprite entries in the structure pointed to by a6, each time waiting on bit 6 of the status byte at offset 2 before writing.
- `insert_character_into_sorted_list`: Reads a byte from a global variable and compares it against entries in a table of 13-byte records; if the new value is not greater than the last entry it returns, otherwise it searches backward through up to 9 records to find the insertion point, shifts subsequent records downward by 13 bytes, copies 11 characters from a buffer into the vacated slot and writes the new byte as a terminator.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 32 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `write_history_file_to_disk`: Opens the dos.library, opens a file named by a global string in mode 1006 (write), writes 130 bytes from a global buffer to that file, then closes the file.
- `read_history_file_from_disk`: Opens the dos.library, opens a file named by a global string in mode 1005 (read), reads 130 bytes into a global buffer if the open succeeded, then closes the file.
- `initialize_timer_and_wait`: Disables DMA, stores its own address into a global pointer at offset 120, enables interrupts, then configures CIA-A timer registers (CRA to 8, TAHI to 52, TALO to 30) and clears the interrupt flag.
- `update_audio_channel_volumes`: Loops over three audio channel entries of 32 bytes each, reading command bytes and data from a source table at a global pointer, copying fragment parameters into per-channel state, calling a handler routine via a jump table indexed by a command byte, then computing a volume value as the product of a stored word and a global scale factor shifted right by 6 bits and writing it to the AUD0LCH register.
- `compute_fragment_scales_update`: Loops over fragment entries advancing by 64 bytes, computing a scaled value from each entry's field at offset 2 multiplied by a counter stored at offset 54 of the main structure in a0 (shifted right by 6) and writing it to offset 8 of the output record pointed to by a5.
- `frag_move_beq_ext_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then sign-extends d0, then copies a location in the code to d0, then calls another routine, then jumps to another point in the code.
- `compute_fragment_scales_and_update`: Loops over fragment entries advancing by 64 bytes, computing a scaled value from each entry's field at offset 2 multiplied by a counter at offset 54 of the structure in a0 (shifted right by 6) and storing it at offset 8 of successive 16-byte records in a5.
- `clamp_dma_counter_and_loop_transfers`: Compares d0 against decimal 64; if greater, clamps it to 64 and stores the result as a word at offset 54 of the structure in a0.
- `advance_dma_playback_position`: When a flag at offset 26 of the structure in a0 is zero, increments a pointer at offset 16 by 16 bytes and a counter at offset 24; when that counter reaches 64 it resets to zero and updates a word at offset 22 from a global table index, wrapping to zero if it exceeds another global limit.
- `setup_dma_transfer_3`: Selects a source index by zeroing a flag at offset 26 and computing its bitwise complement clamped to 63, or by incrementing a counter at offset 22 with wraparound when it reaches a limit.
- `setup_dma_transfer`: Loads a word from a table, clears a word at offset 28 of a structure, performs bitwise operations and shifts to calculate values, writes a longword to offset 50, a word to offset 16, and a word to offset 48 of the structure, then configures hardware registers and an interrupt before returning.
- `advance_dma_pointer_and_enable`: Adds 48 to a longword at offset 120 of a global structure pointed to by another global, writes a word from a global into CUSTOM_DMACON, sets CIAB_CRA to 25, and writes 8192 to CUSTOM_INTREQ to enable DMA channels.
- `program_audio_and_timer_registers`: Copies audio channel length and control values from a table into four sets of custom audio registers, subtracts 676 from a stored value at offset 120 of another global, writes timer low and high bytes to CIAB, sets CIAB control register to 25, and triggers an interrupt request.
- `frag_move_andi_lsr_ext_add_jmp`: Short code fragment that copies d1 to d0, then masks d1 with 15, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `toggle_bit_and_dispatch_jump`: Masks a longword through an unaffiliated pointer with a constant, toggles bit (d1 mod 8) at the byte pointed to by an unaffiliated register plus offset 194 from d0, then performs an indirect jump through a table indexed by bits 4-7 of d1.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a2, then returns.
- `update_structure_from_table`: Calculates two indices using a register value and data from a structure, fetches two 16-bit words from a table, stores them at specific offsets in the structure, and finally stores the initial word of the structure.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a2 to the memory at an offset from a2, then copies d0 to the memory at an offset from a2, then returns.
- `frag_andi_move_sub_cmpi_bgt_clr_rts`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then subtracts d1 from d0, then compares d0 with 107, then branches if the comparison was greater, then copies 108 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_andi_move_add_cmpi_blt_clr_rts`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then adds d1 to d0, then compares d0 with 908, then branches if the comparison was less, then copies 907 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_tst_beq_move_moveq_rts`: Short code fragment that tests d1, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then tests d5, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at a2, then loads 0 into d5, then returns.
- `clamp_value_against_limit`: Loads a limit word from offset 30 of the structure in a2 and exits if it is zero, otherwise loads the current value from offset 0 into d2, subtracts a step from offset 24 if the current value exceeds the limit, clamps d2 to the limit if the result goes negative, and clears the word at offset 16 when that occurs.
- `frag_add_cmp_blt_move_clr_rts`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then clears the memory at an offset from a2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_lsr_ext_add_rts`: Short code fragment that copies d1 to d0, then masks d1 with 15, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a2, then returns.
- `calculate_scaled_offset`: Loads a 16-bit value from offset 42 of a2, multiplies it by a value from offset 40 of a2, shifts the result right by 7, adds the value at a2, and stores the result in offset 6 of a5.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `subtract_nibble_from_counter`: Takes the low nibble of d1 and subtracts it from the word at offset 2 of the structure in a2; if the result is negative it clears that word to zero, otherwise it leaves the value unchanged.
- `frag_add_cmpi_ble_moveq_move_bra`: Short code fragment that adds d1 to d2, then compares d2 with 64, then branches if the comparison was less or equal, then loads 64 into d0, then copies d0 to the memory at an offset from a2, then jumps to another point in the code.
- `store_and_clamp_against_limit`: Stores d2 into the word at offset 2 of the structure in a2, loads a limit from offset 30 and exits if zero, otherwise loads the current value from offset 0, subtracts a step from offset 24 if it exceeds the limit, and clamps to the limit if the result is negative.
- `frag_add_cmp_blt_move_rts`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `adjust_offset_with_clamping`: Clears d1 and branches forward, then in the fall-through path extracts a low nibble from d1 and subtracts it from the word at offset 2 of a2 clamping to zero if negative, or adds the high byte of d1 to that word clamping to 64 if it exceeds 64, storing the result back.
- `load_character_data`: Validates a game data file using a magic number, scans character definitions to calculate volume and pitch values, and structures character position, size, and data offsets into a table.
- `reset_audio_hardware`: Clears a global word variable to zero, sets the DMA controller register with a value from memory, writes a longword value to an offset of 120 in a structure pointed to by a0, and sets four audio volume registers to zero before returning.
- `frag_movem_lea_movea_btst_beq_pea_jmp`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies a fixed memory address to a6, then tests bit 0 of the memory at an offset from a6, then branches if the last result was zero, then loads the address of a location in the code into a5, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_move_movem_rts`: Short code fragment that copies d0 to the memory at a0, then restores saved registers from the stack, then returns.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:.

- `process_hunks_relocate_program`: Walks through Amiga hunk headers (type codes 1004, 1003, 1010) in a loaded program image, allocating memory for each data hunk via AllocMem and copying hunk data into it, relocating absolute long references by adjusting them to the new addresses.
- `free_stack_frame_and_exit`: Decrements D1 by 1 in a loop until it reaches zero (the Ghidra-visible portion).
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_bitfield_run_data`: Reads a length byte from the input stream pointed to by a0, extracts bit fields of width 1 and then either width 7 or width 3 using a bitfield extraction subroutine, and copies bytes into an output buffer in a3.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `extract_bitfield_from_stream`: Extracts a bit field of a given width (in d0) from a 32-bit value in d5, shifting right by the shift amount in d4 and collecting bits into d1 via rotate-left through the extend flag.
- `read_hardware_and_trap`: Reads a 16-bit value from hardware register at offset 3085 through base in a2 into d4, executes a supervisor trap number 6, then ORs d2 into d0.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryECS

- `frag_bsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `wait_for_port_then_reply_2`: Finds the current task and, when its message-port field is empty, waits on the port and fetches a message.
- `initialize_and_run_main_loop`: Finds the current task and raises its priority to 127, opens two libraries by name (one of which must succeed or the routine exits), loads a view, waits for two vertical blank frames, then saves and masks interrupt enables, DMA controls, and interrupt requests while disabling CIA-A interrupts.
- `run_main_game_loop_2`: Main game loop that initializes display objects via multiple sub-routine calls, then repeatedly checks a state byte at offset 6 of the structure in a6 for values 240 and 241 to branch into different phases.
- `switch_display_mode_pair`: Locks a public screen by name, then calls VideoControl twice on the screen's ViewPort colormap using a tag list to switch between two display modes.
- `restore_previous_display_mode`: Checks that a global screen pointer is non-null, restores a saved tag value into the tag list, calls VideoControl on the screen's ViewPort colormap to revert the display mode, then calls MakeScreen and UnlockPubScreen on the same screen.
- `frag_move_bsr_rts_2`: Short code fragment that copies 800 to a fixed memory address, then copies 8716 to a fixed memory address, then calls another routine, then returns.
- `store_byte_to_offset_2`: Stores the value 32 into a word at offset 92 of a structure, then restores the saved registers and returns.
- `initialize_sprite_data_tables`: Clears eight 8-byte entries at a global table by writing zero words at offsets 2 and 6 of each entry.
- `frag_cmpi_bne_dbra_rts_3`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `set_blitter_full_screen_fill`: Configures the blitter through a hardware register block pointed to by a6, setting control and dimension registers for a full-screen operation with specific source and destination addresses.
- `blit_single_sprite_to_screen`: Reads two global indices, computes a source address by indexing into two lookup tables with those indices, then writes blitter registers through a6 to set dimensions, source pointer, mask pointers, and destination pointer for a single sprite transfer.
- `blit_tile_row_to_screen`: Reads two global indices, shifts one right by 3 and scales the other left by 2, then adds both results as offsets into lookup tables to compute source and destination addresses.
- `blit_sprite_grid_large_layout`: Runs a nested loop of 24 outer iterations and 20 inner iterations to blit sprites across a large area.
- `blit_sprite_grid_small_layout`: Runs a nested loop of 12 outer iterations and 20 inner iterations to blit sprites across a smaller area.
- `process_memory_match_state`: Checks a global state variable for value 2, then iterates through an array of 33 entries to find two active items.
- `display_two_digit_number_text`: Reads a 16-bit value from the address in a0, divides it by 10 to get a tens digit and uses the remainder for a units digit, converts both to ASCII by adding 48, stores them as two characters in a buffer, then calls a display routine twice at position (288, 18) with that buffer as the text source.
- `initialize_sprite_layout`: Initializes sprite data for two sets of grids (3 rows by 7 columns each) into a structure pointed to by a6.
- `initialize_display_subsystems`: Calls eight sub-routines in sequence to configure blitter, sprite grids, bubble entities, display objects, and display list entries.
- `setup_bubble_entity`: Computes an address using lookup tables and populates fields at offsets 64 through 88 of a structure in a6 with pointers and constants, including setting a width to negative 54 and height to 6954.
- `initialize_display_objects_2`: Initializes three groups of display objects by computing chip-memory addresses from lookup tables, then writes each object's color (white or red), dimensions, position offsets, source and destination pointers, and control word into a structure pointed to by a6 at offsets 64 through 88.
- `init_sprite_display_list_entries`: Repeatedly builds sprite display list entries by looking up position data from two indexed tables, writing color values (red at offset 68, pattern values at offsets 96 and 100), width and height at offsets 64 and 66, source and destination pointers at offsets 72 through 84, and a control word at offset 88 into the structure pointed to by a6.
- `initialize_memory_ecs_layout`: Reads a column index and row index from global variables, selects one of two data tables based on a toggle flag, computes a screen address via lookup tables, then writes viewport dimensions (including a scroll offset of minus 54), pointer values, and the word value 6920 into fields at offsets 64 through 88 of the structure in a6.
- `setup_ecs_object_from_globals`: Reads three global variables for an index, a table offset, and a toggle flag.
- `shuffle_table_entries_randomly_2`: Loops 100 times, each iteration calling a pseudo-random routine twice to pick two indices into a table of 8-byte entries.
- `populate_grid_entries_in_loop`: Uses nested dbra loops (7 iterations inner, 3 iterations outer) to iterate over a grid, computing screen addresses from column and row indices via lookup tables.
- `copy_tile_data_on_countdown`: Decrements a global counter word; when it reaches zero, resets it to 55 and copies word-sized entries from a source table into two destination buffers at an offset determined by multiplying a global index by 240.
- `build_coordinate_lookup_tables_2`: First fills a long-word table of 200 entries with values starting at zero and incrementing by 240.
- `display_two_screen_configurations`: Calls a synchronization routine, reads a global word index, shifts it left by two to index into a pointer table, loads the pointed-to address into a0 and a fixed data address into a1, then calls a setup routine.
- `decode_huffman_compressed_block`: Decodes a Huffman-compressed data block by reading a flag bit via the depacker bit reader; if set, it reads a 2-bit code to select either a literal byte (8 bits) or a back-reference copy from previously decoded output, otherwise it reads a 3-bit code and emits that many bytes of 7-bit literals.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `initialize_display_context`: Selects display parameters based on a mode value in d2, writing width and control constants to global variables.
- `read_mouse_port_movement`: Reads two bytes from the JOY0DAT register at custom chip offset 10 and 11 to obtain relative X and Y movement deltas.
- `build_and_render_score_display`: Copies 10 rows of 11 bytes from a source table into a display buffer with stride adjustments.
- `open_dos_library_and_query_2`: Calls OldOpenLibrary with a name string from a global variable to open dos.library, storing the returned base pointer in another global.
- `call_library_vector_48_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `poll_keyboard_for_escape_key`: Checks CIAA interrupt control register bit 3 for a keyboard interrupt and reads the serial data register when bit 0 of CIAA interrupt request is set.
- `update_animation_and_poll_input`: Waits for byte at offset 6 of the structure in a6 to equal 63 then 79, decrementing a global countdown and cycling through a table of 16 word values into offset 2 of a local structure.
- `poll_keyboard_scancode_buffer`: Polls the CIAA interrupt control register for a keyboard interrupt, reads the serial data register for the scancode, toggles bit 6 of the CIAA control register to acknowledge it, then translates the scancode through a long lookup chain into an ASCII character and appends it to a global buffer via a write index stored in a preceding word.
- `initialize_display_element_bands`: Selects a base address from one of three offsets (zero, decimal 64, or decimal 128) based on the value in d0, then loops 16 times accumulating nibble counts above a threshold into word entries and calling another routine with d0 set to 1 each iteration.
- `accumulate_nibble_counts_above_threshold`: Loops d5 times over word entries pointed to by a1, extracting each byte masked by d2 and comparing against threshold d7.
- `reset_display_element_counters`: Loops 16 times subtracting nibble values from counters at successive structures pointed to by a global address, then calls another routine with d0 equal to 1 each iteration; after the loop it stores the constant decimal an address into a global variable at offset decimal 264.
- `subtract_nibble_values_from_counter`: Loops d5 times over structures at a0 advancing by 4 bytes each iteration.
- `frag_cmpi_bne_dbra_rts_4`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `compute_pseudo_random_value_2`: Reads CIAA_TALO as a time-varying seed, multiplies a global accumulator by the word at offset 6 of the structure in a6, then adds 39 and stores the result back.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `compute_random_indexed_offset`: Calls another routine to compute a pseudo-random value, shifts the result left by 2 bits, adds it as an index into a table of longword pointers starting at a PC-relative address plus 4, and stores the fetched pointer into a global variable.
- `build_coordinate_table_entries`: Fills a table starting at a PC-relative address with nested loops: an outer loop of 3 iterations and inner loop of 7 writes groups of five words each containing a type flag of 1, two horizontal bounds incremented by 34, and two vertical bounds incremented by 50.
- `find_containing_table_region_index`: Initializes a global result to 255, then loops 33 times over entries of 10 bytes each in a table.
- `fill_sprite_coordinate_table`: Fills a global table with 3 rows of 3 entries, each entry consisting of two groups of four 16-bit words.
- `initialize_display_parameters`: Calls two sub-routines for display subsystem initialization, then fills a table of ten long-word entries starting at zero with a stride of four, followed by ten more entries starting at 8880 also with stride four.
- `check_flags_before_branch`: Tests three global 16-bit word variables for specific conditions: branches away if the first is zero, if the second is nonzero, or if a third is zero; otherwise branches to another routine.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `find_overlapping_sprite_among_four`: Scans a table of 4 rectangular regions (each 10 bytes) against a point formed by adding 4 to a global x-coordinate and reading a global y-coordinate.
- `test_single_rectangle_containment`: Checks one rectangular region stored at a fixed global address (5 words: active flag, left, right, top, bottom) against a point derived from two global coordinates offset by 4.
- `set_display_parameters_and_render`: Writes five word values (1, 136, 174, 173, 190) sequentially into a global data block starting at a PC-relative address using post-increment addressing.
- `setup_hiscore_display_screen`: Calls another routine, fills 12 bytes with space characters (decimal 32) in a global buffer, zeroes a word at an adjacent offset, calls another routine, then draws text strings and display elements at fixed screen positions using coordinates from registers d0, d1, and d2.
- `setup_main_menu_screen`: Calls several initialization routines, then loads four menu item indices into d2 and calls another routine for each to draw them; afterwards it places text labels at fixed screen coordinates by calling a display-element routine four times with positions from d0 and d1, and finally stores a mode value of 3 into a global variable.
- `initialize_collision_box_table`: Fills a global table with 3 entries of 5 words each.
- `set_up_blitter_structure_fields`: Computes a source pointer by indexing into two global tables with fixed indices 100 and 5, then writes to offsets 64 through 88 of the structure in a6: stores red color value at offset 68, green and blue values at offsets 96 and 100, a word coordinate at offset 66, another coordinate (decreased by 54) at offset 64, four pointers at offsets 72 through 84, and a control word of decimal 15368 at offset 88.
- `setup_display_list_entries`: Sets up three groups of display entries (one single entry, a loop of 13 entries, and one final entry) by writing color values, position offsets, and pointer addresses into fields at offsets 64 through 88 of the structure pointed to by a6.
- `setup_memory_display_objects`: Sets up three groups of display objects in a structure pointed to by a6: one object at offset 64, then a loop of 15 objects starting at offset 64 with incrementing indices, then a final object.
- `setup_display_element_entries`: Sets up three groups of display element entries in a structure pointed to by a6, writing color values (red at offset 68, green-blue pairs at offsets 96 and 100), position coordinates derived from lookup tables indexed by d0 and d2, source and destination bitmap pointers, and size words (776, 392, and 1160 decimal) at offset 88.
- `initialize_display_config_first_variant`: Computes a pixel-data pointer by indexing into two lookup tables and adding offsets, then waits until bit 6 of the status byte at offset 2 in the structure pointed to by a6 is clear.
- `initialize_display_config_second_variant`: Computes a pixel-data pointer by indexing into two different lookup tables with different base addresses and table indices than the first variant, then waits until bit 6 of the status byte at offset 2 in the structure pointed to by a6 is clear.
- `setup_display_sprite_entries_3`: Sets up three groups of display entries by writing color values (red, two instances of another color), width/height dimensions, and source/destination pointer addresses into a structure pointed to by a6 at offsets 64 through 88.
- `set_display_parameters`: Sets display parameters in the structure pointed to by a6, including color values, dimensions, and pointer addresses from global tables.
- `insert_character_into_name_buffer`: Reads a character count from a global word, compares it against the last entry in a 10-entry table of 13-byte-spaced slots, and if the new value fits, shifts existing entries upward by copying bytes backward; then copies 12 bytes from a global buffer into the target slot and appends the new character.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 32 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `write_history_file`: Opens the dos.library, opens the file named in a global string with mode 1006 (write), writes 130 bytes from a buffer to that file, then closes the file.
- `read_history_file`: Opens the dos.library, opens the file named in a global string with mode 1005 (read), and if successful reads 130 bytes into a buffer and closes the file; otherwise it returns without reading.
- `initialize_timer_and_wait_2`: Disables DMA, stores its own address into a global pointer at offset 120, enables interrupt requests, configures CIA-A timer registers (TAHI to 52, TALO to 30) and CRA, then polls the interrupt control register until bit 0 is set.
- `update_audio_channels_from_tracker`: Loops over three 32-byte channel records, reading pattern data from a source table indexed by a channel number, copying note and instrument bytes into each record, computing sample lengths scaled by a tempo factor stored in the music structure, and writing results to four consecutive AUD0LCH hardware register sets for DMA-driven audio playback.
- `compute_scaled_offsets_and_update_2`: Loops over entries of 64-byte records pointed to by a2, multiplying each record's word at offset 2 by a scale factor stored at offset 54 of the structure in a0 and writing the shifted result into a destination buffer via a5.
- `frag_move_beq_ext_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d1, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then sign-extends d0, then copies a location in the code to d0, then calls another routine, then jumps to another point in the code.
- `compute_scaled_offsets_and_update`: Loops over entries of 64-byte records pointed to by a2, multiplying each record's word at offset 2 by a scale factor at offset 54 of the structure in a0, shifting right by 6, and storing the result as a word at offset 8 of successive 16-byte output entries in a5; then clamps a summed global value to a maximum of 64 and stores it back at offset 54.
- `clamp_width_and_advance_audio`: Compares d0 against decimal 64; if greater, clamps d0 to 64 and stores it as a word at offset 54 of the structure in a0.
- `advance_dma_audio_playback_state`: Checks a longword at offset 26 of the structure in a0; if zero, advances a pointer at offset 16 by 16 bytes and increments a counter at offset 24, wrapping it at 64 to select the next audio sample index from a global table; otherwise it processes alternate paths using complemented values clamped to 63, then computes a DMA source address and writes to CIA timer registers and an interrupt request register.
- `setup_dma_transfer_2_2`: Selects a source index by reading and complementing a global counter at offset 26 or 28 of the structure in a0, clamping it to 63, then computes a chip-memory address from a lookup table indexed by that value.
- `setup_dma_transfer_2`: Loads a word from a table, clears a word at offset 28 of a structure, performs bitwise operations and shifts to calculate values, writes a longword to offset 50, a word to offset 16, and a word to offset 48 of the structure, then configures hardware registers and an interrupt before returning.
- `enable_dma_via_interrupt`: Adds 48 to a longword at offset 120 of a global structure, writes a word from a global variable into CUSTOM_DMACON, stores value 25 into CIAB_CRA, and sets bit 9 in CUSTOM_INTREQ to trigger an interrupt.
- `program_custom_registers`: Copies a series of audio channel length and control values from a table into the custom audio registers, subtracts 676 from a stored value at offset 120 of a global structure, writes a timer value split into low and high bytes into two consecutive CIA registers, sets the CIA control register to 25, and sets bit 13 in the custom interrupt request register to enable DMA channels.
- `frag_move_andi_lsr_ext_add_jmp_2`: Short code fragment that copies d1 to d0, then masks d1 with 15, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `toggle_bit_and_dispatch_jump_2`: Masks a longword through an unaffiliated pointer with a constant, toggles a specific bit selected by the low three bits of d1 in a byte pointed to by a2, then performs an indirect jump through a table indexed by bits 4 through 7 of d1.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a2, then returns.
- `update_structure_from_table_2`: Calculates two indices using a register value and data from a structure, fetches two 16-bit words from a table, stores them at specific offsets in the structure, and finally stores the initial word of the structure.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a2 to the memory at an offset from a2, then copies d0 to the memory at an offset from a2, then returns.
- `frag_andi_move_sub_cmpi_bgt_clr_rts_2`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then subtracts d1 from d0, then compares d0 with 107, then branches if the comparison was greater, then copies 108 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_andi_move_add_cmpi_blt_clr_rts_2`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then adds d1 to d0, then compares d0 with 908, then branches if the comparison was less, then copies 907 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_tst_beq_move_moveq_rts_2`: Short code fragment that tests d1, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then tests d5, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at a2, then loads 0 into d5, then returns.
- `clamp_value_at_offset_0`: Reads a word at offset 30 of the structure in a2 into d1 and exits if zero, then compares the word at offset 0 against it; if greater or equal, subtracts the word at offset 24 from that value and clamps it to d1 (clearing offset 16 when the result is not positive), otherwise stores d1 at offset 0 and clears offset 16.
- `frag_add_cmp_blt_move_clr_rts_2`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then clears the memory at an offset from a2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_lsr_ext_add_rts_2`: Short code fragment that copies d1 to d0, then masks d1 with 15, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a2, then returns.
- `calculate_scaled_offset_2`: Loads a 16-bit value from offset 42 of a2, multiplies it by a value from offset 40 of a2, shifts the result right by 7, adds the value at a2, and stores the result in offset 6 of a5.
- `frag_clr_bra_2`: Short code fragment that clears d1, then jumps to another point in the code.
- `subtract_nibble_from_counter_word`: Moves d1 into d0 and branches if zero; otherwise masks the low nibble of d0, reads a word at offset 2 of the structure in a2 into d2, shifts d1 right by 4 bits, and subtracts the masked value from d2, clamping the result to zero if it goes negative.
- `frag_add_cmpi_ble_moveq_move_bra_2`: Short code fragment that adds d1 to d2, then compares d2 with 64, then branches if the comparison was less or equal, then loads 64 into d0, then copies d0 to the memory at an offset from a2, then jumps to another point in the code.
- `clamp_value_at_offset_2`: Stores d2 into the word at offset 2 of the structure in a2, reads a word at offset 30 into d1 and exits if zero, then compares the word at offset 0 against it; if greater or equal, subtracts the word at offset 24 from that value and clamps the result to d1 before storing it back at offset 2.
- `frag_add_cmp_blt_move_rts_2`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `adjust_offset_with_clamping_2`: Clears d1 and branches forward, then adjusts the word at offset 2 of the structure in a2 by adding or subtracting a value derived from d1 split into nibbles, clamping the result between 0 and 64 before storing it back.
- `load_character_data_2`: Validates a game data file using a magic number, scans character definitions to calculate volume and pitch values, and structures character position, size, and data offsets into a table.
- `reset_audio_hardware_2`: Clears a global word variable to zero, sets the DMA controller register with a value from memory, writes a longword value to an offset of 120 in a structure pointed to by a0, and sets four audio volume registers to zero before returning.
- `enter_supervisor_mode`: Saves registers d0, a0, a5, and a6 on the stack, tests bit 0 of the hardware software version byte at offset 129 of the Exec kernel base in a6, and if set pushes a return address and jumps into the exec.Supervisor() vector to execute a callback in supervisor mode.
- `tiny_rte_2`: Small routine of 1 instruction that returns from the exception.
- `frag_move_movem_rts_2`: Short code fragment that copies d0 to the memory at a0, then restores saved registers from the stack, then returns.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `clears_hardware_registers_then_jumps`: Calls the operating system library routine at offset -222 from a base address six times, each time with d1 set to a different hardware register address (an address, an address, an address, an address, an address, and an address) while zeroing d2 and d3, then jumps to the absolute vector at address 16368.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:.#unpacked

- `frag_movea_lea_move_jsr_btst_beq`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a5, then copies a7 to the memory at an offset from a5, then calls another routine, then copies the memory at an offset from a6 to d1, then tests bit 0 of d1, then branches if the last result was zero.
- `open_graphics_view_with_copper_list`: Stores dimensions into the control block, opens the graphics library, loads a view of 33 pixels wide, and initializes it.
- `toggles_bits_in_control_register_loop`: Loops from bit index 3 to 6, clearing a specific bit in the byte at offset 256 of the structure pointed to by a4, calling a subroutine, setting bit 7 of that same byte, then setting the original bit back, calling the subroutine again after each pair of operations until the counter reaches 7.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 1 into d1, then copies the memory at an offset from a6 to d2, then compares d2 with the memory at an offset from a6, then branches if the last result was zero, then loops back while counting down d1, then returns.
- `initialize_game_state`: Initializes various game state variables including counters and flags, then performs conditional updates to memory addresses based on bit tests.
- `handle_disk_interrupt_request`: Saves all registers to the stack, sets supervisor state, loads a PC-relative address into a5 and the custom chip base into a6, reads the interrupt request register at offset 30 of the custom chips, tests bit 4, and if set calls another routine then writes decimal 16 to offset 156 of the custom chip base before restoring registers and returning from exception.
