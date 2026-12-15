# Game 4740 (Street Fighter (1988)(GO!)[h DJ99]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04740). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909058 top-level bytes in 43 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 245 of 245 named (0 author symbols), 245 of 245 described (65 by rule, 127 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3541 of 3541 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 19800 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6591 of 6591 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 587849 |
| code | 25206 |
| data | 117620 |
| padding | 9423 |
| unused | 168960 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Type | 2 | 117 | 2 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 493 | 33 |
| Street Fighter (1988)(GO!)[h DJ99].adf:GAME | 1 | 4316 | 138 |
| Street Fighter (1988)(GO!)[h DJ99].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 940 | 67 |
| overlay.pc1 (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |

## Cases handled

- Street Fighter (1988)(GO!)[h DJ99]/Street Fighter (1988)(GO!)[h DJ99].adf:g/joe.pc1: The Champ data cruncher (xfd)-packed, unpacked with ancient (18015 -> 833 bytes)
- 5 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Street Fighter (1988)(GO!)[h DJ99]/Street Fighter (1988)(GO!)[h DJ99].adf:g/overlay.pc1: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- RAMSCAN: 1 confirmed routine segment(s) from the run-end RAM image, 50 bytes, added as run-time units
- 1 never-loaded region(s), 19800 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Type

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Port-Handler

- `process_hunk_relocation_table`: Processes Amiga hunk relocation tables by reading hunk type codes (comparing against values 82, 87, 1001, and 1002) and dispatching each entry through a jump table to apply the corresponding relocation.

### Disk-Validator

- `initialize_match_state`: Initializes match state by writing digit characters into a display buffer, resetting several global counters and flags at offsets 652 through 776 of the main structure, clearing a per-player array to -1 in a loop, then building a bitmask table from two global values in another loop.

### Ram-Handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `process_dos_event_dispatch_loop`: Initializes a table of 4-byte entries by zeroing them, writes a four-byte value with high byte two at an offset beyond the loop range, then enters a dispatch loop that reads a command code from the table and branches on it to call subroutines via a function pointer.
- `allocate_object_and_dispatch_events_2`: Allocates an object slot by calling a system dispatcher with function code 212, stores the resulting index at offset 192 of the structure in a0, writes a type tag and initializes up to 6 sub-entries in a loop, then enters a large event-processing dispatch loop that reads a command value from the allocated object's slot and branches on it (values 0 through 34) to perform further dispatcher calls and field updates.
- `allocate_object_and_dispatch_events`: Allocates an object slot by calling a system dispatcher with function code 212, stores the resulting index at offset 192 of the structure in a1, writes that index and type value 2 into parallel tables pointed to by a0, then calls the dispatcher twice more to obtain values stored at offsets 196 and 200.
- `dispatch_event_type_table`: Reads an event type index from a table at offset 8 of a structure pointed to by a0, indexed by a value stored at offset 200 of the structure in a1, then branches through a jump table handling over twenty distinct event type values.
- `dispatch_event_handler_table`: Reads an event code from a table indexed by a value at offset 200 of a structure, then uses it as an index into a jump table to dispatch one of many handler cases.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `process_object_event_dispatch`: Reads an event type index from offset 200 of the object structure in a1, looks up two associated values from tables at offsets 20 and 24 of the table base in a0, then dispatches through a function pointer in a5 with command codes 232 and 216 to handle the event.
- `dispatch_event_from_table`: Reads an event index from offset 200 of the structure in a1, looks up two related values from tables indexed by that value (at offsets 24 and 20 of the table in a0), then calls through a5 twice with different parameters and base pointers before branching to another routine.
- `copy_four_table_entries_and_dispatch`: Reads a 32-bit index from offset 200 of the structure in a1, multiplies it by four, then copies four consecutive longwords from offsets 20, 24, 28 and 32 (indexed by that value) through a0 into registers d1 through d4.
- `load_animation_frames_by_type`: Loads two animation frame pointers from tables indexed by a type value at offset 200 of the structure in a1, storing them at offsets 204 and 236 respectively via three dispatch calls.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 220 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_sprite_animation_frames`: Reads a sprite or animation type index from a table at offset 8 of a structure pointed to by a0, indexed by a value stored at offset 200 of the structure in a1, then branches through a large switch table to invoke one or more drawing routines via a function pointer in a5.
- `dispatch_object_event_handlers`: Reads an event index from offset 200 of the structure in a1, scales it by four, and loads three related values from tables pointed to by a0 at offsets 20, 24, and 28.
- `load_sprite_tile_pointers`: Reads an index from offset 200 of the structure in a1, multiplies it by four, and uses that as an offset into three parallel tables pointed to by a0 (at offsets 20, 24, and 28) to load three values into d1, d2, and d3.
- `process_sprite_command_dispatch`: Reads a command index from offset 200 of the structure in a1, uses it to look up three values from tables indexed through a0 at offsets 20, 24, and 28, then calls a function pointer in a5 twice with different parameters (command codes 232 and 216) before branching to another routine.
- `draw_sprite_pair_via_dispatch`: Reads a sprite index from offset 200 of the structure in a1, multiplies it by four, and loads three consecutive longwords from tables indexed by that value using base pointers in a0.
- `dispatch_event_type_table_2`: Reads an event type index from offset 200 of the structure in a1, shifts it by two for array indexing, loads three related values from consecutive offsets (20, 24, 28) in a table pointed to by a0, then makes two indirect calls through a5 with different parameters and data pointers before branching to another routine.
- `dispatch_event_type_table_3`: Reads an event type index from offset 200 of a structure in a1, looks up a handler function pointer from a table at offset 20 of a structure in a0 (indexed by type times four), and dispatches through a jump table using that type value.
- `copy_field_through_dispatch_pointer`: Reads a long from offset 200 of the structure in a1, uses it as an index shifted left by 2 into the table at offset 20 of a0, and calls through the function pointer in a5 with that value.
- `copy_two_fields_via_dispatch`: Calls through a function pointer in a5 twice via a dispatch helper, first copying the long at offset 236 of the structure in a1 to offset 204 of the structure in a2 with size constant 236, then copying the long at offset 220 of the structure in a1 to offset 220 of the structure in a2 with size constant 220, before branching out to another code region.
- `dispatch_sprite_command_pair`: Reads an index from offset 200 of the structure in a1, looks up a four-byte entry from a table at offset 20 of the structure in a0, then calls through a5 with command code 232 and a pointer set to offset 5996 of a4.
- `check_flag_and_call_dispatch`: Tests a long word at offset 600 of the structure in a2 and branches away if nonzero; otherwise sets up parameters (d3=0, d2=-1, d1 from offset 200 of a1, command 216) and calls through a5 twice with different source pointers (offsets 196 and 336 of a2), then issues a third call with d3=202, and branches to another routine.
- `draw_two_sprite_frames`: Reads a value from offset 200 of the structure in a1, passes it with constants 232 and 216 along with base addresses computed from a4 and a2 to a function pointer in a5 twice, then branches to another location.
- `load_sprite_and_check_validity`: Reads an index from offset 200 of the structure in a1, shifts it left by two, and uses it to fetch a pointer from a table at offset 20 of the structure in a0.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 0 into d3, then loads 255 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_2`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_object_event_type`: Reads an event type index from offset 200 of the object structure in a1, looks up a mapped value from a table at offset 8 of the structure in a0 using that index scaled by four, then branches through a chain of comparisons against constants (2, 5, 7, 8, 9, 15, 16-23, 24-29, 34, 82, 87, and 1005-1008) to dispatch to the appropriate handler routine.
- `dispatch_secondary_event_types`: Compares the event type value in d1 against constants 17 through 23 (skipping 20) using a chain of moveq-and-branch pairs, jumping to distinct handler subroutines for each match.
- `dispatch_command_code_range`: Compares the command code in d1 against values 25 through 34 and branches to one of several handlers based on the match, falling through to a default handler for value 31 or any unmatched code below 34.
- `dispatch_secondary_command_codes`: Compares the command code in d1 against specific values (82, 87, 1005 through 1008) and branches to corresponding handlers for each match, falling through to a default handler if none match.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### Street Fighter (1988)(GO!)[h DJ99].adf:GAME

- `allocate_memory_open_dos`: Allocates an address bytes and two blocks of 16384 bytes each via AllocMem, opens dos.library, logs start/finish addresses and memory pointers as hex strings through a debug output helper, then calls the hunk relocation table processor on the loaded program data.
- `convert_long_to_hex_string`: Converts the 32-bit value in a1 into an 8-character uppercase hexadecimal ASCII string written backward into the buffer pointed to by a0, using digits and letters A through F.
- `initialize_display_hardware`: Clears 100 words starting at a chip-memory address, calls several subroutines to load graphics data, then programs Amiga custom registers including DMACON (disabling and re-enabling DMA), BPLCON0, BPLCON1, BPL1MOD, DDFSTRT, DDFSTOP, DIWSTRT, DIWSTOP, and sets all eight sprite position pointers to a common address while clearing their control words.
- `frag_movem_bsr_move_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to the stack, then returns.
- `deinterleave_and_copy_graphics_data`: Calls a decompression routine to load data into chip memory at address sixty thousand, then deinterleaves four-word groups from that buffer into a destination table via a global pointer, copying 4000 interleaved groups followed by 8000 longword copies, and finally sets a global flag word to 1.
- `initialize_display_and_clear_state`: Calls a setup routine, masks a global selection value to two bits, clears several global state words at offsets from sixty thousand, computes a doubled count into another global, conditionally calls display and blit routines with chip memory addresses thirty thousand and forty thousand, and fills eight bytes of a local buffer with the ASCII character zero.
- `initialize_game_startup_state`: Calls three subroutines to load display and sprite data, sets a global byte at offset 4920 to 3, then calls another routine with d0 set to 3000.
- `initialize_game_state_and_load_resources`: Loads two resource tables via a helper, clears four hardware registers at addresses ending in f0, f2, f4, and f8, stores three ASCII digit bytes (48, 54, 48) into a global buffer, calls five subroutines for display and state setup, loads another resource table, sets a global word to one, then reads a value from a helper routine, masks it with one, adds one, and stores the result as a byte in a global variable.
- `process_frame_and_check_round_state`: Calls multiple subroutines to update character states, timers, and scroll positions, then compares a word at offset 70 of a PC-relative structure against two global words, calling another routine with a flag when either differs.
- `advance_sequence_table_index`: Checks a flag at offset 2 of a global structure; if set, it indexes a byte table by the current counter and sets the flag to 255 when the entry is nonzero.
- `control_audio_volume_state`: Checks flags at offsets 88, 89, 81, 80, 69, and 96 of a global data structure to decide whether to mute or unmute audio.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 50 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `poll_keyboard_serial_data`: Checks bit three of the CIA interrupt request register and, if set, reads a byte from the keyboard serial data register.
- `reset_cia_timer_keyboard`: Clears a byte in memory at a0 offset by d0, then programs CIAA Timer A high byte to 255 and sets CIAA Control Register A to 65 to start the timer.
- `frag_move_dbra_rts`: Short code fragment that copies 799 to d7, then loops back while counting down d7, then loops back while counting down d0, then returns.
- `frag_lea_move_cmp_beq_rts`: Short code fragment that loads the address of a location in the code into a4, then copies the memory at a4 to d0, then compares d0 with the memory at a4, then branches if the last result was zero, then returns.
- `frag_move_lea_andi_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then masks d0 with 255, then copies an indexed entry from a0 to d0, then copies the top of the stack to a0, then masks d0 with 255, then returns.
- `expand_run_length_encoded_file`: Calls a file-loading routine with a table entry selected by multiplying an index in d0 by 16, then expands run-length encoded data from chip memory at address 30000 into a destination buffer at address 50000.
- `frag_move_movea_mulu_lea_bsr_bra`: Short code fragment that copies a0 to the stack, then copies a0 to a1, then multiplies d0 by 16 (unsigned), then loads the address of a location in the code into a0, then loads the address of an indexed entry from a0 into a0, then calls another routine, then copies the top of the stack to a0, then jumps to another point in the code.
- `decompress_and_interleave_graphics`: Calls a file-loading routine to read compressed data into a buffer, then decompresses run-length encoded segments from offset 34 of that buffer into an intermediate table.
- `open_read_close_file`: Stores a buffer pointer and length into a global structure, calls dos library Open with mode 1005 (read), then Read from the returned file handle into the stored buffer for the stored length, then Close.
- `update_country_selection_screen`: Calls a joystick polling routine, then selects a COPPER list base address from a global pointer adjusted by flags in the joypad register at offset 5FFEA. It writes border color values (255, 65535, 65280) into bitplane memory at offsets from chip address 8000 for one row, then fills forty-one rows with colors 192 and 768, then writes another single row of border colors.
- `poll_joystick_fire_buttons`: Reads Custom joypad data registers at offsets 12 and 10 of the Custom chip base, passes each through a bit-processing subroutine, and stores results into two global words.
- `calculate_bit_mask`: Performs bitwise operations on a word value including bit testing, setting, shifting, and XOR calculation, then applies masking based on specific bit conditions to produce a result in a register.
- `load_country_selection_screen`: Calls a setup routine, then uses a global selection value multiplied by twenty-four as an offset into a sprite data table at address one hundred eight thousand.
- `run_main_game_loop_frame`: Calls a sequence-table advance routine, stores the result masked to one bit plus one into a global byte, then clears and initializes several global state variables.
- `copy_graphics_to_display_buffer`: Calls a subroutine, checks a global word flag at address 5FF9C, and if zero calls another routine that decompresses data.
- `load_character_select_graphics`: Calls a setup routine, then loops four times copying sprite pattern data from two source tables into chip memory at addresses three thousand eight hundred forty and five thousand six hundred sixty four with interleaved word planes.
- `load_initial_display_and_sprite_data`: Loads two resource tables via helpers, copies three blocks of data into chip memory at addresses around 5b60, 5d48, and 5d78 using indexed offsets from a global word through a lookup table.
- `sort_adjacent_entry_pairs`: Iterates over pairs of entries in two parallel tables (one with 9-byte stride, one with 4-byte stride), comparing up to 8 bytes per entry.
- `frag_move_bra_2`: Short code fragment that copies 6 to d1, then jumps to another point in the code.
- `fill_blank_digits_with_zeros`: Scans a seven-character ASCII digit buffer starting at index five, replacing space characters with the character zero.
- `increment_bcd_digit_string`: Increments a single ASCII digit in a buffer pointed to by a2 at index d1.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_add_cmpi_bcc_rts`: Short code fragment that adds d0 to the memory at an offset from a0, then compares the memory at an offset from a0 with 58, then branches if the carry flag is clear, then returns.
- `frag_move_subq_moveq_bra`: Short code fragment that copies 48 to the memory at an offset from a0, then subtracts 1 from a0, then loads 1 into d0, then jumps to another point in the code.
- `decrement_ascii_digit_string`: Takes a pointer in a0 and a borrow value in d0, then subtracts the borrow from the byte at a0.
- `update_digit_display_timer`: Increments a global word counter masked to four bits; when it reaches zero every sixteen calls, it decrements an ASCII digit string at a global variable by one and branches into another routine.
- `frag_move_lsr_roxl_dbra_exg_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies 15 to d5, then shifts d0 right by d2, then rotates d1 left through the extend flag by d2, then loops back while counting down d5, then exchanges d0 and d1, then returns.
- `render_score_bonuses`: When the input mode is less than 2, sets a global state variable, decrements a countdown word at a chip address selected by a second parameter, and when it reaches zero renders bonus text strings into chip memory via a text-rendering routine.
- `display_result_screen_with_delay`: Stores an argument into a global word, calls subroutines to load graphics and clear state, sets up a descriptor structure with frame count 7 at offset 4 and clears offset 8, selects between two source addresses (chip memory forty thousand or thirty thousand) based on the global flag.
- `init_scene_with_text_and_delay`: Loads text data, clears a frame counter at offset 8 of a structure in a6 and sets offset 4 to 9, calls several subroutines for copper-list setup and background compositing, loads another text block, then tail-calls a delay routine with 3000 iterations.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (nop) and then falls through into the code that follows, with no return of its own.
- `toggle_copper_jump_list`: Checks a global longword pair; if the second value equals an address it swaps the two values and selects one of two COPPER jump-list addresses, otherwise it does the reverse swap and selects the other address.
- `frag_lea_move_lsl_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of the memory at an offset from a1 into a2, then copies 15 to d0, then copies the memory at a0 (advancing a0) to d7, then shifts d7 left by 1, then copies d7 to the memory at a2 (advancing a2), then loops back while counting down d0, then returns.
- `frag_lea_movea_move_clr_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to a0, then copies 1999 to d0, then clears the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d0, then returns.
- `supervisor_call_make_dos`: Pushes four arguments onto the supervisor stack (function word 5, two longword parameters of negative one each, and a function word of zero) then executes trap 14 to invoke the Exec MakeDos dispatch vector.
- `copy_interleaved_word_planes`: Copies words from a source buffer in a1 into four interleaved destination planes at byte offsets 0, 32768, 65536, and 98304 from a base computed by adding a global pointer to the value in a0 shifted right by 2.
- `frag_nop_bsr_rts`: Short code fragment that pauses for one no-operation step, then calls another routine (3 times in a row), then returns.
- `frag_move_lea_bsr_adda_dbra_rts`: Short code fragment that copies 99 to d7, then loads the address of a fixed memory address into a0, then calls another routine (4 times in a row), then adds 152 to a0, then loops back while counting down d7, then returns.
- `shift_word_array_left`: Shifts a chain of twenty-one 16-bit words at offsets 0 through 152 from a0 left by one bit, propagating the carry from each word into the next.
- `copy_chip_data_to_vram`: Copies eight words per iteration from chip memory at address a fixed address into four interleaved video planes in the destination pointed to by a global pointer.
- `copy_offset_chip_data_to_vram`: Copies eight words per iteration from a chip memory source at a fixed address adjusted by a global variable masked to even and shifted left by 2, into four interleaved video planes starting at offset 4000 from a global pointer.
- `blend_chip_words_into_vram`: Reads four words from chip memory at a fixed address adjusted by a global variable masked to even and shifted left by 2, ORs them together, and if the result is nonzero inverts it to form a mask that ANDs with and then ORs new data into four interleaved video planes at offsets 0, 32768, 65536, and 98304 from a global pointer.
- `blend_fixed_chip_words_into_vram`: Reads four words from chip memory at fixed address a fixed address, ORs them together, and if nonzero inverts the result to form a mask that ANDs with and then ORs new data into four interleaved video planes at offsets 0, 32768, 65536, and 98304 from a global pointer.
- `refresh_all_bitplane_layers`: Calls two setup subroutines, then invokes four helper routines with parameters 0 and 1 to configure blending or plane selection.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `select_mask_and_font_source`: Tests d0 for zero; if nonzero it loads a0 with chip address 28008, sets d7 to 65280, and loads a1 with a local table offset then branches into shared code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_bsr_adda`: Short code fragment that copies a0 to a6, then calls another routine, then copies a6 to a0, then adds 8 to a0.
- `copy_longword_pairs_to_planes`: Copies two longwords (8 bytes) per iteration from one of two fixed source addresses (a fixed address or a fixed address, selected by whether d0 is zero) into the destination in a0.
- `copy_longword_octets_to_planes`: Copies eight longwords (32 bytes) per iteration from one of three fixed source addresses (a fixed address, a fixed address, or a fixed address, selected by decrementing d0 and testing for negative) into the destination in a0.
- `scale_and_fill_word_planes`: Fills four interleaved word planes with values derived from a global variable shifted right by a count in d0.
- `mask_and_blend_word_planes`: Masks four interleaved word planes at offsets 0, 32768, 65536, and 98304 with a shifted mask derived from d0, then ORs in data from a font table selected by a character byte read from a1.
- `render_glyph_to_word_planes`: Reads character codes from a byte stream in a1 until a zero terminator, maps each code to a glyph table at one of two base addresses using the character value as an index, and writes 4-word-wide glyph rows into four interleaved planes at offsets 0, 32768, 65536, and 98304 from a0.
- `render_glyph_with_transparency`: Reads character codes from a byte stream in a1 until a zero terminator and renders each glyph into four interleaved planes at offsets 0, 32768, 65536, and 98304 from a0.
- `render_glyph_alternate_tables`: Reads character codes from a byte stream in a1 until a zero terminator and renders glyphs from two alternate font tables at different base addresses than the other render routines.
- `frag_move_tst_beq_bsr_movea_adda_bra_rt`: Short code fragment that copies 65280 to d7, then tests the memory at a1, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then adds 360 to a0, then jumps to another point in the code, then returns.
- `clear_bitplane_memory_region`: Clears a large rectangular region of four bitplanes by AND-ing each word with zero.
- `frag_addi_move_eor_rts`: Short code fragment that adds 37799 to a fixed memory address, then copies a fixed memory address to d0, then exclusive-ors d0 into a fixed memory address, then copies a fixed memory address to d0, then returns.
- `frag_lea_clr_bsr_rts`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then clears a fixed memory address, then calls another routine, then returns.
- `decrement_animation_frame_counter`: Checks that a global mode word equals 3 and a frame counter at another global address is nonzero.
- `update_sprite_animation_timers`: Tests a global mode word; if zero it calls two sub-routines in one order, otherwise in the reverse order.
- `dispatch_sprite_bitplane_composite`: Reads a frame index from offset four of the structure in a6 and returns if it exceeds eighteen.
- `apply_xor_mask_to_bitplanes`: For each group of four 16-bit words read from the source table pointed to by a1, computes an XOR mask by OR-ing all four words together and then XOR-ing with d2, then applies that mask to four separate bitplane destination buffers (at offsets 0, 32768, 65536, and 98304 bytes from a0) using AND to clear bits and OR to set bits.
- `apply_xor_mask_to_bitplanes_2`: For each of several groups of four consecutive 16-bit words read from the source table in a1, computes their bitwise OR, XORs it with a mask value in d2, then ANDs that result into the destination bitplane word at the current offset and ORs the corresponding source word into the same location.
- `apply_xor_mask_to_bitplanes_3`: Reads four 16-bit words from the source table in a1, ORs them together, XORs the result with d2 to form a mask, then for each of four bitplane destinations (offset by 0, 8000, 16000, and 24000 bytes) ANDs the existing plane word with the mask and ORs in the corresponding source word.
- `composite_bitplane_mask_blit`: ORs four consecutive 16-bit words from the source table in a1, XORs the result with d2 to form a mask, then for each of four planes ANDs the mask into the destination word at offsets 0, 16384, 32768 and 49152 bytes from a0 and ORs the corresponding source word into it.
- `composite_blit_with_conditional_clear`: Performs the same four-plane masked OR blit as its sibling, writing to offsets 0, 16384, 32768 and 49152 from a0 and advancing a0 by 2.
- `composite_blit_with_tail_clear`: Executes the identical four-plane masked OR blit across offsets 0, 16384, 32768 and 49152 from a0, advancing a0 by 2.
- `apply_transparency_mask_to_bitplanes`: Reads four words from the pointer in a1, ORs them together, XORs with d2 to form a mask word, then ANDs that mask against the first bitplane word at a0 and ORs the first source word into it.
- `blit_masked_tiles_with_xor`: For each group of four 16-bit words read from the source pointed to by a1, computes an XOR mask by OR-ing all four words together and XOR-ing with d2, then byte-swaps that mask into d1 for use as the carry-over mask on the next iteration.
- `blit_byte_planes_xor_mask`: For each group of four source words pointed to by a1, ORs them together, XORs with d2, swaps bytes, and uses the result as a mask to AND into four display planes at offsets 0, 32768, 65536, and 98304 from a0.
- `apply_byte_swapped_bitmask_planes`: For each pair of source words pointed to by a1, ORs all four together, XORs with a mask in d2, swaps bytes, and ANDs the result into four display planes at offsets 0, 8192, 16384, and 24576 from a0.
- `apply_bitmask_planes_swap_bytes`: For each group of four source words pointed to by a1, computes an XOR mask against d2 combined with the OR of those words and the previous group's result in d1, then AND-masks that value into four display planes spaced 32768 bytes apart at the address in a0.
- `apply_xor_mask_to_bitplanes_4`: Reads four 16-bit words from a source table pointed to by a1, XORs their combined value with a mask in d2, then AND-masks the result into four bitplane memory regions spaced 32768 bytes apart (pointed to by a0) and OR-merges each individual word with a saved previous-line value from a four-word buffer at a6, writing the updated shifted values back.
- `apply_byte_swap_mask_to_planes`: For each of four word-sized entries read from the source table in a1, computes an XOR mask by OR-ing all four words together and XOR-ing with d2, then ANDs that mask into four bitplane destinations at offsets 0, 32768, 65536 and 98304 bytes from a0.
- `blend_four_bitmask_word_planes`: Reads four words from a source buffer, combines them with XOR against a control word, then applies the result as a bitmask to AND across four interleaved chip memory planes at offsets zero, thirty-two thousand seven hundred sixty-eight, sixty-five thousand five hundred thirty-six, and ninety-eight thousand three hundred four.
- `copy_two_words_from_table`: Reads a global word at chip RAM address a fixed address, uses it as an index scaled by four into a table pointed to by a0, and copies that longword to the buffer in a1.
- `dispatch_background_bitplane_composite`: Reads a frame index from offset four of the structure in a6 and returns if it exceeds eighteen.
- `manage_timed_state_flag`: Reads bit 4 of the word at offset 6 in the structure pointed to by a6 and clears it.
- `clear_tables_and_initialize_state`: Clears two byte tables of lengths 160 and 240 bytes respectively using dbra loops.
- `frag_clr_lea_move_cmp_bcs_rts`: Short code fragment that clears a fixed memory address, then loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a6, then branches if the carry flag is set, then copies 1 to a fixed memory address, then returns.
- `frag_eori_rts`: Short code fragment that exclusive-ors 1 into a fixed memory address, then returns.
- `process_both_character_states`: Calls two setup subroutines, then loads two character structures into a6 and a5.
- `frag_lea_move_sub_rts`: Short code fragment that loads the address of a location in the code into a6, then copies the memory at an offset from a6 to d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a6, then returns.
- `process_character_animation_state`: Processes the current animation state for a character structure pointed to by a6, decrementing frame counters at various offsets (26, 30, 32, 36, 40, 42, 44, 46, 48, 50, 60, 62, 64, 66) and setting the animation state word at offset 4 to values such as 1, 2, 3, 7, 8, 9, or 15 accordingly.
- `set_action_counters_from_flags`: Checks that the word at offset 4 in the structure pointed to by a6 is neither zero nor one, then tests bit 4 of the word at offset 6.
- `dispatch_state_by_input_value`: A large jump-table dispatcher that tests the word at offset 4 in the structure pointed to by a6 against various constants and branches accordingly.
- `adjust_index_by_direction_flag`: Branches on the word at offset 28 in the structure pointed to by a6 being one or two.
- `frag_cmpi_bcs_subq_rts`: Short code fragment that compares the memory at an offset from a6 with 8, then branches if the carry flag is set, then subtracts 8 from the memory at an offset from a6, then returns.
- `frag_cmpi_beq_addi_rts`: Short code fragment that compares the memory at an offset from a6 with 188, then branches if the last result was zero, then adds 8 to the memory at an offset from a6, then returns.
- `frag_subq_tst_bne_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then copies 3 to the memory at an offset from a6, then copies 6 to the memory at an offset from a6, then returns.
- `decrement_timer_and_adjust_scroll`: If the global word at a fixed address is nonzero, it decrements it and calls another routine; on carry-out it clears both a fixed address and a fixed address.
- `frag_lea_move_sub_bcc_clr_cmpi_rts`: Short code fragment that loads the address of a location in the code into a4, then copies the memory at an offset from a4 to d0, then subtracts the memory at an offset from a4 from d0, then branches if the carry flag is clear, then clears d1, then subtracts d0 from d1, then copies d1 to d0, then compares d0 with 28, then returns.
- `check_matchup_transition_conditions`: Checks two guard flags at offsets 62 and 58 of the structure in a5, returning early if either is nonzero; then tests offset 28 and offset 4 of the structure in a6 to potentially set offset 58 of a6 to one.
- `lookup_matchup_and_configure_pair`: Searches a table starting at a fixed address for an entry matching the word at offset 4 in the structure pointed to by a6, stopping on a sentinel value of negative one.
- `frag_ori`: Short code fragment that merges 60 into the condition codes, then merges 0 into the memory at a6 (advancing a6), then merges 70 into d6, then merges 0 into d0, then merges 255 into d0.
- `frag_ori_2`: Short code fragment that merges 99 into the memory just below a3 (moving a3 down), then merges 2 into d1, then merges 3 into d2, then merges 1 into d3, then merges 3 into d2, then merges 3 into d3.
- `iterate_blit_count_with_mode_check`: Tests whether d0 is zero and exits if so.
- `check_mode_and_update_timer`: Compares a6 against a known table address; if it matches, checks two global mode flags at offsets 8354 and 8356 to set a state variable at offset 8312 to zero or two, calling a sound routine with parameter one and another routine with parameter zero or two accordingly.
- `update_round_state_machine`: Manages a state machine for a round or match phase using two data structures loaded via PC-relative addressing.
- `process_state_machine_transitions`: A large dispatch routine that repeatedly calls a helper to test entries in multiple tables indexed by a global counter at a fixed address.
- `advance_scrolling_background_position`: Loads a structure from a PC-relative address and returns if its word at offset 6 is zero.
- `select_round_result_message_text`: Calls four display-refresh subroutines, then tests a global word at offset fffe to select one of several message text addresses.
- `run_bonus_round_sequence`: Loads three compressed graphics files into chip memory, clears counters, then loops through a sequence of 20 steps advancing a frame counter and calling display-update subroutines each iteration, returning when the counter reaches 20.
- `load_sprite_patterns_for_modes`: Loads sprite pattern data for up to four modes by calling a shared decoder routine three times, each time with a different text label string ("MIN", "MAX", "PLAYER 1", "PLAYER 2") and a pointer into a global structure at offsets 326 or 726 bytes respectively.
- `deinterleave_chip_memory_blocks`: Loads a pointer from a global longword at address 462, then loops 3999 times copying four consecutive words from chip RAM at a fixed address into four separate destination regions spaced 4000 bytes apart from the loaded base pointer.
- `setup_double_blit_descriptors`: Clears two global words, then fills a descriptor structure at a fixed address with width 14 and height 171.
- `process_round_transition`: Calls a routine that returns a status byte; if zero, stores it into a global state variable and calls another routine before returning.
- `process_object_event_stream`: Reads bytes sequentially from an event stream pointed to by a table entry indexed through a global pointer.
- `process_object_audio_channels`: Processes multiple objects pointed to by a0, dispatching on type flags at offsets 24, 104, 28, and 36; for each active object it computes an audio period from a word table indexed by offset 8, adjusts a phase accumulator in a loop using that period, writes the result to a per-object output array, and configures Amiga audio DMA registers via helper calls.
- `clear_audio_volume_registers`: Clears four audio volume registers at offsets 0, 16, 32, and 48 from the audio base address by writing zero words, then zeroes four consecutive bytes in a separate global table.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears a fixed memory address (2 times in a row), then returns.
- `shift_bits_and_copy_bytes`: Loops eight times, conditionally copying a byte from one global table to another at an incrementing offset while right-shifting a bitmask in a global variable each iteration, then writes a terminator byte and clears a field at offset 36 of the structure in a0.
- `compute_wrapped_difference`: Compares two byte values from d4 and d5, computes their absolute difference using entries from a word table indexed by each value doubled, stores the result in a global variable, then runs a 12-iteration loop that repeatedly rotates both the difference and an accumulator left, subtracting when the accumulator exceeds a threshold.
- `copy_entry_fields_to_structure`: Reads a byte index from offset 80 of the structure in a0, uses it to select an entry in a global table, and copies six bytes from that entry to offsets 96, 84, 88, 92, 112, and 104 within the structure.
- `load_audio_channel_parameters`: Reads a byte at offset 76 of the structure in a0 to index into a data table, copies length, period, and control bytes from that entry into offsets 116, 120, and 124 of the same structure, stores two word values into tables indexed by d3, then writes a word to AUD0LEN and a longword to AUD0LCH at an offset determined by a global byte.
- `copy_table_word_to_slot`: Reads a word from a global table at an index derived from a record byte and stores it into a global slot, with two identical stores.
- `configure_audio_dma_registers`: Writes four word values from a table to the audio period registers for four channels, constructs a DMA control value by combining a global byte with bits read from DMACONR and writes it twice to DMACON with inverted bits on the second write, then copies four bytes from a global table into the four audio volume registers.
- `frag_clr_rts`: Short code fragment that clears d0, then clears d1, then clears d2, then clears d3, then clears d4, then clears d5, then clears d6, then clears d7, then returns.
- `load_file_entries_in_loop`: Loops nine times using an index in d7, reading a word from a table at each iteration to compute a buffer size, advancing through a descriptor table and a data area by ten bytes per entry.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then copies 23452 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.
- `handle_interrupt_request_bit_five`: Saves all registers, increments a global word counter, then checks whether bit 5 is set in both INTENAR and INTREQR. If that bit is active and a global word at an absolute address is zero, it calls another routine before restoring registers and returning.
- `frag_move_ror_andi_eori_rts`: Short code fragment that copies a fixed memory address to d0, then rotates d0 right by 6, then masks d0 with 3, then exclusive-ors 3 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_movem_lea_addq_move_andi_bne_bsr_j`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies the memory at a0 to d0, then masks d0 with 3, then branches if the last result was not zero, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### Street Fighter (1988)(GO!)[h DJ99].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decode_joystick_button_bits`: Clears d7 to zero, then tests individual bits of the input word in d0 (bits 9, 1, a parity-derived bit, and bit 8) using btst, setting the corresponding bits 3, 0, 2, and 1 in d7 for each set condition.
- `frag_move_rts_3`: Short code fragment that copies 4 to a fixed memory address, then returns.
- `sort_pairs_by_byte_comparison`: Iterates over two parallel arrays of 9-byte and 4-byte entries using nested bounds-checked loops, comparing bytes sequentially up to eight positions; when one entry is found less than another, it swaps the last three bytes of each pair in reverse order.
- `frag_clr_move_cmp_bcs_bne_addq_cmpi_bra`: Short code fragment that clears d0, then copies an indexed entry from a0 to d1, then compares d1 with an indexed entry from a2, then branches if the carry flag is set, then branches if the last result was not zero, then adds 1 to d0, then compares d0 with 8, then branches if the last result was not zero, then jumps to another point in the code.
- `swap_bytes_between_two_buffers`: Swaps bytes between two buffer pairs using two short loops: first exchanges four bytes at indices 2 down to 0 between the buffers pointed to by a1 and a3, then exchanges eight bytes at indices 7 down to 0 between the buffers pointed to by a0 and a2.
- `frag_move_bra_3`: Short code fragment that copies 6 to d1, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 5 to d1, then jumps to another point in the code.
- `replace_space_with_zero_byte`: Selects between two table base addresses depending on whether a global variable is nonzero, then scans seven indexed bytes replacing any that equal 32 with 48, calling another routine when the index reaches 7 and decrementing an outer counter in d0 until it is zero.
- `frag_addq_cmpi_bne_move_rts`: Short code fragment that adds 1 to an indexed entry from a2, then compares an indexed entry from a2 with 33, then branches if the last result was not zero, then copies 49 to an indexed entry from a2, then returns.
- `frag_cmpi_bne_move_subq_bpl_rts`: Short code fragment that compares an indexed entry from a2 with 58, then branches if the last result was not zero, then copies 48 to an indexed entry from a2, then subtracts 1 from d1, then branches if the last result was not negative, then returns.
- `frag_tst_bne_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_add_cmpi_bcc_rts_2`: Short code fragment that adds d0 to the memory at an offset from a0, then compares the memory at an offset from a0 with 58, then branches if the carry flag is clear, then returns.
- `frag_move_subq_moveq_bra_2`: Short code fragment that copies 48 to the memory at an offset from a0, then subtracts 1 from a0, then loads 1 into d0, then jumps to another point in the code.
- `frag_tst_bne_rts_3`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_sub_cmpi_bcs_rts`: Short code fragment that subtracts d0 from the memory at an offset from a0, then compares the memory at an offset from a0 with 48, then branches if the carry flag is set, then returns.
- `frag_move_subq_moveq_bra_3`: Short code fragment that copies 57 to the memory at an offset from a0, then subtracts 1 from a0, then loads 1 into d0, then jumps to another point in the code.
- `frag_lea_addq_andi_bne_moveq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then adds 1 to the memory at a0, then masks the memory at a0 with 15, then branches if the last result was not zero, then loads the address of a location in the code into a0, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `fill_word_table_with_generated_values`: Calls another routine four times per inner iteration to produce word values stored at consecutive offsets within a block, repeating for 19 inner iterations across 199 outer iterations, advancing the destination pointer by 8 bytes each inner pass and by 160 bytes each outer pass.
- `frag_move_lsr_roxl_dbra_exg_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies 15 to d5, then shifts d0 right by d2, then rotates d1 left through the extend flag by d2, then loops back while counting down d5, then exchanges d0 and d1, then returns.
- `frag_lea_movea_move_clr_dbra_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to a0, then copies 1999 to d0, then clears the memory at a0 (advancing a0) (4 times in a row), then loops back while counting down d0, then returns.
- `frag_nop_bsr_rts_2`: Short code fragment that pauses for one no-operation step, then calls another routine (3 times in a row), then returns.
- `frag_move_lea_bsr_adda_dbra_rts_2`: Short code fragment that copies 99 to d7, then loads the address of a fixed memory address into a0, then calls another routine (4 times in a row), then adds 152 to a0, then loops back while counting down d7, then returns.
- `shift_words_through_carry_chain`: Loads a word from the address in a0 into d0, then performs twenty-two consecutive rotate-left-with-extend operations on d0 and successive words at offsets 152 down to 8 and finally the word at the post-incremented a0.
- `copy_words_to_chip_memory_planes`: Loads a destination pointer from a global variable, sets a source pointer to absolute address 78000, then loops 100 times (outer) by 10 times (inner), copying eight words per iteration into four interleaved bitplane destinations at offsets 0, 8000, 16000, and 24000 from the destination base.
- `copy_words_with_plane_offset`: Loads a destination pointer from a global variable and adds 4000 to it, then computes a source address starting at 57D00 adjusted by a value read from a global variable (masked, shifted left by 2).
- `blend_words_into_bitplanes`: Loads a destination pointer from a global variable and computes a source address at 50000 adjusted by a global offset.
- `blend_words_from_fixed_source`: Loads a destination pointer from a global variable and sets the source to absolute address 28000.
- `initialize_display_buffers_and_planes`: Calls a setup routine, then calls two sub-routines with d0 set to 0 and 1 respectively, followed by two calls to fill shifted word quads for planes 0 and 1.
- `frag_lea_move_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_tst_bne_lea_move_bra`: Short code fragment that tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_move_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then copies 255 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_lea_move_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 65280 to d7, then loads the address of a location in the code into a1, then jumps to another point in the code.
- `frag_movea_bsr_adda_2`: Short code fragment that copies a0 to a6, then calls another routine, then copies a6 to a0, then adds 8 to a0.
- `copy_longword_pairs_to_planes_2`: Copies two longwords (8 bytes) per iteration from one of two fixed source addresses (a fixed address or a fixed address, selected by whether d0 is zero) into the destination in a0.
- `copy_longword_octets_to_planes_2`: Copies eight longwords (32 bytes) per iteration from one of three fixed source addresses (a fixed address, a fixed address, or a fixed address, selected by decrementing d0 and testing for negative) into the destination in a0.
- `fill_shifted_word_quads_in_buffer`: Selects one of two destination buffers based on a global flag, then iterates five times over an inner loop of six stride-160 positions writing four 16-bit words per position from shifted values derived from a shift count in d0.
- `store_word_quads_in_loop`: Stores four words from registers d1, d2, d3, and d4 into consecutive positions in the buffer at a0 offset by d6, then advances d6 by 160.
- `mask_and_or_bitplane_words_2`: Iterates an outer loop controlled by d7, applying a bitwise AND of a mask in d1 against words at offsets 0, 32768, 65536, and 98304 from a0, then ORs a value in d2 into the word at offset 32768.
- `mask_and_or_bitplane_words`: Loops eight times applying a bitwise AND of d1 with words at offsets 0, 32768, 65536, and 98304 from a0, then ORs d2 into the word at offset 32768.
- `frag_clr_move_tst_bne_rts`: Short code fragment that clears d4, then copies the memory at a1 (advancing a1) to d4, then tests d4, then branches if the last result was not zero, then returns.
- `merge_masked_word_planes`: Loops over rows of 160-byte stride up to an offset of 1280, masking four words at the destination with a value in d7 and then OR-ing in shifted and masked words from a source table selected by a control byte in d4, toggling the mask between passes and advancing the output pointer when the mask reaches 255.
- `frag_clr_move_tst_bne_rts_2`: Short code fragment that clears d4, then copies the memory at a1 (advancing a1) to d4, then tests d4, then branches if the last result was not zero, then returns.
- `compose_masked_bitmapped_glyphs`: Reads bytes from a source in a1 until a zero terminator, using each byte value to select a glyph table entry.
- `frag_lea_subi_bra`: Short code fragment that loads the address of a fixed memory address into a2, then subtracts 48 from d4, then jumps to another point in the code.
- `merge_masked_word_planes_interleaved`: Processes eight rows per pass with four word destinations spaced 32768 bytes apart, masking each with a value in d7 and OR-ing shifted words from a source table indexed by d5, then advances the destination pointer by 40 bytes per row; after all rows it toggles the mask and reads control bytes to select the next source table or exit.
- `frag_clr_move_tst_bne_rts_3`: Short code fragment that clears d4, then copies the memory at a1 (advancing a1) to d4, then tests d4, then branches if the last result was not zero, then returns.
- `compose_inverted_masked_glyphs`: Reads bytes from a source in a1 until zero, selecting glyph data from one of two tables based on the character code.
- `frag_lea_subi_bra_2`: Short code fragment that loads the address of a fixed memory address into a2, then subtracts 48 from d4, then jumps to another point in the code.
- `compose_masked_bitmapped_planes`: Loops eight times over four source words at the table in a2, building a mask by OR-ing them together and shifting by a computed amount, then ANDs that mask with the destination words at offsets 0, 32768, 65536, and 98304 from a0.
- `frag_clr_move_tst_bne_rts_4`: Short code fragment that clears d4, then copies the memory at a1 (advancing a1) to d4, then tests d4, then branches if the last result was not zero, then returns.
- `apply_mask_without_complement_planes`: Reads bytes from a source in a1 until zero, selecting glyph data from one of two tables based on the character code.
- `frag_lea_subi_bra_3`: Short code fragment that loads the address of a fixed memory address into a2, then subtracts 65 from d4, then jumps to another point in the code.
- `apply_mask_without_complement_logic`: Similar to R1 but skips the mask-complement step: it directly ANDs d7 with four destination words at offsets 0, 32768, 65536, and 98304 from a0, then extracts four source words from a2, shifts by a computed amount, masks with d6, and ORs into the same four planes.
- `frag_move_tst_beq_bsr_movea_adda_bra`: Short code fragment that copies 65280 to d7, then tests the memory at a1, then branches if the last result was zero, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then adds 360 to a0, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `clear_bitplane_memory_region_2`: Clears a large rectangular region of four bitplanes by AND-ing each word with zero.
- `frag_addi_move_eor_rts_2`: Short code fragment that adds 37799 to a fixed memory address, then copies a fixed memory address to d0, then exclusive-ors d0 into a fixed memory address, then copies a fixed memory address to d0, then returns.
- `frag_lea_clr_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then clears a fixed memory address, then calls another routine, then returns.
- `decrement_timer_and_load_frame`: Checks if a global variable equals 3 and another is nonzero; if both conditions hold, it decrements the second counter, masks it to 4 bits, shifts left by 1, looks up a word in a table, and stores it at offset 4 of a structure pointed to by a6.
- `frag_tst_bne_bsr_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls frag_lea_clr_bsr_rts_2, then calls another routine, then jumps to another point in the code.
- `run_timed_animation_sequences`: Calls a setup routine and another sub-routine, then loads three structure pointers into a6 sequentially.
- `frag_move_cmpi_bcs_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 18, then branches if the carry flag is set, then returns.
- `frag_mulu_movea_adda_tst_bne_move_bra`: Short code fragment that multiplies d0 by 8 (unsigned), then copies the memory at a0 to a5, then adds d0 to a5, then tests the memory at a5, then branches if the last result was not zero, then copies 16 to the memory at an offset from a6, then jumps to another point in the code.
- `dispatch_blitter_routine_by_type`: Computes a source address from fields at offsets 0, 2, and 6 of the structure in a5, applying modular arithmetic with divisor 160 and adding 32768.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_pointer_call_routine`: Saves registers d2-d7 and a2-a4 on the stack, then loads a long value from a global pointer table at offset 16064 in chip RAM.
- `frag_move_movem_rte`: Short code fragment that copies 112 to a fixed memory address, then restores saved registers from the stack (2 times in a row), then returns from the exception.
