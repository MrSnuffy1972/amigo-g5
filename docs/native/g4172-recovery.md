# Game 4172 (klappersnake (19xx)(mounty - dahrn)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04172). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (914784 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 101 of 101 named (0 author symbols), 101 of 101 described (27 by rule, 73 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 560 of 560 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3408 of 3410 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 23342 |
| data | 807983 |
| padding | 3 |
| unused | 83456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Klappersnake (19xx)(Mounty - Dahrn).adf:bootblock | 1 | 139 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 154 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3117 | 90 |

## Cases handled

- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: custom-format (non-DOS) disk, 1595 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 151 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 409 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: 25 track-loaded blocks found in recovered runtime segments and classified through them
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 2-678 (bytes 1024-347648) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.50)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 704-760 (bytes 360448-389632) outside the filesystem hold data, not code (opcode density 0.017, entropy 6.33)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 769-779 (bytes 393728-399360) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.34)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 792-801 (bytes 405504-410624) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.32)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 814-1564 (bytes 416768-801280) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.12)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1584-1586 (bytes 811008-812544) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.41)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1604-1604 (bytes 821248-821760) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1606-1630 (bytes 822272-835072) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.96)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1650-1653 (bytes 844800-846848) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.40)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1672-1674 (bytes 856064-857600) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.25)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1694-1718 (bytes 867328-880128) outside the filesystem hold data, not code (opcode density 0.003, entropy 4.19)
- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: blocks 1738-1740 (bytes 889856-891392) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.32)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_graphics_system` (bootblock): Initializes graphics hardware registers, allocates memory for display structures, opens device drivers, and sets up system resources for video output. Kind: trackdisk.device I/O check. Pass path: The routine calls exec_OpenDevice and exec_DoIO with a jumptable-based indirect call, suggesting it's performing a hardware or disk-specific check (likely sync, track, or sector validation) to verify the presence of a legitimate boot medium.

## Functions


### Klappersnake (19xx)(Mounty - Dahrn).adf:bootblock

- `copy_graphics_init`: Allocates memory for graphics initialization data and copies a routine's code into the allocated space, then returns zero.
- `initialize_graphics_system_2`: Allocates memory for graphics structures, sets up display registers including bitplane pointers and modulos, configures copper lists with specific hardware values, and initializes system resources for video rendering.
- `initialize_graphics_system`: Initializes graphics hardware registers, allocates memory for display structures, opens device drivers, and sets up system resources for video output.
- `frag_move_subq_bne_rts`: Short code fragment that copies d0 to the memory at a0 (advancing a0), then subtracts 1 from d1, then branches if the last result was not zero, then returns.
- `copy_character_data`: Copies character bitmap data from a source table to multiple destination locations, advancing the destination pointer by 40 bytes after each copy operation.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d1 to the memory at an offset from a0, then returns.
- `decrement_timers_and_reset_expired`: Increments an 8-bit frame counter at offset 2 of the structure in a1, then loops over four timer bytes starting at offset 44, decrementing each.
- `process_snake_event_queue`: Reads event entries from a word table at offset 32 in the structure pointed to by a1, branching on event type bytes (129, 132, or below 129) and looping back.
- `fetch_and_advance_word_entry`: Reads a 16-bit word from the table at offset 32 of the structure in a1 indexed by d0, increments that entry by 1, then uses the original value to index into a pointer table at offset 8 of the same structure and returns the byte found at that computed address.
- `frag_lea_movea_ext_cmp_bne_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a2, then copies the memory at a2 to a2, then sign-extends d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_menu_input_selection_2`: Loops polling joystick hardware at address 1952 for button presses (C, D, L, M) and directional stick states, then dispatches actions based on a menu selection index stored at offset 411 of the state structure in a5.
- `process_menu_input_selection`: Loops polling joystick hardware at address 1952 for button presses (C, D, L, M) and directional stick states, then dispatches actions based on a menu state byte at offset 395 of the game structure: toggles a value at offset 184 with XOR 3, cycles counters at offsets 265 and 347 modulo 4, or resets fields at offsets 140, 252 and 334 depending on which menu item is selected.
- `reset_game_state_and_initialize_round`: Clears numerous fields in the game state structure pointed to by a5, including resetting counters, clearing sprite entry arrays of 10-byte elements indexed by player indices, and initializing direction and position variables for two players.
- `check_and_trigger_sound_event`: Checks four bytes at offsets 71, 72, 402 and 393 of two structures for specific sentinel values; if conditions are met and a flag at offset 79 is zero, sets that flag to one and calls the audio playback routine with a descriptor pointer from offset 88 of the second structure.
- `initialize_blitter_list_entries_2`: Fills seven 34-byte blitter list entries with zeroed fields, specific control words, source/destination pointers from a pointer chain through the global base in a5, and incrementing screen addresses spaced by 8800 bytes.
- `initialize_blitter_list_entries`: Negates and adjusts a global counter at offset 384 of a5, computes a base address from a pointer chain through a5, then fills seven 34-byte blitter entry structures in three groups (3, 2, and 2) with control words, source pointers, and bitfield values before storing the final write pointer into a global variable at offset 356 of a5 and writing to hardware register at address a fixed address.
- `frag_move_mulu_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then multiplies d0 by 3677 (unsigned), then copies d0 to the memory at an offset from a5, then returns.
- `advance_direction_cycle_counter`: Advances through a word array until it finds the sentinel value 392, then checks the sign of a byte counter at offset 407 in the base structure: if non-negative it calls a routine that rotates a 4-element word array downward and increments the counter, otherwise it calls a routine that moves elements upward; after either call it increments the counter and wraps it to -3 when it reaches 3.
- `frag_subq_move_addq_bne_rts`: Short code fragment that subtracts 1 from d2, then copies the memory at a2 to d1, then adds 4 to a2, then copies the memory at a2 to the memory at an offset from a2, then subtracts 1 from d2, then branches if the last result was not zero, then copies d1 to the memory at a2, then returns.
- `rotate_word_array_downward`: Takes the last word in an array pointed to by a2 with d2 elements, shifts all preceding words one position upward by copying each word from four bytes ahead of it, and places the saved last word at the beginning of the array.
- `update_snake_head_sprite_position`: Advances the active snake segment's frame counter, looks up direction-relative pixel offsets from a table indexed by the current direction, and compares the resulting coordinates against the previous segment entry to follow a path of waypoint records.
- `update_snake_segment_positions`: Computes pixel offsets for two sprite segments from direction and frame counters using lookup tables, stores them with graphic pointers into the entity structure at offsets 24 and 36, then updates the global head position and tail-follow coordinates in the state structure.
- `frag_move_bsr_bra`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a5 (2 times in a row), then calls another routine, then jumps to another point in the code.
- `dispatch_on_state_byte`: Compares a byte at offset 393 of the structure in a5 against values 0 through 3, branching to different code paths for each match.
- `fill_dual_sprite_pair_fields_2`: Computes screen position and blitter control words from game state fields, then populates two adjacent 52-byte blitter entry structures at the pointer stored in a global variable, writing source address, destination coordinates, dimensions, and control registers for each sprite half.
- `fill_dual_sprite_pair_fields`: Loads a pointer from offset 146 of a5, then populates two adjacent 34-byte blitter entry structures at a0 with control words derived from d3 masked and ORed with 10, size values computed as (20 minus d1) doubled, source pointers from a3, and position data from a2 offset by 8864 for the second entry, then stores the advanced pointer into a global variable at offset 356 of a5.
- `fill_dual_blitter_entry_pair`: Fills two adjacent blitter entry structures (38 bytes each) at the pointer stored in a global variable, computing screen source address from scroll offsets, setting control words with color masks and bitplane patterns selected by a mode byte, copying sprite data pointers, and advancing the global pointer by 68 bytes for the next pair.
- `fill_dual_sprite_pair_alt_source`: Loads a pointer from offset 162 of a5 (offset 146 plus 24), fills two adjacent blitter entry structures with fixed size constant 38, zero for certain fields, source pointers from a3 adjusted by subtracting d4, and control words with bit 0 set in d1, then advances the global pointer at offset 356 of a5.
- `fill_dual_blitter_entry_pair_2`: Computes blitter control words from parity flags at offsets 397 and 399 of the a5 structure, an even-alignment mask, and a shift amount from offset 80 of a4.
- `fill_dual_sprite_pair_offset_source`: Loads a pointer from offset 146 of a5, fills two adjacent blitter entry structures with computed size values based on (20 minus d1) doubled, source pointers loaded from a3 and adjusted by adding d4, control words with bit 9 set in d1, and stores the advanced write pointer into a global variable at offset 356 of a5.
- `fill_dual_sprite_pair_shifted_control_2`: Fills two adjacent blitter control structures (38 bytes apart) at the pointer stored at offset 356 of a5, computing source addresses from sprite coordinates and row offsets in the game state.
- `fill_dual_sprite_pair_shifted_control`: Loads a pointer from offset 162 of a5, fills two adjacent blitter entry structures with fixed size constant 38 and zero fields, source pointers from a3 adjusted by d4, and control words where d1 is shifted left by 6 then ORed with 1, before storing the advanced pointer into a global variable at offset 356 of a5.
- `compute_next_segment_position_2`: Reads direction index from offset 70 of the game state; if zero, looks up pixel offsets from a two-byte-per-entry table, applies conditional corrections for values equal to one, scales by eight, multiplies by a speed factor at offset 80, calls a bitmask helper with the head segment's data, and stores the resulting position (pointer plus two word coordinates) into a buffer at offset 48 of the game state.
- `compute_next_segment_position`: Reads direction index from offset 70 of the game state, looks up pixel offsets from a two-byte-per-entry table, scales them by 8 to produce d0 and d1 coordinates, then calls a subroutine with those values and a count of 16.
- `process_snake_segments_and_joystick`: Iterates over an array of 82-byte snake segment structures starting from a pointer, clearing velocity fields at offsets 2 and 6 of each segment, then processes collision detection using direction lookup tables and updates screen coordinates.
- `frag_subq_andi_moveq_sub_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a4, then masks the memory at an offset from a4 with 3, then loads 8 into d0, then subtracts the memory at an offset from a4 from d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_addq_andi_beq_move_rts`: Short code fragment that adds 1 to the memory at an offset from a4, then masks the memory at an offset from a4 with 3, then branches if the last result was zero, then copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `frag_move_rts_2`: Short code fragment that copies 4 to the memory at an offset from a4, then returns.
- `update_bcd_score_timers`: Checks two countdown bytes at offsets 184 and 266 of the structure in a5 against a threshold added from offset 408, calling a subroutine when either exceeds eight.
- `process_snake_turn_and_advance`: Decrements a countdown at offset 80 of the structure in a4, checks game-mode flags via a5, then reads the current direction from offset 81 and dispatches through a jump table to handle turns for directions 0 through 3, validating against the stored heading at offset 75 to prevent reversal.
- `check_snake_turn_and_advance`: Calls another routine that returns a direction code; if the result is nonzero and not 4, subtracts the stored direction at offset 75 of the structure in a4 and checks whether the difference is 1 or -3 (a right turn) or -1 or 3 (a left turn), branching to different handlers for each case.
- `frag_bsr_beq_cmpi_bne_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then compares d0 with 100, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra`: Short code fragment that compares d0 with 101, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_cmpi_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then compares d0 with 104, then branches if the last result was zero, then compares d0 with 105, then branches if the last result was zero, then jumps to another point in the code.
- `check_snake_head_collisions`: Checks two snake heads (tracked by position indices at offsets 56 and 58 of the structure in a4) against stored segment data in a 5-byte-per-entry table pointed to by offset 16, copying collision flags from matched segments.
- `advance_snake_segments_and_check`: Shifts stored direction bytes within the structure in a4, appends a new 5-byte segment (head position, old direction, previous head) to the segment ring buffer at offset 16 of that structure using the count at offset 56, then checks whether the next pending segment from the ring at offset 38 matches the current food position and if so loads its stored direction.
- `compare_positions_and_update_state`: Subtracts bytes at offsets 394 and 395 from the structure in a5 against bytes at offsets 71 and 72 of the structure in a4, checking for equality or a difference of 1.
- `frag_addq_move_ext_divu_swap_tst_bne_su`: Short code fragment that adds 1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d2, then sign-extends d2, then divides d2 by 6 (unsigned), then swaps the halves of d2, then tests d2, then branches if the last result was not zero, then subtracts 6 from the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `frag_tst_bne_move_movea_bsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to a1, then calls another routine, then returns.
- `compute_bitmask_from_coordinates`: Adds 128 to d0 and 44 to d1, shifts d0 right by 1 with carry into d4 as a bitmask base, tests bit 8 of d1 to conditionally set bit 2 in the mask, then adds d2 to d1 and tests bit 8 again to conditionally set bit 1, returning the combined coordinate and mask values in d0 and d1.
- `render_scoreboard_and_player_labels`: Disables interrupts by writing to the interrupt enable register, then draws scoreboard text for two players using string data referenced as "Player 1", "Player 2", "Length" and "Points". It renders player labels, score values via digit-to-nibble conversion, and copies four word-sized values from a lookup table indexed by a byte at offset 410 of the game state into an object structure before re-enabling interrupts.
- `frag_move`: Short code fragment that copies the memory just below a0 (moving a0 down) to d2, then copies the memory just below a0 (moving a0 down) to d0 (2 times in a row), then copies an indexed entry from a1 to d0.
- `frag_bsr_move_clr_lsl_andi_or_rts`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 256 to the memory at an offset from a0, then clears the memory at an offset from a0, then shifts d2 left by 6, then masks d1 with 63, then merges d1 into d2, then copies d2 to the memory at an offset from a0, then returns.
- `initialize_repeated_blitter_entries_loop`: Calls another routine to set up a base pointer, then loops d4 times computing a source address from a table entry scaled by 40 plus an offset derived from d0 shifted right by 3, storing it at offset 84 of the structure in a0 along with control words and size fields, before calling the setup routine again after the loop.
- `initialize_blitter_entry_array`: Loops over a count in d0, resolving two source pointer arrays by dereferencing pointers in a1 and a2 and adding offsets from a3 and a4 respectively, then calls a subroutine to initialize a single blitter entry for each pair.
- `initialize_single_blitter_entry`: Calls another routine to set up a base pointer, then stores pointers from a1 and a2 into offsets 80, 84, and 72 of the structure in a0, sets offset 68 to all-ones, ORs d5 with 2816 for the control word at offset 64, stores d2 at offsets 96 and 102, clears offset 66, and combines d3 with d4 shifted left by 6 into offset 88.
- `initialize_and_configure_object`: Loads two pointer tables from a global structure, calls another routine to obtain an object in a0, sets fields at offsets 100 and 102, then loops calling a sub-routine with source and destination pointers derived from the tables while updating a color or flag field at offset 68 based on return values.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a3 to the memory at an offset from a0, then copies a4 to the memory at an offset from a0, then copies 2544 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then returns.
- `spawn_block_and_init_objects`: Reads two random values via a helper routine to compute grid coordinates, stores them at frame offsets 394-395, then scans a 16-cell region (stride 40 bytes) for an empty slot; if occupied it retries.
- `spawn_coin_block_from_data`: Reads two bytes from a data table indexed by a counter at offset 368 of the frame, increments that counter, then computes a screen position using one byte as an x-coordinate and the other multiplied by 320 as a y-offset into a graphics buffer.
- `check_paired_byte_combinations`: Compares byte values in d0 and d1 against six pairs of bytes stored at offsets 255, 256, 337, 338, 257, 258, 339, and 340 from a global base in a5.
- `populate_sprite_entry_array`: Computes a source address from two byte values at offsets 394 and 395 of a global structure, then selects parameters based on bit 0 of that address.
- `frag_movea_move_bsr_adda_subq_bne_rts`: Short code fragment that copies the memory at an offset from a5 to a1, then copies 24 to the memory at an offset from a5, then calls another routine, then adds 24 to a1, then subtracts 1 from the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `allocate_and_initialize_snake_segments`: Allocates memory via a library call, stores the pointer at offset 20 of the structure in a1, then loops five times calling a sub-routine to initialize each segment: setting fields such as -1 at offset 68, copying the allocation pointer into offsets 72 and 84, storing source data at offset 80, writing small constants at offsets 96-102, clearing offset 66, and setting values 3066 at offset 64 and 1025 at offset 88.
- `allocate_graphics_memory_blocks`: Calls a library function to allocate a block of 24 bytes stored at offset 162, then loops five times allocating 64-byte chunks into consecutive pointers.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_btst_bne_rts`: Short code fragment that copies an address to a0, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `copy_data_and_configure_timer`: Copies 32 bytes from a0 to a buffer pointed to by offset 68 of a global structure, then loops four times clearing words and setting bytes at offsets 32 through 47.
- `frag_movea_clr_move_rts`: Short code fragment that copies an address to a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies an address to a0, then copies 15 to the memory at an offset from a0, then copies 1920 to the memory at an offset from a0, then returns.
- `start_audio_channel_playback`: Writes audio sample length, period, and volume to AUD0LEN, AUD0PER, and AUD0VOL registers from a descriptor in a1.
- `render_digit_nibbles_to_buffer`: Loops over the digits of a 32-bit value in d0, extracting each nibble from right to left by shifting and masking with 15, adding 48 to convert to ASCII, and storing bytes into a buffer pointed to by a0.
- `frag_move_2`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0 (4 times in a row).
- `copy_planar_bitmap_columns`: Reads a character code from a0, subtracts 32 to index into a font or tile table at offset 4 of a global structure, then copies eight bytes from that row at stride 192 into eight output planes at offsets 0, 40, 80, 120, 160, 200, 240, and 280 from a1.
- `allocate_and_build_copper_list`: Allocates 512 bytes via the system library, stores the pointer into a global structure field at offset 24 of the object pointed to by a5+8, then copies 48 longwords from an existing copper list template into the new buffer.
- `write_blitter_command_words`: Constructs two blitter instruction words by shifting d1 left by 8 and OR-ing with constants 85 and 197, writing them along with length, skip, and count values to memory through a2.
- `advance_sprite_animation_frame`: Reads a byte from offset 411 of the structure in a5 as an old index into a lookup table to obtain a new value, stores the incoming d0 byte at that same offset, and looks up d0 again through the same table.
- `wait_vsync_then_blit_rows`: Waits for bit 0 of the Amiga custom vertical start register at offset 5 of the chip memory base to change state, then loops 10 times calling another routine with incrementing row offsets and a fixed column value in d2 that increases by 256 each iteration.
- `update_display_bitmaps_queues`: Loads the bitmap pointer at offset 76 of the global structure and copies it, then checks two conditions; if either fails it returns early.
- `draw_intro_screen_text`: Sets a flag byte at offset 410 of the global structure, clears two longwords at offsets 248 and 330, calls another routine, then draws fourteen lines of text onto the display by repeatedly calling a text-drawing helper with different string pointers, character counts, and position/color word values.
- `invoke_two_render_passes`: Saves d4, masks it to 8 bits, loads a table address into a3, calls another routine, restores d4, shifts it right by 8 and masks again, adds 40 to a1, calls the same routine a second time, then subtracts 40 from a1 before returning.
- `initialize_display_bitmaps_and_text`: Sets bit 6 of the INTENA register to enable interrupts, then calls another routine five times total to set up bitmap structures in a0 with source addresses offset from a base pointer derived from a5+8.
- `copy_bytes_and_render_digits`: Copies 10 bytes from a source buffer in a0 to a destination 200 bytes ahead, then extracts nibbles from the next long word at a0 right-to-left, converts each to an ASCII digit by adding 48, stores them into the destination buffer, and calls another routine with the start of the 16-byte region.
- `render_input_line_with_backspace`: Finds an empty slot among 10 entries of 16 bytes each in a table at offset 12 of the structure in a5 by comparing each entry's field at offset 10 against two threshold values, then shifts existing characters right and fills the new line with spaces.
- `frag_move_clr_cmpi_beq_bsr_rts`: Short code fragment that copies 1 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then compares the memory at an offset from a5 with 2, then branches if the last result was zero, then copies 1 to the memory at an offset from a5, then calls another routine, then returns.
- `process_joystick_input_events`: Reads joystick hardware at address 1952 decimal, polls for button presses (C, D, E, L, M) and directional stick states, then adjusts a scroll offset by increments of 16 pixels horizontally and 400 bytes vertically with boundary clamping.
- `copy_disk_data_to_io_request`: Checks a state word at offset 182 of the structure in a5 for value 2; if true it walks a linked list at offset 200 finding the last entry, then copies 5-byte records from a source table at offset 282 into that entry.
- `initialize_io_request_and_submit`: Submits two preliminary disk I/O requests, then clears a 12-byte I/O request structure at offset 200 of the state in a5, setting bytes 4, 10, and 11 to 1.
- `load_and_display_bitplane_graphics`: Allocates chip memory via an OS library call, loads a planar bitmap from disk in 800-byte chunks across 79 iterations using two I/O routines for wrap-around reads, then waits for vertical blank and compares 32 words of loaded data against existing screen data at offset 42 of a substructure, adjusting nibbles with borrow propagation when the source word is larger.
- `copy_word_data_to_buffer`: Loads a pointer from offset 8 plus 56 of a global structure, adds 64 to it, then copies 32 words from a source at offset 64 of the same structure into that destination.
- `execute_disk_i_o_request`: Calls another routine to get a value, stores it and two scaled values (multiplied by 512) into fields of an I/O request structure at offset 44 of a global variable.
- `submit_two_disk_i_o_requests`: Calls a helper, then stores command code 3 in the IO request pointed to by offset 44 of a global variable, writing d0 into offset 40 and d1 multiplied by 512 into offset 44 and d2 multiplied by 512 into offset 36.
- `frag_bsr_movea_move_clr_jsr_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to a1, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then returns.
- `call_library_vector_162`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `call_library_vector_162_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `render_bitmapped_pattern_overlay`: Loops over five passes reading bytes from a source buffer in a0, subtracting 32 to index into a character table loaded via offset 4 of a global variable.
- `pop_byte_from_first_queue`: Reads the count byte at offset 414 of a global structure; if nonzero, it loads the first data byte at offset 415 into d0, decrements the count, then shifts each subsequent byte down by one position in a loop until the queue is empty.
- `pop_byte_from_second_queue`: Reads the count byte at offset 425 of a global structure; if nonzero, it loads the first data byte at offset 426 into d0, decrements the count, then shifts each subsequent byte down by one position in a loop until the queue is empty.
- `pop_byte_from_third_queue`: Reads the count byte at offset 436 of a global structure; if nonzero, it loads the first data byte at offset 437 into d0, decrements the count, then shifts each subsequent byte down by one position in a loop until the queue is empty.
- `pop_byte_from_fourth_queue`: Reads the count byte at offset 447 of a global structure; if nonzero, it loads the first data byte at offset 448 into d0, decrements the count, then shifts each subsequent byte down by one position in a loop until the queue is empty.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
