# Game 2988 (bubble pop memory (1997)(software of sweden)(aga)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02988). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (908788 top-level bytes in 18 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 301 of 301 named (0 author symbols), 301 of 301 described (77 by rule, 175 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 298 of 298 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9423 of 9423 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 412901 |
| code | 36376 |
| data | 183944 |
| padding | 4207 |
| unused | 271360 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:SetMap | 13 | 653 | 31 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:256 | 1 | 350 | 11 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MegaEcho | 2 | 192 | 11 |
| QUARTZ | 1 | 3 | 1 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryAGA | 10 | 3865 | 115 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:. | 2 | 233 | 8 |
| Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryECS | 10 | 3857 | 115 |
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

- `parse_cli_and_open_dos`: Allocates 412 bytes of clear memory for a context structure, stores the command-line length and pointer into it, opens dos.library (displaying an alert with code an address if it fails), then parses the command-line string by splitting on spaces and tabs while handling double-quoted segments and escape sequences (*N for newline, *E for ESC).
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
- `format_string_and_checksum_buffer`: Calls RawDoFmt to format a string into a 140-byte stack buffer, then computes a rolling checksum over the buffer bytes until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:256

- `close_libraries_and_restore_stack`: Saves registers d2-d7 and a2-a6 on the stack, stores the stack pointer into a global variable, calls two subroutines for initialization, then conditionally closes two library handles via CloseLibrary if each is non-zero, restores the stack pointer from the global variable, pops the saved registers, and returns.
- `dispatch_window_event_messages`: Reads four bytes from the pointer in d7 into a local buffer, then checks for special markers ('?', 'on', '*off', 'info') by byte-swapping and comparing against ASCII constants.
- `open_dos_and_intuition_libraries`: Calls FindTask to get the current task, checks a field at offset 172 of the task structure, then opens two libraries via OpenLibrary and stores their base pointers into global variables.
- `send_message_and_wait_reply`: Calls a library function with the message port at offset 160 of the structure in a5, then builds a reply node by linking two global structures together and storing a pointer to another global table at offset 4 of that node along with the constant 25 at offset 8.
- `allocate_data_structure_entry`: Walks a linked list at offset 120 of the structure in a2, checking each node for a magic tag and an allocated flag; if no valid node is found, allocates 100 bytes via exec.AllocMem, stores the pointer into the list head, writes the magic tag at offset 4 and sets the allocated flag at offset 96.
- `traverse_linked_list`: Traverses a linked list by following pointers until a specific value is found, then executes a function pointer from a global variable.
- `find_das_tagged_entry`: Walks a linked list starting from the pointer at offset 120 of the structure in a2, checking each node for the four-byte tag 'DAS\0' at offset 4.
- `copy_structured_data`: Copies several fields from a source structure into a destination buffer using multiple function calls.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `filter_and_repack_intuiui_messages`: Calls two setup subroutines, then allocates memory via a library call and copies fields from offsets 32 and 54 of the structure in a2 into a buffer at a4 while zeroing those source fields.
- `close_window_and_release_resources`: Allocates a window via graphics.library, unlinks eight entries from a linked list at offset 96 of the structure in a4, copies position fields into the structure in a2, then calls graphics.library to size and move the window.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MegaEcho

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `parse_command_line_arguments`: Parses a command-line string by matching tokens case-insensitively against patterns in a table, extracting numeric values with a decimal parser.
- `parse_two_digit_decimal_value`: Advances past leading whitespace in a global text pointer until it finds a space or newline character, then scans backward over up to two characters converting valid ASCII digits into a decimal integer using positional weighting by powers of ten.
- `frag_movem_bsr_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `delay_until_byte_matches`: Loads a pointer from register d2 into a0, reads a byte from a global variable at offset 225 into d6, calls another routine via bsr, then enters a loop that delays using the value stored at offset 4 of a global structure and writes one byte to the stream pointed to by a0.
- `frag_movea_tst_bne_move_sub_subq_rts`: Short code fragment that copies d2 to a0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then copies a0 to d3, then subtracts d2 from d3, then subtracts 1 from d3, then returns.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `open_dos_and_get_streams`: Opens the dos.library via exec.OpenLibrary using a name string from a global variable, storing the library base in another global.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `match_case_insensitive_pattern`: Compares characters from a global text pointer against a pattern pointed to by a4, masking each text character with 95 for case-insensitive matching.
- `frag_tst_bne_addq_rts`: Short code fragment that tests the memory at a4 (advancing a4), then branches if the last result was not zero, then adds 1 to a4, then returns.

### QUARTZ

- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (ori.b, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryAGA

- `frag_bsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `wait_for_port_then_reply`: Finds the current task and, when its message-port field is empty, waits on the port and fetches a message.
- `initialize_and_run_main_loop`: Opens graphics.library and intuition.library, sets task priority to 127, loads a view, waits for two vertical blank transitions, then disables all custom chip interrupts and DMA by writing 32767 to INTENA, DMACON, and INTREQ, clears CIAA interrupt requests, saves the old interrupt vector and installs a new handler, re-enables selected interrupts (49184) and DMA (33775), and initializes display subsystems.
- `run_main_game_loop_dispatch`: Calls several setup subroutines, then enters a main loop that dispatches based on a byte value at offset 6 of the structure in a6 (comparing against 240 and 241).
- `lock_screen_and_set_display_tags`: Locks a public screen via intuition.LockPubScreen using a global name string.
- `restore_screen_and_unlock_public`: Checks that a global screen pointer is non-null; if so, it restores saved tag values into the tag structure, calls VideoControl on the screen's ViewPort ColorMap, then MakeScreen and intuition.UnlockPubScreen to release the locked public screen.
- `frag_move_bsr_rts`: Short code fragment that copies 800 to a fixed memory address, then copies 8582 to a fixed memory address, then calls another routine, then returns.
- `store_byte_to_offset`: Stores the value 32 into a word at offset 92 of a structure, then restores the saved registers and returns.
- `initialize_sprite_data_tables`: Writes zero or small constant 16-bit words at fixed offsets across several data tables in chip memory.
- `frag_cmpi_bne_dbra_rts`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `set_blitter_and_wait_done`: Configures the blitter through a hardware register base in a6 by writing source and destination addresses, control word 51220, and mask values.
- `configure_blitter_for_sprite_copy`: Reads two global indices to select source and destination blitter pointers from tables in chip memory, choosing between two sets based on a flag.
- `configure_single_display_object`: Computes two screen addresses by reading a global value divided by 8 and another global shifted left by 2, then indexing into a lookup table to add offsets to base pointers.
- `configure_24x19_display_grid`: Sets up a grid of display objects by iterating 24 rows (outer loop via d6) and 19 columns (inner loop via d7), computing screen addresses from a row offset table and a column lookup table.
- `configure_12x19_display_grid`: Sets up a grid of display objects by iterating 12 rows (outer loop via d6) and 19 columns (inner loop via d7), computing screen addresses from a row offset table and a column lookup table.
- `process_memory_pair_match`: Checks whether two selected memory-card entries have matching values; if they match, it clears both entries in a global array by multiplying their indices by 10, zeroes the corresponding slots, and decrements a remaining-pairs counter.
- `render_two_digit_number_display`: Reads a 16-bit value from the address in a0, divides it by 10 to get the tens digit and takes the remainder for the units digit, converting both to ASCII by adding 48.
- `init_sprite_display_list`: Initializes two sets of display lists (3 rows by 7 columns each) for sprite-based graphics.
- `initialize_display_and_register_objects`: Calls several setup routines to configure the blitter, build a 24-by-19 display grid, initialize sprite display lists, set up display object fields, configure sprite entries, set up display list entries, shuffle table entries randomly, and initialize a display object from a table.
- `setup_display_object_fields`: Computes an offset into lookup tables using d0 and d2, then writes display parameters into the structure at a6: sets offsets 68, 96, and 100 to -1 or a constant, stores computed values at offsets 64 and 66, saves pointers at offsets 72 through 84, and sets offset 88 to a mode word.
- `configure_sprite_display_entries`: Configures three groups of sprite display entries by writing color, position, dimensions, and bitmap pointer fields into a structure pointed to by a6 at offsets 64 through 88.
- `setup_display_list_entries`: Sets up three display list segments by writing color values (red background, white foreground), position offsets, sprite pointer addresses from lookup tables, and control words into a structure pointed to by a6 at offsets 64 through 88.
- `initialize_memory_pair_layout`: Reads two global index values and a toggle flag, selects between two data addresses based on the flag, computes a source pointer by indexing into lookup tables, then writes dimension constants (a fixed address), a width value, a derived height offset, four pointer fields at offsets 72-84, and a word constant 9224 into the structure pointed to by a6.
- `configure_display_layer_pair`: Reads two global indices to look up word values and pointer-table entries, then writes into the structure at offset 68 of a6: sets it to all-ones, stores two copies of the constant an address at offsets 96 and 100, stores a dimension word at offset 66 and that value minus 54 at offset 64.
- `shuffle_table_entries_randomly`: Loops 99 times, each iteration calling a pseudorandom-number routine twice to obtain two indices in the range 0 to 31.
- `populate_grid_memory_entries`: Uses nested loops (7 iterations inner, 4 outer) to walk through a grid of entries.
- `periodically_copy_tile_pattern_rows`: Decrements a global countdown word at offset 1A3E and returns unless it reaches zero, in which case it reloads the counter with 55.
- `build_coordinate_lookup_tables`: First loop writes 200 longword entries into a table starting at one global address, each entry being the previous value plus 320 (320), forming an arithmetic sequence.
- `advance_index_and_render_two_blocks`: Calls another routine, then reads a word index from a global variable at offset 6902, shifts it left by 2 to compute an offset into a pointer table, loads the pointer from that table into a0, sets a1 to a fixed data address, and calls three subroutines in sequence.
- `decode_bitstream_block`: Decodes a block of packed data by reading control bits from the bit reader: a zero control bit means read a length via a variable-width code, then copy that many literal bytes into the output buffer at a2; a one control bit means read an offset and length, then copy bytes from a back-reference within the already-decoded output.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `initialize_display_object_from_table`: Selects display parameters based on a mode value in d2, then iterates through a null-terminated character string at a global pointer offset by d3, looking up each character in a font table to compute source and destination addresses.
- `read_mouse_axes_with_clamping`: Reads two bytes from JOY0DAT (custom chip offset 11) to get relative X and Y mouse movement, computes deltas against previous values stored in global variables, clamps accumulated positions to ranges 0–192 for the first axis and 0–288 for the second, then stores the inverted position as a derived value into globals and two long-word fields at offsets 20 and 24 of a data area.
- `build_moves_display_grid`: Copies bytes from a source table into a destination buffer in a nested loop (9 rows by 11 columns), advancing the source by 2 bytes per row and the destination by 14 bytes.
- `open_dos_library_and_query`: Calls exec.OldOpenLibrary with a library name string to open dos.library, stores the returned base pointer in a global variable, then calls two functions through offsets -54 and -60 of the library base (likely function lookups), storing both results in separate globals before calling another routine via bsr.
- `call_library_vector_48_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `poll_keyboard_for_specific_key`: Checks CIAA_ICR bit 3 for a keyboard interrupt, then reads CIAA_SDR; if the data register has bit 0 set it reads the scan code, pulses CIAA_CRA to acknowledge, and compares the scan code against decimal 117 (W) and 115 (U), setting a global word variable to 1 only when the key is U.
- `handle_timer_and_keyboard_input`: Checks two bytes at offset 6 of the structure in a6 for values decimal 63 and 79, decrements a countdown counter and when it reaches zero copies a word from a table into a global using an index that wraps at 32.
- `poll_keyboard_sci_to_buffer`: Reads the CIAA serial data register via the CIAA ICR and SDR, toggles bit 6 of the CIAA control register to acknowledge the transfer, then maps each received scan code (such as 253 through 127) to an ASCII character and appends it to a global string buffer tracked by a length counter.
- `initialize_display_entry_blocks`: Stores a long constant into a global variable, then loops 16 times calling a subroutine for each of eight destination buffers spaced at increasing offsets from a source table in absolute memory, followed by another call with d0 set to 1.
- `accumulate_nibbles_above_threshold`: Loops over a count in d5, reading 16-bit words from a table pointed to by a1.
- `reset_display_entry_blocks`: Loops 16 times calling a subroutine for each of eight destination buffers spaced at increasing offsets from a source table, with another call using d0 set to 1 after each pass.
- `decrement_nonzero_nibble_counters`: Loops over a count in d5, reading the 16-bit value at offset 2 of each 4-byte entry in the buffer pointed to by a0.
- `frag_cmpi_bne_dbra_rts_2`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `compute_pseudorandom_value_with_timer`: Reads CIAA_TALO into d2, multiplies a global accumulator by a word at offset 6 of the structure in a6, adds decimal 39 to that product and stores it back in the global.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori_move_bsr_lea_addq_lsl_adda_rts`: Short code fragment that merges 0 into d0, then copies 17 to d1, then calls another routine, then loads the address of a location in the code into a0, then adds 4 to a0, then shifts d0 left by 2, then adds an indexed entry from a0 to a2, then loads the address of a location in the code into a4, then copies an indexed entry from a0 to the memory at a4, then returns.
- `build_rectangular_region_table`: Fills a global buffer with entries of five words each using nested loops: an outer loop of 3 iterations and an inner loop of 7.
- `find_overlapping_table_region`: Iterates through 33 entries of a global table (each 10 bytes), testing whether a point derived from two globals at offsets 20 and 24 (plus 4) falls within the rectangular bounds defined by words at offsets 1, 2, 3, and 4 of each entry.
- `fill_sprite_coordinate_table`: Fills a global table with 3 rows of 3 entries, each entry being eight 16-bit words forming two four-word groups.
- `initialize_display_state_variables`: Calls two setup subroutines, then fills a global table with ten longword entries in two loops: the first writes values 0, 4, 8 through 36 and the second writes values 11840, 11844 through 11876.
- `check_flags_then_branch_out`: Tests two consecutive 16-bit words at PC-relative addresses offset b0c and b0e for zero and non-zero respectively, then checks a third word at offset 2b6c for zero.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `find_matching_table_entry`: Scans up to 4 entries in a global table, each 10 bytes wide, testing whether a value read from one global plus 4 falls within the x-range at offsets 2 and 4 and a second global value falls within the y-range at offsets 6 and 8.
- `test_single_table_bounds`: Checks one 10-byte entry in a global table by testing whether a value from one global plus 4 lies within the x-range at offsets 2 and 4 and a second global value lies within the y-range at offsets 6 and 8.
- `store_constants_and_configure_display`: Stores five 16-bit constant values (1, 136, 174, 173, and 190) sequentially into a global data area using post-increment addressing.
- `setup_name_entry_screen`: Calls a setup routine, then fills 12 bytes of a buffer with space characters (ASCII 32) and zeroes a word at an adjacent offset.
- `setup_main_menu_screen`: Calls several setup subroutines in sequence, then initializes four display entries by passing mode values 62, 82, 102 and 122 to a configuration routine.
- `initialize_object_data_table`: Writes 3 entries of five 16-bit words each into a global table starting at offset 100.
- `set_display_mode_fields`: Computes a pointer by adding offsets derived from indexed table lookups, then checks bit 6 of a status byte at offset 2 in the structure pointed to by a6 and branches if set.
- `setup_display_sprite_blocks`: Sets up three groups of display sprite entries by writing color values, position coordinates, and bitmap pointers into fields at offsets 64 through 88 of the structure pointed to by a6.
- `configure_display_object_slots`: Configures three display object slots in the structure pointed to by a6, each time computing a source bitmap address from lookup tables indexed by d0 and d2, writing red color at offset 68, two green values at offsets 96 and 100, width at offset 66, height at offset 64, source and destination pointers at offsets 72 through 84, and a control word at offset 88.
- `configure_display_object_slots_2`: Reads width and height values from two lookup tables indexed by d0 and d2, then writes display object properties into the structure at a6: a red color value at offset 68, dark green color values at offsets 96 and 100, width at offset 66, height (width minus 54) at offset 64, source and destination bitmap pointers at offsets 72 through 84, and a size word at offset 88.
- `initialize_display_with_palette_zero`: Computes a pixel data pointer from two lookup tables indexed by constants 50 and 178, then stores it along with two fixed memory pointers into the structure at a6.
- `initialize_display_with_palette_one`: Computes a pixel data pointer from two lookup tables indexed by constants 102 and 15, then stores it along with two fixed memory pointers into the structure at a6.
- `setup_sprite_display_list_entries`: Builds three groups of display-list sprite entries by writing color, position, dimensions, and pointer fields into a structure pointed to by a6 at offsets 64 through 88, using bitmaps from chip and chipset memory resolved via lookup tables.
- `setup_display_sprite_entries`: Sets up three groups of display entries through the structure pointed to by a6: one single entry, then a loop of 32 entries indexed from a table, then one more entry.
- `insert_character_into_list`: Reads a word from a global variable and compares it against a byte at the end of a 13-byte-stride table.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 32 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `write_history_file`: Opens the dos.library, opens a file named by a global string with mode flags in d2 set to 1006 (read/write and create), writes 130 bytes from a global buffer into it, then closes the file.
- `read_history_file`: Opens the dos.library, opens a file named by a global string in read-only mode (flags 1005); if the open succeeds it reads 130 bytes from the file into a global buffer and then closes the file.
- `initialize_timer_and_wait`: Disables DMA, stores a routine pointer into a global variable at offset 120, enables interrupts, configures CIA timer registers (TAHI=52, TALO=30, CRA=8), waits for the timer interrupt flag in CIAB_ICR, clears it by writing 129, requests an interrupt, then polls VHPOSR through four sequential wait loops until the vertical blank transition completes.
- `update_audio_channels_and_dma`: Loops over 4 channels, copying 13 bytes of channel data from a source table into a 32-byte working structure, then computes an audio period value by multiplying a word at offset 2 of the structure by a scroll factor at offset 54 and shifting right by 6 bits.
- `compute_scroll_offset_and_set_timer_2`: Loops over an array of 64-byte entries, multiplying each entry's word at offset 2 by a scroll value from the structure in a0 (at offset 54), shifting the product right by 6 bits, and storing it as a computed offset into a destination buffer via a pointer.
- `frag_move_beq_ext_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then sign-extends d0, then copies a location in the code to d0, then calls another routine, then jumps to another point in the code.
- `compute_scroll_offset_and_set_timer`: Loops over an array of 64-byte entries, multiplying each entry's word at offset 2 by a scroll value from the structure in a0 (at offset 54), shifting right by 6, and storing the result as a word at offset 8 of successive 16-byte records pointed to by a5; optionally calls a function pointer derived from each entry's offset 54 field.
- `clamp_scroll_value_and_decrement_counters`: Compares a register against 64 and clamps it down if greater, storing the result at offset 54 of a structure.
- `advance_scroll_timer_frame`: Checks a long at offset 26 of the structure in a0; if zero it increments a long at offset 16 by 16 and a word at offset 24 by 1, resetting that word to zero when it reaches 64.
- `setup_dma_and_timer_interrupt`: Clears a word at offset 24 of the structure in a0, conditionally computes a clamped value (capped at 63) from a negated global and stores it at offset 24, selects an index by comparing a global counter against a byte limit, then computes a base address from a table indexed by that value and writes it to offsets 50 and 16 of the structure.
- `setup_dma_transfer`: Loads a word from a table, clears a word at offset 28 of a structure, performs bitwise operations and shifts to calculate values, writes a longword to offset 50, a word to offset 16, and a word to offset 48 of the structure, then configures hardware registers and an interrupt before returning.
- `increment_dma_handler_and_enable`: Adds 48 to a longword at offset 120 of a global structure (advancing a handler pointer), writes a word from a global variable into the CUSTOM_DMACON register, sets CIAB_CRA to 25, and writes 8192 to CUSTOM_INTREQ to enable DMA channels.
- `program_custom_registers`: Copies audio channel length and location values into custom chip registers, subtracts a constant from a stored value, writes timer lo/hi bytes to CIA registers, sets the CIA control register, and triggers an interrupt request.
- `frag_move_andi_lsr_ext_add_jmp`: Short code fragment that copies d1 to d0, then masks d1 with 15, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `modify_bits_and_dispatch_jump`: Clears specific bits in a longword pointed to by an unaffiliated register using mask an address, toggles then clears bit (d1 mod 8) at a byte offset from another pointer, sets that same bit in a nearby byte at offset plus 3, and performs an indirect jump through a table indexed by the upper nibble of d1.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a2, then returns.
- `update_structure_from_table`: Calculates two indices using a register value and data from a structure, fetches two 16-bit words from a table, stores them at specific offsets in the structure, and finally stores the initial word of the structure.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a2 to the memory at an offset from a2, then copies d0 to the memory at an offset from a2, then returns.
- `frag_andi_move_sub_cmpi_bgt_clr_rts`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then subtracts d1 from d0, then compares d0 with 107, then branches if the comparison was greater, then copies 108 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_andi_move_add_cmpi_blt_clr_rts`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then adds d1 to d0, then compares d0 with 908, then branches if the comparison was less, then copies 907 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_tst_beq_move_moveq_rts`: Short code fragment that tests d1, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then tests d5, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at a2, then loads 0 into d5, then returns.
- `clamp_value_to_upper_bound`: Loads a word from offset 30 of the structure in a2 into d1 as an upper bound; if it is zero or if the value at offset 0 already equals it, branches away.
- `frag_add_cmp_blt_move_clr_rts`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then clears the memory at an offset from a2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_lsr_ext_add_rts`: Short code fragment that copies d1 to d0, then masks d1 with 15, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a2, then returns.
- `calculate_scaled_offset`: Loads a 16-bit value from offset 42 of a2, multiplies it by a value from offset 40 of a2, shifts the result right by 7, adds the value at a2, and stores the result in offset 6 of a5.
- `frag_clr_bra`: Short code fragment that clears d1, then jumps to another point in the code.
- `subtract_nibble_from_word_counter`: If d1 is zero, branches ahead; otherwise masks d0 to its low 4 bits, loads a word from offset 2 of the structure in a2 into d2, shifts d1 right by 4 with sign extension, and if that result is nonzero subtracts d0 from d2.
- `frag_add_cmpi_ble_moveq_move_bra`: Short code fragment that adds d1 to d2, then compares d2 with 64, then branches if the comparison was less or equal, then loads 64 into d0, then copies d0 to the memory at an offset from a2, then jumps to another point in the code.
- `store_and_clamp_against_bound`: Stores d2 into the word at offset 2 of the structure in a2, then loads an upper bound from offset 30; if the bound is zero or the value at offset 0 equals it, branches away.
- `frag_add_cmp_blt_move_rts`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_clr_bra_2`: Short code fragment that clears d1, then jumps to another point in the code.
- `frag_cmpi_bhi_move_clr_rts`: Short code fragment that compares d1 with 31, then branches if the comparison was higher (unsigned), then copies d1 to the memory at an offset from a0, then clears the memory at an offset from a2, then returns.
- `frag_move_andi_divu_subi_clr_rts`: Short code fragment that copies an address to d0, then masks d1 with 255, then divides d0 by d1 (unsigned), then subtracts 948 from d0, then copies d1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then clears the memory at an offset from a2, then returns.
- `frag_ori_asr_clr_rts`: Short code fragment that merges 191 into d1, then shifts d1 right by 8, then clears the memory at an offset from a2, then returns.
- `frag_move_sub_cmpi_bgt_clr_rts`: Short code fragment that copies the memory at a2 to d0, then subtracts d1 from d0, then compares d0 with 107, then branches if the comparison was greater, then copies 108 to d0, then copies d0 to the memory at a2, then clears the memory at an offset from a2, then returns.
- `frag_move_add_cmpi_blt_clr_rts`: Short code fragment that copies the memory at a2 to d0, then adds d1 to d0, then compares d0 with 908, then branches if the comparison was less, then copies 907 to d0, then copies d0 to the memory at a2, then clears the memory at an offset from a2, then returns.
- `frag_lea_add_move_clr_rts`: Short code fragment that loads the address of a location in the code into a4, then adds d1 to d1, then copies 65535 to an indexed entry from a4, then clears the memory at an offset from a2, then returns.
- `frag_ori_move_add_cmpi_ble_moveq_clr_rt`: Short code fragment that merges 117 into the memory at a1, then copies the memory at an offset from a2 to d2, then adds d1 to d2, then compares d2 with 64, then branches if the comparison was less or equal, then loads 64 into d2, then copies d2 to the memory at an offset from a2, then clears the memory at an offset from a2, then returns.
- `frag_move_sub_bge_moveq_clr_rts`: Short code fragment that copies the memory at an offset from a2 to d2, then subtracts d1 from d2, then branches if the comparison was greater or equal, then loads 0 into d2, then copies d2 to the memory at an offset from a2, then clears the memory at an offset from a2, then returns.
- `load_character_data`: Validates a game data file using a magic number, scans character definitions to calculate volume and pitch values, and structures character position, size, and data offsets into a table.
- `reset_audio_hardware`: Clears a global word variable to zero, sets the DMA controller register with a value from memory, writes a longword value to an offset of 120 in a structure pointed to by a0, and sets four audio volume registers to zero before returning.
- `frag_movem_lea_movea_btst_beq_pea_jmp`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies a fixed memory address to a6, then tests bit 0 of the memory at an offset from a6, then branches if the last result was zero, then loads the address of a location in the code into a5, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_move_movem_rts`: Short code fragment that copies d0 to the memory at a0, then restores saved registers from the stack, then returns.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:.

