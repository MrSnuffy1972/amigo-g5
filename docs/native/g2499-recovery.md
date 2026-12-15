# Game 2499 (statix (playable preview) (1995)(black legend)[m interactive]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02499). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (886192 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 167 of 167 named (0 author symbols), 167 of 167 described (50 by rule, 81 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1517 of 1517 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4957 of 4957 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 15318 |
| code | 10504 |
| data | 391793 |
| padding | 5217 |
| unused | 463360 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 1 | 426 | 2 |
| Assign | 2 | 117 | 2 |
| button | 1 | 5 | 1 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 117 | 2 |
| disk-validator | 1 | 386 | 1 |
| Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro | 1 | 242 | 5 |
| Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Main | 1 | 242 | 5 |
| Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1719 | 49 |
| Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro#unpacked | 1 | 1691 | 98 |

## Cases handled

- statix (playable preview) (1995)(black legend)[m interactive]/Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Pics/Pic1: PowerPacker Data (xfd)-packed, unpacked with ancient (28556 -> 32032 bytes)
- statix (playable preview) (1995)(black legend)[m interactive]/Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Mods/Mod1: PowerPacker Data (xfd)-packed, unpacked with ancient (55692 -> 79898 bytes)
- runtime segment an address: 1252 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- statix (playable preview) (1995)(black legend)[m interactive]/Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro: crunched executable decrunched by XFDMaster (Titanics Cruncher 1.2 (xfd), 179748 -> 272600 bytes), 98 of 117 windows confirmed in reference RAM: recovered as a hunk executable
- statix (playable preview) (1995)(black legend)[m interactive]/Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Main: Titanics Cruncher 1.2 (xfd) stream found by ancient scan (85612 -> 384936 bytes) but only 2 of 52 sampled windows are in reference RAM: not used

## Cracktros (kept, not protection)

- Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro
- Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro#unpacked

## Copy protection found

- none found

## Functions


### Type

- `parse_type_command_arguments`: Parses command-line arguments to identify hex or number flags, validates that they are not used simultaneously, and handles error reporting for invalid options or file access failures.
- `format_output_string`: Formats strings and numbers into a character buffer using specific text patterns and hexadecimal characters.

### Assign

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_branch`: Copies the 32-bit value in register d1 into register d0, then branches to a point inside another routine.

### button

- `read_fire_button_status`: Clears register d0, then reads the CIA-A port A register at the fire-button bit and returns 5 in d0 when that bit is low, otherwise it returns 0.

### EndIf

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### If

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_d1_to_d0_branch_alt`: Copies the 32-bit value in register d1 into register d0, then branches to a point inside another routine.

### disk-validator

- `updates_score_display_and_resets_state`: Writes two digit characters derived from a counter at offset 744 of a game structure into a display buffer, sets several state fields in that structure to values derived from other fields, then calls a routine through a function pointer and loops over a table of 32-bit entries, filling each with a fixed address up to an index held in the structure.

### Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro

- `decompress_and_initialize_data`: Opens a library and allocates a memory block, then processes a compressed data stream using bitwise shifts and pattern matching to populate a destination buffer.
- `saves_calls_offset_function`: Saves registers d0-d7 and a1-a6 on the stack, loads two longwords from memory into d1 and d2 and sets d3 to 5120, then calls a function at a negative offset from a5.
- `expand_compressed_bytes`: Decodes a bit-driven stream from d0 and d2 into bytes written through a1, using repeated back-references and inverted literal copies.
- `shift_bits_into_word`: Clears d2 and shifts d0 left one bit per pass, repeating as the count in d1 decrements.
- `fetch_longword_and_rotate`: Loads the longword at the pointer in a0 into d0 and advances a0 by four bytes, then calls another routine when a0 equals a constant address held in memory.

### Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Main

- `decompress_and_initialize_data_2`: Opens a library and allocates a memory block, then processes a compressed data stream using bitwise shifts and pattern matching to populate a destination buffer.
- `saves_calls_offset_function_2`: Saves registers d0-d7 and a1-a6 on the stack, loads two longwords from memory into d1 and d2 and sets d3 to 5120, then calls a function at a negative offset from a5.
- `decode_lz_bitstream_to_buffer`: Decodes a bit-packed compressed stream: reads flag bits from a shared bit-buffer word, copies literal bytes with inverted values into the output at a1 and, for back-references, copies earlier output bytes forward, looping until the output pointer reaches the end address computed from a1 plus d0.
- `shift_bits_into_word_2`: Clears d2 and shifts d0 left one bit per pass, repeating as the count in d1 decrements.
- `fetch_longword_and_shift`: Reads the longword at a0 into d0 and advances a0 by four, calling another routine only when the new a0 matches a stored constant address.

### Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `assign_device_names_via_library`: Calls a library routine at offset -222 from the base address in a6 four times, each time passing a different string pointer loaded into d1 with d2 and d3 cleared to zero.
- `frag_move_addq_movem_rts`: Short code fragment that copies an address to d0, then adds 4 to a7, then copies an address to a fixed memory address, then copies several registers to or from memory, then returns.
- `initialize_display_and_copper_lists`: Disables tasks, installs an interrupt server, fills a 256-entry word table with evenly spaced values, adjusts chip-RAM addresses in several tables by fixed offsets, opens the graphics library to obtain display resources, then programs copper move instructions for multiple display configurations while toggling DMA and coprocessor-load registers between passes, each followed by a delay loop.
- `initialize_two_data_sets`: Loads chip RAM addresses into registers a4 and a3, clears a global byte, sets a global byte to 1, loads a data address into a0, and calls another routine.
- `process_object_entries_loop`: Loops over 5 entries of 10-byte stride pointed to by a0, checking each entry's third word at offset 4 for non-negative; if valid, sets a global flag byte, copies the three words from offsets 2-6 into the structure in a2, calls another routine to resolve and dispatch them, then writes the returned words back and marks the entry's word at offset 4 as negative if the first two words are unchanged.
- `resolve_type_and_dispatch_table`: Clears a global byte, reads a word from offset 4 of the structure in a2, looks it up in a PC-relative table to get a type code, then branches on that code to select one of several data tables.
- `iterate_table_call_and_test_bit`: Loops over entries pointed to by a1, loading two words from a2 and calling a function pointer at the address in a1.
- `test_bit_in_two_tables`: Computes a byte offset from d0 (shifted right by 3) plus a value indexed through a table in a6 using d1 doubled, then tests the bit at position NOT(d0) AND 7 in that byte via two separate base pointers in a4 and a3.
- `search_table_store_index`: Loads a long value from the address in a1 and searches through an array of 8 longs starting at a PC-relative location, comparing each entry against the loaded value.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 1 from d1, then returns.
- `tiny_subq_rts_2`: Small routine of 2 instructions that subtracts 1 from d0, then returns.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 1 to d1, then returns.
- `tiny_addq_rts_2`: Small routine of 2 instructions that adds 1 to d0, then returns.
- `tiny_subq_subq_rts`: Small routine of 3 instructions that subtracts 1 from d0, then subtracts 1 from d1, then returns.
- `tiny_addq_subq_rts`: Small routine of 3 instructions that adds 1 to d1, then subtracts 1 from d0, then returns.
- `tiny_addq_addq_rts`: Small routine of 3 instructions that adds 1 to d0, then adds 1 to d1, then returns.
- `tiny_addq_subq_rts_2`: Small routine of 3 instructions that adds 1 to d0, then subtracts 1 from d1, then returns.
- `initialize_frame_from_descriptor_2`: Loads a structure pointer into a6, initializes a counter at offset -8 from it, stores a word from offset -10 into a global variable, then iterates over a table of pointers checking each entry's value at offset 2 against 819.
- `initialize_frame_from_descriptor`: Calls a setup routine, then reads a signed byte from the current data pointer to select an entry index.
- `scale_coordinate_pairs_to_screen_2`: Reads a count and a divisor from a structure in a6, then loops that many times reading pairs of signed words from the source data.
- `init_sprite_entry_fields`: Computes a pointer by adding an offset of ten thousand to a value from a global table, then checks bit six of a byte at offset zero of the structure in a5; if that bit is set it returns immediately.
- `swap_globals_init_blitter_a5`: Swaps two consecutive longs in a global pair by exchanging d0 and d1 after loading them.
- `swap_globals_init_blitter_alt`: Swaps two consecutive longs in a global pair by exchanging d0 and d1 after loading them.
- `decrement_nibbles_until_zero`: Reads a 16-bit value from offset -10 of the structure in a6 and loops 4 times over its nibbles.
- `initialize_state_and_process_pairs`: Stores sentinel values (negative 1 as a long at offset 66, negative 1 as a word at offset 112, 32768 at offset 114, and 40 at offset 94) into the structure in a5.
- `toggle_bit_and_setup_blitter`: Compares two coordinate pairs in d0/d1 and d2/d3, swapping them if needed so the first pair is larger.
- `process_animation_frame_list`: Checks a global flag; if clear, stores 21248 into a global word, then iterates over a table of structure pointers until a negative sentinel, decrementing each active structure's countdown word or advancing its animation state by loading a new frame word and copying a long value from a data table indexed by the current sub-state byte.
- `populate_blitter_block_entries`: Stores the value 4608 into a global word, sets a global byte to 1, then checks a flag byte and returns immediately if it is zero.
- `compare_and_adjust_nibble_pairs_2`: Loops 15 times over pairs of 16-bit values read from two arrays (one via a0 offset by 2 and 4 per iteration, the other via a1).
- `copy_bytes_and_init_blitter_blocks`: Copies 4 bytes from a PC-relative data table into a global buffer at address 26902 using a loop.
- `init_blitter_for_nine_rows`: Loops 9 times, each iteration reading a byte from a0 into d1 and calling another routine that returns two addresses.
- `frag_lea_moveq_cmp_beq_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a3, then loads 46 into d0, then compares d1 with the memory at a3 (advancing a3), then branches if the last result was zero, then adds 4 to a2, then loops back while counting down d0, then returns.
- `sort_nibble_pairs_with_raster_sync`: Calls a raster-wait routine d7 times per pass, then iterates over pairs of 16-bit words pointed to by a0 and a1, comparing the low nibbles of each pair across two iterations.
- `wait_for_raster_line`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_level_data_and_clear_audio`: Stores a base address into a global variable, scans 127 bytes at offset 952 of that structure to find the first value greater than zero, then uses that value to compute an offset into a data table.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `increment_frame_counter_check_flag`: Saves registers d0-d4/a0-a6, increments a global byte counter at offset 26459, then compares it against a threshold byte read from a nearby global; if the counter has not exceeded the threshold it clears the counter to zero.
- `update_audio_channel_periods_2`: Processes four audio channels by calling a command dispatcher for each channel's control structure, then computes and writes period values to the three AUD0LCH through AUD3LCH hardware registers based on per-channel state including frequency tables, vibrato effects, and pitch-bend parameters stored in global variables.
- `process_sprite_command_entry`: Processes a sprite command structure pointed to by a6: if the pointer is null it calls an initialization routine, then combines high nibbles from bytes 0 and 1 to index into a descriptor table, copying base address, dimensions, scroll-table index, and flags into the structure.
- `dispatch_scroll_command_handler`: Calls another routine, then reads the low 12 bits of the word at offset 2 of the structure in a6; if zero it stores the scroll position from offset 16 into offset 6 of the structure in a5 and returns.
- `scroll_position_handler`: Handles scroll commands by reading a direction nibble from offset 3 of the structure in a6 and adjusting the 12-bit scroll position at offset 16, clamping it between 113 and 856 with wrap-around.
- `find_scroll_threshold_and_compare`: Searches a table selected by the byte at offset 18 of the structure in a6 for the first entry greater than the low 12 bits of the word at offset 0, then stores that threshold into offset 24 and compares it against the word at offset 16 to set a direction flag at offset 22 or zero out offset 24.
- `adjust_scroll_position_and_clamp`: Reads a word at offset 24 of the structure in a6 and returns if it is zero.
- `dispatch_input_command_handler`: A large multi-branch dispatcher that reads a command byte from offset 3 of the structure in a6 and branches to one of several handlers.
- `dispatch_input_command_handlers`: Calls another routine, then reads the low nibble of byte 2 of the structure in a6 as a command selector and branches to one of several handlers for commands 9 through 15; if none match it falls through to a second dispatcher that reads the high nibble of byte 3 and branches on values 0 through 15.
- `dispatch_hardware_command_handlers`: A large multi-branch dispatcher that reads a command nibble from offset 3 of the structure in a6 and branches to one of many handlers.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bchg.b, btst.l) and then falls through into the code that follows, with no return of its own.