- `process_hunk_relocation_table`: Parses an Amiga executable hunk relocation table by scanning for type 1036 entries that record segment indices, allocating memory via AllocMem for each data segment and copying longword data from the loaded hunk into it, while handling type 1035 end-of-code markers and freeing excess memory with FreeMem.
- `decrement_word_until_zero`: Decrements a 16-bit value in d1 by one each iteration and repeats until it reaches zero, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `decompress_bitstream_to_buffer`: Reads a length byte from the stack via a0, then uses bit-level arithmetic (shifting d5 by the length) to compute an output size and advance a write pointer in a3.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by d4, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by d4, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (sub.w) and then falls through into the code that follows, with no return of its own.
- `shift_bitstream_and_write_register`: Performs a multi-word variable-bit shift using lsr and roxl in a loop controlled by d0, pulling additional words from a stack buffer when d5 becomes zero.
- `read_register_and_trap`: Reads a word from hardware register address C0D into d4 using movep, executes a supervisor trap number 6, then ORs d2 into d0 before falling through to subsequent code.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:MemoryECS

- `frag_bsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `wait_for_port_then_reply_ecs`: Finds the current task and, when its message-port field is empty, waits on the port and fetches a message.
- `initialize_game_system_and_main_loop`: Opens libraries, sets task priority, loads view, waits for beam position, configures custom chip interrupts and DMA, installs a custom interrupt handler, then enters the main game loop which polls CIAA_PRA for input and dispatches based on global state flags.
- `run_memory_game_round`: Main game loop that initializes display parameters, processes memory card pair matching by scanning a table of 33 entries for matching pairs, decrements a timer counter, and displays animation frames.
- `reconfigure_display_video_control`: Locks the Workbench public screen via intuition; if successful, calls graphics VideoControl with a tag list on the screen's ColorMap, saves and resets a global value, sets a new tag item to an address, calls VideoControl again, then calls MakeScreen and RethinkDisplay on the locked screen.
- `open_screen_and_unlock`: Checks whether a global screen pointer is non-null, and if so stores a global value into another global field, then calls graphics VideoControl with the screen's ViewPort color map and a tag list.
- `frag_move_bsr_rts_2`: Short code fragment that copies 800 to a fixed memory address, then copies 8716 to a fixed memory address, then calls another routine, then returns.
- `store_byte_to_offset_2`: Stores the value 32 into a word at offset 92 of a structure, then restores the saved registers and returns.
- `initialize_sprite_data_tables_2`: Writes zero words at eight-byte intervals across eight entries of a table starting at one global address, storing alternating low and high halves of two different constants.
- `frag_cmpi_bne_dbra_rts_3`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `write_display_params_wait_dma`: Writes values to offsets 64 through 100 of the structure in a6 (a long constant, all-ones, zero, two pointer values loaded from chip memory addresses, and a word value), then polls bit 6 of the byte at offset 2 of that structure in a loop until it clears.
- `configure_single_copper_sprite`: Reads two global indices, tests bit 14 of the structure in a6, and if clear writes color registers at offsets 68, 96, and 100.
- `configure_copper_with_shifted_index`: Reads two global indices, shifts the first right by three bits and the second left by two, then adds each shifted value to a base address through a lookup table.
- `fill_copper_sprite_grid_24x20`: Sets color registers at offsets 68, 96, and 100 via the structure in a6, then runs a nested loop of 24 outer iterations by 20 inner iterations.
- `fill_copper_sprite_grid_12x20`: Sets color registers at offsets 68, 96, and 100 via the structure in a6, then runs a nested loop of 12 outer iterations by 20 inner iterations.
- `process_memory_pair_matching`: Checks whether two memory cards are active, scans a table of 33 eight-byte entries for pairs whose first word matches while their second word is zero, clears both matched entries and decrements a remaining-pairs counter when the pair values agree.
- `format_and_display_counter_value`: Reads a word from the address in a0, divides it by 10 to get a tens digit and uses the remainder for a ones digit, converting both to ASCII by adding 48.
- `init_sprite_display_objects`: Initializes display objects by iterating over two nested loops (3 rows of 7 columns each) for two different sprite sets.
- `initialize_memory_display_scene`: Calls several initialization sub-routines in sequence, stores the value 28000 into a global pointer variable, then makes three calls to another routine passing different combinations of constants (280, 180, 6, 18) and string pointers as arguments.
- `initialize_object_from_tables`: Computes an address by indexing into two lookup tables using values derived from d0 and d2, then writes that address along with related pointers and constants (including -1 at offset 68, a fixed address at offsets 96 and 100, a word value at offset 66, that same value minus 54 at offset 64, and 6915 at offset 88) into fields of the structure pointed to by a6.
- `init_display_objects`: Initializes three groups of display objects by computing sprite positions from lookup tables indexed by constants, then writes each object's color, dimensions, position, and pointer fields into a structure at offsets 64 through 88 relative to a6.
- `initialize_memory_display_objects`: Initializes three groups of display object structures pointed to by a6, setting color values (red background via a fixed address, foreground via a fixed address), dimensions from lookup tables indexed by constants 37, 41 through 168 in steps of one, and source/destination bitmap pointers.
- `initialize_entity_with_palette`: Reads a global index and a toggle flag, selects one of two sprite data addresses based on the flag, computes a screen position from lookup tables, then writes entity fields into the structure at a6 including dimensions, coordinates, pointers, and color constant 6920.
- `initialize_entity_with_alternate_palette`: Identical structure to R1 but uses different sprite data addresses and writes color constant 6915 instead of 6920, initializing an entity with a second visual variant using the same index-based lookup and toggle-flag mechanism.
- `shuffle_table_word_entries`: Loads a base address from a table, then loops 99 times, each iteration calling another routine twice to obtain two random indices.
- `initialize_grid_of_entities`: Uses nested dbra loops (7 iterations inner, 3 outer) to initialize a grid of entities by computing positions from two lookup tables indexed by loop counters, writing each entity into the structure at a6 with color constant 14211 and mask value a fixed address, advancing column offset by 8 and row offset by 34 per iteration.
- `decrement_timer_and_copy_sprite_data`: Decrements a global word counter and returns if nonzero; when it reaches zero the counter is reset to 55, then copies 16 words (or 6 if the index exceeds 167) from a source table into two destination buffers at stride 40 bytes each, advancing a separate global index by one.
- `populate_coordinate_lookup_tables`: First loop fills a long-word table with 200 entries spaced 240 apart starting from zero; second loop fills two word-pair tables for 320 entries computing row and column coordinates via division by 16, storing one table in forward order and the other with an inverted vertical component derived from 61440.
- `display_two_animation_frames`: Reads a global word index, shifts it left by 2 to form a byte offset into a pointer table, loads the resulting address, and calls another routine with that address and a null pointer.
- `decode_huffman_bitstream`: Reads a packed bitstream via the depacker bit-reader helpers, decoding Huffman-coded tokens in a loop: each token selects either a literal byte copied to the output buffer or a back-reference whose offset and length are decoded from subsequent bits.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `initialize_display_window_layout`: Selects display dimensions and color values based on a mode parameter in d2, then iterates over a string at the address in d3 pointed to by a global offset, looking up each character in a font table to compute glyph widths.
- `read_mouse_movement_deltas`: Reads byte values from JOY0DAT at custom offsets 10 and 11 to obtain raw mouse X and Y movement, sign-extends each delta by subtracting 256 when above 127, accumulates them into separate global position variables clamped to ranges of 0–192 for X and 0–288 for Y, then stores the inverted positions as screen coordinates in two global word variables.
- `build_moves_display_grid_2`: Copies a 9-by-11 block of bytes from a source table into a destination buffer with a row stride of 14 bytes, then converts single-byte values from the source (at stride 13) into two-digit ASCII decimal representations at stride 26 in the same buffer.
- `open_dos_library_and_query_2`: Calls exec.OldOpenLibrary with a name string to open dos.library, stores the returned base pointer in a global variable, then calls two function vectors at offsets -54 and -60 from that base (Expunge-related and another query), storing both results in separate globals before branching to another routine.
- `call_library_vector_48_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `poll_keyboard_for_escape_key`: Checks CIAA_ICR bit 3 for a keyboard interrupt, reads the scancode from CIAA_SDR if data is available, pulses CIAA_CRA bit 6 to acknowledge, and sets a global word variable to 1 if the scancode equals 117 (the Escape key); otherwise it returns without setting the flag.
- `cycle_animation_frames_on_timer`: Waits for a byte at offset 6 of the structure in a6 to equal 63 then 79, decrements a global countdown word each iteration; when it reaches zero it reloads from a table indexed by a cycling global offset (wrapping at 32) into a field at offset 2 of a target address.
- `read_keyboard_scancode_buffer`: Reads the CIAA keyboard serial data register after checking the interrupt flag, toggles bit 6 then clears bit 2 of the CIAA control register A to acknowledge the interrupt, and maps each scancode byte through a long comparison chain into an ASCII character appended to a global buffer whose write index is tracked in a companion word.
- `initialize_display_grid_rows`: Selects a base address from a table based on the value in d0 (offsets 0, 64, or 128), then loops 16 times calling two sub-routines with d2 set to 15 and d5 set to 31, passing a pointer to a global buffer at offset 376 as a0 and the selected base in a1.
- `accumulate_nibble_comparisons_into`: Loops a number of times given by d5, reading a 16-bit value from a table pointed to by a1 each iteration.
- `reset_display_grid_and_flag`: Loops 16 times calling two sub-routines with d5 set to 31, passing a pointer to a global buffer at offset 344 as a0 and zero in a1, then stores the value a fixed address into a global variable at offset 264.
- `decrement_nonzero_nibbles_in_counter`: Loops d5 times over entries pointed to by a0, reading the 16-bit value at offset 2 of each entry.
- `frag_cmpi_bne_dbra_rts_4`: Short code fragment that compares the memory at an offset from a6 with 63, then branches if the last result was not zero, then compares the memory at an offset from a6 with 240, then branches if the last result was not zero, then loops back while counting down d0, then returns.
- `compute_pseudorandom_value_from_timer`: Reads CIAA_TALO as a seed component, multiplies a global word by the value at offset 6 of the structure in a6, adds 39 to that product and stores it back into the global, then divides the masked result (bits 0–14) by d1 and returns the remainder plus 1.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `compute_random_index_pointer`: Calls a sub-routine with d1 set to 17 to obtain a random index, shifts it left by 2, adds the result as an offset into a lookup table at PC-relative address plus 4, and stores the fetched longword into a global variable.
- `build_rectangular_region_table_2`: Fills a table starting at a global address with entries of five words each: a type flag of 1, two X coordinates (starting at 2, incrementing by 34 per column), and two Y coordinates (starting at 6, incrementing by 50 per row).
- `find_matching_table_entry_2`: Initializes a global index to 255, then reads two coordinate values from global variables (one incremented by four) and iterates over up to 33 entries of a table where each entry is ten words long.
- `fill_sprite_coordinate_table_2`: Fills a table starting at a global variable with entries of eight words each, using a nested loop of three outer by three inner iterations.
- `initialize_memory_game_state`: Calls two sub-routines, fills a 10-entry longword table with sequential values starting at zero (incrementing by four) followed by a second 10-entry longword table starting at 8864 (also incrementing by four), then sets multiple global word variables to initial values including one set to 1, another to 16, and two adjacent bytes set to 48 each, before calling a final sub-routine.
- `check_game_start_conditions`: Checks three global word variables in sequence: branches away if the first is nonzero, or if the second is zero, or if the third (at a different offset) is nonzero.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `find_first_matching_table_entry`: Scans up to four ten-word entries in a global table, testing each for a nonzero flag word and whether a value from one global plus 4 falls within the entry's x-coordinate pair and another global falls within its y-coordinate pair.
- `test_single_table_entry_bounds`: Tests one five-word entry at a fixed global address for a nonzero flag word and whether a value from another global plus 4 falls within its x-coordinate pair and yet another global falls within its y-coordinate pair.
- `initialize_moves_display_screen`: Writes five consecutive words (values 1, 136, 174, 173, and 190) into a global buffer starting at a fixed address using post-increment addressing.
- `setup_name_entry_screen_2`: Calls a sub-routine, fills 12 bytes of a buffer with space characters (32), clears a word at offset 334, calls another sub-routine, then sets up display parameters and draws three text strings from offsets 7963, 8021, and 8045 at specified screen coordinates.
- `setup_main_menu_screen_2`: Calls several initialization sub-routines, then configures four menu items by calling a display routine with text strings from offsets 7920, 7926, 7938, and 7909 at screen positions (136,64), (107,84), (103,104), and (138,124) respectively, finally storing a flag value of 3 into a global variable.
- `initialize_object_coordinate_table`: Loops three times to fill a global table with entries of five words each, writing an active flag of 1, two x-coordinates spaced 110 apart starting from 100, and two y-coordinates spaced 20 apart starting from 62.
- `configure_display_via_structure`: Computes a pointer by indexing into two global tables with constants 100 and 5, then writes to fields of the structure in a6: sets color registers at offsets 68, 96, and 100, stores width and height values derived from a table word at offsets 64 and 66, copies four pointer values to offsets 72 through 84, and writes the constant 15368 to offset 88.
- `setup_memory_display_blocks`: Sets up three display blocks (one single, twelve in a loop, one final) by writing color values, dimensions, and source/destination pointers into a structure at offset 64 through 100 of the base pointed to by a6.
- `setup_memory_display_entries`: Sets up three groups of display entries in a structure pointed to by a6, each group writing a red color value at offset 68, two color values at offsets 96 and 100, a width from a lookup table at offset 66, a height derived as that width minus 54 at offset 64, source and mask bitmap pointers at offsets 72 and 84, two additional pointer values at offsets 76 and 80, and a type-and-size word at offset 88.
- `setup_display_sprite_entries_2`: Reads width and height values from two lookup tables indexed by d0 and d2, then writes three identical sprite descriptor blocks into a structure pointed to by a6 at offsets 64 through 88.
- `initialize_screen_with_sprite_table_fifty`: Reads a word from a lookup table indexed by constant 50 and computes a data pointer using an offset from another table at index 178.
- `initialize_screen_with_sprite_table_one`: Reads a word from a lookup table indexed by constant 102 and computes a data pointer using an offset from another table at index 15.
- `setup_display_sprite_entries_3`: Sets up three display sprite entries in the structure pointed to by a6, each time waiting for bit 6 of the flag byte at offset 2 to clear before writing.
- `setup_display_sprite_entries_4`: Sets up three display sprite entries in the structure pointed to by a6, each time checking bit 6 of the status byte at offset 2 before writing.
- `insert_character_into_list_2`: Reads a byte from a global variable at offset 3800, searches backward through a 13-byte-stride table starting at offset 19479 to find the correct insertion position, shifts existing entries downward by copying bytes, then copies 12 characters from a buffer at offset 10576 into the found slot and stores the byte value.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 32 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `write_history_file_2`: Opens the dos.library, opens a file named by a global string in mode 1006 (write), writes 130 bytes of data from a global buffer into it, then closes the file.
- `read_history_file_2`: Opens the dos.library, opens a file named by a global string in mode 1005 (read), and if successful reads 130 bytes into a global buffer before closing the file.
- `initialize_timer_and_wait_2`: Enables DMA, stores its own address into a global function pointer, sets interrupt enables, configures the CIA timer (TALO to 30, TAHI to 52, CRA to 8), waits for a timer interrupt, acknowledges it, then polls the vertical blank status register through several transitions before setting CRA to 25 and returning.
- `update_audio_channels_and_dma_2`: Loops over three 32-byte channel entries from a global structure, copying sample data into a DMA buffer, computing scaled lengths by multiplying a word field at offset 16 of each entry by a tempo value at offset 54 and shifting right by 6 bits, writing results to AUD0LCH registers for each channel, and dispatching per-channel sub-handlers via a jump table.
- `compute_scroll_and_set_timer_2`: Loops over a source table advancing by 64 bytes per iteration, storing a scaled value (multiplied by a field at offset 54 of the structure in a0) into each entry's output record while copying pointer and word fields from the source entries.
- `frag_move_beq_ext_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d1, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then sign-extends d0, then copies a location in the code to d0, then calls another routine, then jumps to another point in the code.
- `compute_scroll_and_set_timer`: Loops over a source table advancing by 64 bytes per iteration, storing a scaled value (multiplied by a field at offset 54 of the structure in a0, shifted right by 6) into successive 16-byte entries in a5.
- `clamp_scroll_value_and_advance`: Compares a register against 64; if greater, clamps it to 64 and stores the result at offset 54 of the structure in a0.
- `advance_scroll_position`: Checks if a longword at offset 26 of the structure in a0 is zero; if so, increments a pointer at offset 16 by 16 and a counter at offset 24, resetting the counter to zero when it reaches 64 and updating a word at offset 22 from a global variable with wraparound.
- `compute_dma_source_address`: Clears a word at offset 24 of the structure in a0, then conditionally computes a value from a global variable (bitwise NOT, clamped to 63) and stores it there.
- `setup_dma_transfer_2`: Loads a word from a table, clears a word at offset 28 of a structure, performs bitwise operations and shifts to calculate values, writes a longword to offset 50, a word to offset 16, and a word to offset 48 of the structure, then configures hardware registers and an interrupt before returning.
- `enable_dma_interrupt`: Adds 48 to a pointer stored at offset 120 of a global structure, writes a word from a global variable into the DMACON register, sets CIAB_CRA to 25, and writes 8192 into CUSTOM_INTREQ to trigger an interrupt request.
- `program_audio_dma_and_timer`: Copies four pairs of audio channel location and length values from a table into the corresponding custom chip audio DMA registers, subtracts 676 from a stored value at offset 120 of another global structure, writes a timer value's low and high bytes into CIA A timer registers, sets the CIA A control register to 25, and triggers an interrupt request by writing 8192 to the custom chip interrupt request register.
- `frag_move_andi_lsr_ext_add_jmp_2`: Short code fragment that copies d1 to d0, then masks d1 with 15, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then copies a location in the code to d0, then jumps to another point in the code.
- `dispatch_via_jump_table`: Clears specific bits in a word pointed to by an unaffiliated register, toggles and then sets a bit at a position derived from d1 within a byte at an offset from another unaffiliated register, then performs an indirect jump through a table indexed by the upper nibble of d1.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a2, then returns.
- `update_structure_from_table_2`: Calculates two indices using a register value and data from a structure, fetches two 16-bit words from a table, stores them at specific offsets in the structure, and finally stores the initial word of the structure.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a2 to the memory at an offset from a2, then copies d0 to the memory at an offset from a2, then returns.
- `frag_andi_move_sub_cmpi_bgt_clr_rts_2`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then subtracts d1 from d0, then compares d0 with 107, then branches if the comparison was greater, then copies 108 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_andi_move_add_cmpi_blt_clr_rts_2`: Short code fragment that masks d1 with 255, then copies the memory at a2 to d0, then adds d1 to d0, then compares d0 with 908, then branches if the comparison was less, then copies 907 to d0, then clears the memory at an offset from a2, then copies d0 to the memory at a2, then copies d0 to the memory at an offset from a5, then returns.
- `frag_tst_beq_move_moveq_rts_2`: Short code fragment that tests d1, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then tests d5, then branches if the last result was zero, then copies the memory at a2 to the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at a2, then loads 0 into d5, then returns.
- `clamp_value_to_maximum`: Loads a word from offset 30 of the structure in a2 into d1 and exits if zero; otherwise loads the word at offset 0 into d2, compares it with d1, subtracts the word at offset 24 from d2 if greater, and clamps d2 to d1 if the result exceeds d1, also clearing the word at offset 16.
- `frag_add_cmp_blt_move_clr_rts_2`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then clears the memory at an offset from a2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_move_andi_beq_lsr_ext_add_rts_2`: Short code fragment that copies d1 to d0, then masks d1 with 15, then branches if the last result was zero, then copies d1 to the memory at an offset from a2, then shifts d0 right by 4, then sign-extends d0, then adds d0 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a2, then returns.
- `calculate_scaled_offset_2`: Loads a 16-bit value from offset 42 of a2, multiplies it by a value from offset 40 of a2, shifts the result right by 7, adds the value at a2, and stores the result in offset 6 of a5.
- `frag_clr_bra_3`: Short code fragment that clears d1, then jumps to another point in the code.
- `decrement_counter_with_clamp`: Moves d1 into d0, branches if zero; otherwise masks d0 to the low nibble, reads a word from offset 2 of the structure in a2 into d2, shifts d1 right by 4 and sign-extends it, then subtracts d0 from d2 and clears the word at offset 2 if the result is negative.
- `frag_add_cmpi_ble_moveq_move_bra_2`: Short code fragment that adds d1 to d2, then compares d2 with 64, then branches if the comparison was less or equal, then loads 64 into d0, then copies d0 to the memory at an offset from a2, then jumps to another point in the code.
- `store_and_clamp_value`: Stores d2 into a word at offset 2 of the structure in a2, then loads a limit from offset 30 and exits if zero; otherwise loads the word at offset 0 into d2, subtracts the word at offset 24 if greater than the limit, and clamps d2 to the limit if it still exceeds it.
- `frag_add_cmp_blt_move_rts_2`: Short code fragment that adds the memory at an offset from a2 to d2, then compares d2 with d1, then branches if the comparison was less, then copies d1 to d2, then copies d2 to the memory at a2, then copies d2 to the memory at an offset from a5, then returns.
- `frag_clr_bra_4`: Short code fragment that clears d1, then jumps to another point in the code.
- `frag_cmpi_bhi_move_clr_rts_2`: Short code fragment that compares d1 with 31, then branches if the comparison was higher (unsigned), then copies d1 to the memory at an offset from a0, then clears the memory at an offset from a2, then returns.
- `frag_move_andi_divu_subi_clr_rts_2`: Short code fragment that copies an address to d0, then masks d1 with 255, then divides d0 by d1 (unsigned), then subtracts 948 from d0, then copies d1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then clears the memory at an offset from a2, then returns.
- `frag_ori_asr_clr_rts_2`: Short code fragment that merges 191 into d1, then shifts d1 right by 8, then clears the memory at an offset from a2, then returns.
- `frag_move_sub_cmpi_bgt_clr_rts_2`: Short code fragment that copies the memory at a2 to d0, then subtracts d1 from d0, then compares d0 with 107, then branches if the comparison was greater, then copies 108 to d0, then copies d0 to the memory at a2, then clears the memory at an offset from a2, then returns.
- `frag_move_add_cmpi_blt_clr_rts_2`: Short code fragment that copies the memory at a2 to d0, then adds d1 to d0, then compares d0 with 908, then branches if the comparison was less, then copies 907 to d0, then copies d0 to the memory at a2, then clears the memory at an offset from a2, then returns.
- `frag_lea_add_move_clr_rts_2`: Short code fragment that loads the address of a location in the code into a4, then adds d1 to d1, then copies 65535 to an indexed entry from a4, then clears the memory at an offset from a2, then returns.
- `clamp_counter_set_flag`: Sets bit 7 and bits 2 and 0 of the byte pointed to by a1, then adds the value in d1 to a 16-bit counter at offset 2 of the structure in a2.
- `frag_move_sub_bge_moveq_clr_rts_2`: Short code fragment that copies the memory at an offset from a2 to d2, then subtracts d1 from d2, then branches if the comparison was greater or equal, then loads 0 into d2, then copies d2 to the memory at an offset from a2, then clears the memory at an offset from a2, then returns.
- `load_character_data_2`: Validates a game data file using a magic number, scans character definitions to calculate volume and pitch values, and structures character position, size, and data offsets into a table.
- `reset_audio_hardware_2`: Clears a global word variable to zero, sets the DMA controller register with a value from memory, writes a longword value to an offset of 120 in a structure pointed to by a0, and sets four audio volume registers to zero before returning.
- `call_supervisor_dispatch`: Saves registers d0, a0, a5, and a6 on the stack, loads a global pointer into a0 and the system library base into a6, tests bit 0 of an offset in the system structure, and if set pushes two addresses onto the stack and jumps through an offset in the system library base to invoke a supervisor dispatch.
- `tiny_rte_2`: Small routine of 1 instruction that returns from the exception.
- `frag_move_movem_rts_2`: Short code fragment that copies d0 to the memory at a0, then restores saved registers from the stack, then returns.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `free_six_blocks_and_reset`: Calls the library function at offset -222 six times in sequence, passing d1 set to each of six distinct memory addresses while clearing d2 and d3 to zero before each call, then jumps through the reset vector at absolute short address 3FF0.

### Bubble Pop Memory (1997)(Software of Sweden)(AGA).adf:.#unpacked

- `initialize_system_resources`: Saves the stack pointer into a global data structure, enters supervisor state, checks for an FPU via the AttnFlags bit 0, then opens graphics.library and four other libraries.
- `init_graphics_resources`: Closes a library, opens graphics.library by name, loads a view from a resource structure and calls several setup functions on it, saving the view pointer and its dimensions in the resource structure at offsets 12, 16, and 20.
- `toggle_bits_loop`: Loops with a counter from 3 to 7, clearing bit N of the byte at offset 256 of the structure in a4, calling another routine, then setting bit 7 and bit N of that same byte while calling the other routine again after each change.
- `frag_moveq_move_cmp_beq_dbra_rts`: Short code fragment that loads 1 into d1, then copies the memory at an offset from a6 to d2, then compares d2 with the memory at an offset from a6, then branches if the last result was zero, then loops back while counting down d1, then returns.
- `initialize_game_state`: Initializes various game state variables including counters and flags, then performs conditional updates to memory addresses based on bit tests.
- `handle_vblank_interrupt`: Saves all registers to the stack, sets supervisor mode, loads a6 with the custom chip base address, reads the interrupt request register at offset 30, tests bit 4, and if set calls another sub-routine then writes 16 to the interrupt request clear register at offset 156 before restoring registers and returning from exception.