### Statix (playable preview) (1995)(Black Legend)[m Interactive].adf:Statix_Intro#unpacked

- `initialize_intro_display_system`: Opens graphics.library, fills a 256-entry word table with evenly spaced values, builds multiple blitter descriptor blocks by writing chip-memory source addresses into linked lists with fixed stride increments, sets copper-list and DMA control registers to configure the display, then enters a loop that loads sprite data via blitter moves while waiting for vertical blank using raster-line polling.
- `assign_device_names_via_library_2`: Sets a global flag byte to 1, loads a pointer to a descriptor table, a source data address, and a destination buffer, then calls a helper routine that processes five consecutive 10-byte entries.
- `process_five_descriptor_entries`: Loops 5 times over consecutive 10-byte entries pointed to by a0.
- `resolve_type_and_call_handler`: Clears a global byte, then reads a word from offset 4 of the structure in a2 and looks it up in a PC-relative table to get a type code.
- `test_collision_and_set_bitplane`: Loads two words from the address in a2 into d0-d1, calls a function pointer stored at (a1), then tests a bit condition via another routine.
- `test_bit_in_two_planes`: Computes a byte-plane offset from coordinates in d0 and d1 using a row-offset table at a6, then tests the resulting bit position (d0 modulo 8) in the plane pointed to by a4; if that bit is clear it also tests the same position in the plane at a3.
- `find_index_in_pointer_table`: Searches a table of eight long-word pointers starting at a PC-relative address for a match against the value stored at (a1).
- `tiny_subq_rts_3`: Small routine of 2 instructions that subtracts 1 from d1, then returns.
- `tiny_subq_rts_4`: Small routine of 2 instructions that subtracts 1 from d0, then returns.
- `tiny_addq_rts_3`: Small routine of 2 instructions that adds 1 to d1, then returns.
- `tiny_addq_rts_4`: Small routine of 2 instructions that adds 1 to d0, then returns.
- `tiny_subq_subq_rts_2`: Small routine of 3 instructions that subtracts 1 from d0, then subtracts 1 from d1, then returns.
- `tiny_addq_subq_rts_3`: Small routine of 3 instructions that adds 1 to d1, then subtracts 1 from d0, then returns.
- `tiny_addq_addq_rts_2`: Small routine of 3 instructions that adds 1 to d0, then adds 1 to d1, then returns.
- `tiny_addq_subq_rts_4`: Small routine of 3 instructions that adds 1 to d0, then subtracts 1 from d1, then returns.
- `initialize_objects_and_tick_frame`: Loads a structure pointer from a PC-relative location, checks a countdown word at offset negative 8 and initializes it from offset negative 6 if zero.
- `load_sprite_descriptor_from_table`: Calls a setup routine, then reads a signed byte from the structure pointed to by a0 to select an entry index.
- `scale_coordinate_pairs_to_screen`: Reads a count from offset 6 of the structure in a6 and iterates that many times over pairs of 16-bit values starting at offset 8.
- `initialize_blitter_state_block`: Tests bit 6 of the byte at a5; if clear it zeroes the long at offset 98, stores constant values into offsets 62 through 69 and 78 through 87 of the structure in a5, including a computed address from a global plus an offset of 10200, and writes the word 16340 at offset 86.
- `swap_globals_and_set_blitter_registers`: Swaps two consecutive long words in a global variable pair starting at a PC-relative address, then adds 1760 to the new second value and stores it as two words into a separate global.
- `swap_globals_set_alternate_blitter`: Swaps two consecutive long words in a global variable pair starting at a PC-relative address, adds 1760 to the new second value and stores it as two words into a separate global.
- `adjust_nibbles_toward_target`: Reads a 16-bit value from offset negative 10 of the frame in a6, then loops four times comparing the low nibble against zero; if nonzero it decrements the value before rotating right by 4 bits.
- `initialize_object_state_and_load`: Stores sentinel values (-1 at offsets 66 and 112, 32768 at offset 114, and 40 at offset 94) into the structure in a5.
- `toggle_bit_and_configure_blitter`: Compares two coordinate pairs, swaps them if needed so d0 holds the smaller, computes a bitmask from the column position within a byte, and toggles that bit in the plane addressed via a global base plus a row-offset table at a4.
- `initialize_entry_state_machine`: Iterates over a table of entries, decrementing countdown values or advancing state bytes at offset 3 and loading data from sub-tables at offsets 6 and 12 when an entry reaches zero, then sets a global word to 20992.
- `initialize_blitter_block_list`: Sets a 16-bit global value to 4608 and a flag byte to 1, then checks if a companion flag is already set; if so it returns immediately.
- `compare_nibbles_adjust_array`: Loops 15 times over pairs of 16-bit words starting at offset 2 of the structure in a0, comparing each word's four nibbles against corresponding nibbles from words read through a1.
- `copy_bytes_and_init_blitter_blocks_2`: Copies 4 bytes from a PC-relative data table into a global buffer using a loop of 4 iterations.
- `configure_sprite_positions_from_lookup`: Loops 10 times, reading a byte from (a0)+ each iteration and calling a search routine with it.
- `search_character_in_string_table`: Scans up to 47 single-byte entries starting at a PC-relative address, comparing each against the byte in d1.
- `compare_and_adjust_nibble_pairs`: Loops over word-sized entries pointed to by a0 and a1, comparing the low nibbles of each pair across two iterations.
- `wait_for_raster_line_2`: Busy-waits by reading the beam position registers (VPOSR/VHPOSR) until the display beam reaches a given raster line, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_level_data_pointers`: Scans 128 bytes starting at offset 952 of a data block to find the first byte greater than zero, then computes an address from that value and builds a table of 30 long-word pointers into the data block.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_movem_addq_move_cmp_bcs_clr_tst_be`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then copies a location in the code to d0, then compares d0 with a location in the code, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_audio_channel_periods`: Processes four audio channel command structures (at offsets 7010, 7096, 7122, and 7150 in a global data area), each paired with an Amiga audio register base (a fixed address, a fixed address, a fixed address, a fixed address), by calling a command dispatcher for each.
- `load_audio_channels_and_advance_music_row`: Computes an audio sample offset by scaling a table-indexed value, then loads four channel definitions (sprite pointers, positions, and animation data) into temporary buffers via a helper routine.
- `initialize_sprite_from_definition`: Reads a sprite definition entry indexed by a nibble pair extracted from the command bytes, copies its hardware pointer, position, and animation data into the sprite structure in a6, then resolves the hardware sprite slot via a lookup table and writes the initial position and DMA control word to the blitter/sprite hardware registers.
- `process_sprite_command`: Updates the position fields of a sprite structure by adding an offset, resolves a hardware sprite entry via a table lookup, and dispatches specific command nibbles (3, 5, 9) to a shared handler routine before returning.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `resolve_sprite_entry_and_apply_hardware`: Searches a 37-entry table for the closest match to the low 12 bits of the word at offset 0 of the structure in a6, then uses the match index together with a byte at offset 18 as an index into a secondary table (stride 72 bytes) to write a resolved value back to offset 16.
- `enable_audio_dma_and_advance_row`: Delays, enables accumulated audio DMA, writes four channel sample pointers and lengths, advances row and pattern counters, handles delay flags, restores registers, and returns.
- `dispatch_command_nibble_2`: Calls another routine, then reads the low nibble of the command byte at offset 3 of the structure in a6 and branches to one of several handlers based on its value (1 through 7, 10, and 14), or stores word at offset 16 into offset 6 of the structure in a5 if the nibble is unhandled.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `dispatch_scroll_direction_by_division`: Reads a byte from a global variable, divides it by 3 using signed division, then checks whether the upper word of the result is zero or equals 2 to branch to different code paths.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Doubles d0 as an index, computes a row offset from the byte at offset 18 of the structure in a6 multiplied by 72, then scans up to 36 word entries in a table starting at that row.
- `frag_move_rts_2`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrement_scroll_position_with_clamp`: Checks a global flag byte; if zero it masks the low nibble from the byte at offset 3 of the structure in a6, subtracts that value from the word at offset 16, then checks whether the lower 12 bits of the result are below 113.
- `increment_scroll_position_with_clamp`: Checks a global flag byte; if zero it masks the low nibble from the byte at offset 3 of the structure in a6, adds that value to the word at offset 16, then checks whether the lower 12 bits of the result are at or above 856.
- `search_table_and_set_flag`: Masks the word at offset 0 of the structure in a6 to 12 bits, then uses the byte at offset 18 multiplied by 74 as an index into a table of 16-bit entries.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `update_position_and_lookup_table`: Returns immediately if the word at offset 24 of the structure in a6 is zero.
- `calculate_index_and_store`: Subtracts a value from a word, performs a loop to find a value in a table based on a calculated index, and stores the result into a structure.
- `merge_nibble_flags_and_compute`: Reads a byte from offset 3 of the structure in a6; if nonzero it selectively merges the high and low nibbles into the byte at offset 26 by OR-ing non-zero nibble halves.
- `compute_displacement_from_flags`: Reads a byte from offset 27 of the structure in a6, extracts bits via shift and mask to form an index into a table addressed by a4.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `update_scroll_and_compute_offset`: Updates the high and low nibbles of a byte at offset 28 in the structure pointed to by a6 from the corresponding nibbles of the byte at offset 3, then computes a scaled pixel offset using a lookup table indexed by a value derived from offsets 29 and 30.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `scale_byte_by_nibble_and_add`: Reads a byte from memory indexed by d0.w into a4, multiplies it by the low nibble of the byte at offset 28 of the structure in a6, then shifts the product right by 6.
- `clamp_and_update_value`: Calculates the difference between two values, clamps the result between zero and sixty-four, stores it in a structure, and updates a byte by merging a shifted nibble from a neighboring byte.
- `decrement_counter_and_adjust_pointer`: Reads the byte at offset 3 of the structure in a6 and branches if it is zero.
- `frag_move_rts_3`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `add_nibble_to_byte_and_clamp`: Reads the byte at offset 3 of the structure in a6, shifts right by 4 to extract the high nibble, and adds it to the byte at offset 19.
- `decrement_and_clamp_byte`: Subtracts the low nibble of the byte at offset 3 of the structure in a6 from the byte at offset 19, clears that byte to zero when the result is negative, and stores the resulting byte as a word at offset 8 of the structure in a5.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `clamp_and_store_byte`: Reads a byte from offset 3 of a structure in a6, clamps its value to a maximum of sixty-four, and stores the result in both a byte at offset 19 and a word at offset 8 of a structure in a5.
- `compute_combined_nibble_sum`: Reads the byte at offset 3 of the structure in a6, extracts the high nibble, multiplies it by 10, adds the low nibble, and compares the sum against 63.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `dispatch_low_nibble_command`: Calls another routine, reads the low nibble of the command byte at offset 2 of the structure in a6, and branches to one of six handlers based on whether the value is 9, 11, 13, 14, 15, or 12; if none match it falls through to a default handler.
- `dispatch_command_nibble`: Reads the high nibble of the command byte at offset 3 of the structure in a6 and branches to one of several handlers based on its value (1 through 15, skipping 8).
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `check_flag_and_decrement_counter`: Tests a global byte variable and branches to an external address if nonzero.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_lsr_rts`: Short code fragment that copies a location in the code to d0, then shifts d0 right by 4, then copies d0 to the memory at an offset from a6, then returns.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `decode_and_copy_title_data`: Reads a nibble from a table entry and, if a global variable and the entry satisfy a modulo condition, copies two 32-bit words and one 16-bit word from the table through a pointer, performs two delay loops, writes a modified value to a global variable, and then copies two more 32-bit words from the table.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a location in the code, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `clear_sprite_entry_2`: Reads a nibble from the high bits of the byte at offset 31 in the structure pointed to by a6, uses it as an index into a global table, and adds the result to the byte at offset 35.
