# Game 4172 (klappersnake (19xx)(mounty - dahrn)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04172). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (914810 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 101 of 101 named (0 author symbols), 101 of 101 described (27 by rule, 73 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 703 of 703 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3421 of 3421 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 23382 |
| data | 807969 |
| padding | 3 |
| unused | 83456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Klappersnake (19xx)(Mounty - Dahrn).adf:bootblock | 1 | 139 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 154 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3126 | 90 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 0 |

## Cases handled

- klappersnake (19xx)(mounty - dahrn)/Klappersnake (19xx)(Mounty - Dahrn).adf: custom-format (non-DOS) disk, 1595 non-empty blocks: matched against track-loaded segments
- runtime segment an address: 152 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 551 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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
- 1 static segment(s), 10 bytes: code static descent found outside every recovered unit (RECOV_STATIC)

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

- `process_joystick_input_state_2`: Reads a status byte at offset 7 of the structure pointed to by offset 68 in a5, branches on values 0 through 7 to cycle counters at various offsets in the structure (offsets 259, 347, and others), resets multiple fields when the value is 3, and loops back to re-read the status byte after handling each input event.
- `process_joystick_input_state`: Loops reading a status byte at offset 7 of the structure pointed to by offset 68 in a5, branching on values 0 through 7 to cycle counters at offsets 265 and 347 modulo 4, toggle a 16-bit value at offset 182, clear flags at offsets 393, 252 and 334, or call sub-routines via a function pointer.
- `reset_game_state_and_init_level`: Calls a helper routine, then conditionally reads CIA timer values into the game state structure in a5 at offset 348.
- `conditionally_trigger_audio_event`: Checks bytes at offsets 71 and 72 of the structure in a4 against sentinel values (zero, 39, 24) and also tests offset 402 of the structure in a5 for value 69 combined with offset 393 being zero.
- `initialize_sprite_entries`: Initializes sprite entries by writing color and position data into a buffer, using values from global offsets 148, 380, and 376 of the structure in a5.
- `initialize_seven_sprite_entries`: Negates and offsets a global variable at offset 384 of the structure in a5, then computes a base address from a pointer table indexed by a global counter.
- `frag_move_mulu_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then multiplies d0 by 3677 (unsigned), then copies d0 to the memory at an offset from a5, then returns.
- `advance_word_array_direction_timer`: Advances a pointer through a word array until it finds the sentinel value 392, then reads a signed byte counter at offset 407 of the base structure; if non-negative it calls one subroutine with count 4, otherwise it calls a different subroutine with count 4.
- `frag_subq_move_addq_bne_rts`: Short code fragment that subtracts 1 from d2, then copies the memory at a2 to d1, then adds 4 to a2, then copies the memory at a2 to the memory at an offset from a2, then subtracts 1 from d2, then branches if the last result was not zero, then copies d1 to the memory at a2, then returns.
- `rotate_word_array_downward`: Takes a count in d2 and a pointer in a2 to an array of words.
- `update_snake_segments_and_sprites`: Advances the snake by copying the global direction index into the head segment, then for each active segment computes its pixel position from a direction-indexed offset table and a per-segment path array of five-byte entries, following the next direction when reaching a waypoint.
- `update_snake_sprite_and_position`: Computes pixel offsets for two snake segments using direction-indexed lookup tables, stores their pointers and coordinates into sprite descriptor slots at offsets 24 and 36 of the structure in a4, then reads the current movement direction from a path table indexed by the segment counter at offset 56 to update the position bytes at offsets 397-398 of the structure in a5.
- `frag_move_bsr_bra`: Short code fragment that copies the memory at an offset from a4 to the memory at an offset from a5 (2 times in a row), then calls another routine, then jumps to another point in the code.
- `dispatch_on_game_mode_byte`: Compares the byte at offset 401 of the structure in a5 against values 0 through 3 and branches to different code sections for each match.
- `setup_sprite_pair_entry`: Computes screen coordinates from global byte offsets 397, 399, and 400, then writes position, rotation mask, and color data into a sprite structure pointed to by offset 356 of a5.
- `initialize_two_sprite_pair_entries`: Loads a pointer from a global table via offset 146 of a5, masks d3 with 64256 and ORs with 10 to form a flag word stored at offsets 8 and 42.
- `initialize_sprite_pair_with_offset_2`: Computes a screen position from two coordinate bytes at offsets 399 and 400 of the global data in a5, then fills a sprite pair structure (two entries 68 bytes apart) with that position, color control words derived from a flag bit at offset 397 and a mode byte at offset 79 of the structure in a4, and pointer values loaded from an offset table selected by the mode byte.
- `initialize_sprite_pair_with_offset_table`: Loads a pointer from offset 24 of the table reached via global offset 146 in a5.
- `initialize_sprite_pair_with_adjusted_2`: Computes a screen position from grid coordinates, builds bit-plane masks based on parity and direction flags, selects a sprite graphic pointer from a table, and writes two mirrored sprite entries into the display buffer at the current global sprite pointer.
- `initialize_sprite_pair_with_adjusted`: Loads a base pointer from the table at global offset 146 in a5.
- `init_sprite_pair_with_shifted_flags`: Computes screen position from level data and player state, selects a sprite graphic table based on game mode at offset 79 of the config structure, then fills two mirrored sprite-pair structs (at offset 356 in a5) with position, graphics pointer, color flags, and control words before advancing the struct pointer by 68 bytes.
- `initialize_sprite_pair_with_shifted_flags`: Loads a pointer from offset 24 of the table at global offset 146 in a5.
- `compute_sprite_position_offset_2`: Reads direction bytes at offsets 73, 74, 77 and 80 of the sprite structure in a4, indexes a lookup table to compute an X and Y pixel offset with sub-offset corrections and scaling by the value at offset 80, then calls a helper routine and stores the resulting pointer and two word offsets into the sprite structure at offset 48.
- `compute_sprite_position_offset`: Reads direction bytes at offsets 70, 73, 74 and 80 of the sprite structure in a4, indexes a lookup table to compute an X and Y pixel offset (scaled by 8), calls a helper with count 16, then writes a pointer from offset 12 plus two word offsets into the buffer at offset 48.
- `update_sprite_and_check_joystick`: Iterates through an array of 82-byte sprite entries pointed to by a4, clearing velocity fields at offsets 2 and 6 within each entry's sub-structure, incrementing a frame counter at offset 79 until it reaches 5, then setting a flag at offset 68 and advancing the pointer by 82 bytes.
- `frag_subq_andi_moveq_sub_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a4, then masks the memory at an offset from a4 with 3, then loads 8 into d0, then subtracts the memory at an offset from a4 from d0, then copies d0 to the memory at an offset from a4, then returns.
- `frag_addq_andi_beq_move_rts`: Short code fragment that adds 1 to the memory at an offset from a4, then masks the memory at an offset from a4 with 3, then branches if the last result was zero, then copies the memory at an offset from a4 to the memory at an offset from a4, then returns.
- `frag_move_rts_2`: Short code fragment that copies 4 to the memory at an offset from a4, then returns.
- `update_bcd_score_timers`: Checks two snake structures (at offsets 184 and 266 of the global data area) for an expired timer by adding a speed value at offset 408 to each timer byte and comparing against 8, calling another routine when either expires.
- `process_snake_turn_and_move`: Decrements a timer at offset 80 of the snake structure in a4, checks game-state flags via a5, then reads joystick or keyboard input to determine a turning direction.
- `process_snake_input_movement`: Calls a routine to read input; if the result is nonzero and not 4, subtracts the current direction stored at offset 75 of the structure in a4 and branches based on whether the difference indicates a turn or reversal.
- `frag_bsr_beq_cmpi_bne_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then compares d0 with 100, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_bsr_bra`: Short code fragment that compares d0 with 101, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_beq_cmpi_bra`: Short code fragment that calls another routine, then branches if the last result was zero, then compares d0 with 104, then branches if the last result was zero, then compares d0 with 105, then branches if the last result was zero, then jumps to another point in the code.
- `check_snake_head_collisions`: Checks two snake heads against their respective target positions in a 5-byte-per-entry segment table; on a match, copies direction data from the matched entry and increments the head counter.
- `advance_snake_segments_and_move_head`: Shifts the snake body by copying each segment's coordinates into the next slot using 5-byte entries indexed by counters at offsets 56 and 58 of the a4 structure, then moves the head position by direction-table deltas looked up from byte values at offsets 77 and 75.
- `check_collision_and_add_bcd_scores`: Subtracts coordinate bytes at offsets 394 and 395 of a5 from bytes at offsets 71 and 72 of a4, checking if the difference is 0 or 1 for both axes.
- `frag_addq_move_ext_divu_swap_tst_bne_su`: Short code fragment that adds 1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d2, then sign-extends d2, then divides d2 by 6 (unsigned), then swaps the halves of d2, then tests d2, then branches if the last result was not zero, then subtracts 6 from the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `frag_tst_bne_move_movea_bsr_rts`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to a1, then calls another routine, then returns.
- `compute_collision_bit_flags`: Adds 128 to d0 and 44 to d1, then builds a 16-bit value in d3 by shifting d0 right by 1 and combining with the low byte of d1 shifted left by 8.
- `initialize_display_and_sprites`: Writes 64 to the INTENA register at a fixed address to enable interrupts.
- `frag_move`: Short code fragment that copies the memory just below a0 (moving a0 down) to d2, then copies the memory just below a0 (moving a0 down) to d0 (2 times in a row), then copies an indexed entry from a1 to d0.
- `frag_bsr_move_clr_lsl_andi_or_rts`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 256 to the memory at an offset from a0, then clears the memory at an offset from a0, then shifts d2 left by 6, then masks d1 with 63, then merges d1 into d2, then copies d2 to the memory at an offset from a0, then returns.
- `initialize_sprite_entries_in_loop`: Calls another routine to set up a base pointer, then loops d4 times.
- `initialize_sprite_entry_array`: Loops d0 times, each iteration computing two source addresses by dereferencing pointers in a1 and a2 and adding offsets from a3 and a4 respectively, then calls a subroutine to initialize a sprite entry using those computed pointers.
- `initialize_single_sprite_entry`: Calls another routine to set up a base pointer in a0, then stores a1 at offset 80 and a2 at offsets 84 and 72.
- `initialize_sprite_pair_with_nested_loops`: Loads pointers from global offsets in a5, calls another routine to set up a0, then stores constants 2 and 38 at offsets 100 and 102.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a3 to the memory at an offset from a0, then copies a4 to the memory at an offset from a0, then copies 2544 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then returns.
- `spawn_and_place_sprite_block`: Generates random coordinates via two sub-calls, validates them against a tile occupancy map and four adjacent positions, stores the result in a coordinate buffer at offset 360, then writes sprite entries into the display structure at offset 356 with alternating bit-0 parity for direction-dependent placement.
- `read_pair_and_spawn_sprites`: Reads two bytes from a data table indexed by a word counter at offset 368, stores them as local coordinates, increments the counter, then computes a screen position using one byte as an x-offset and the other multiplied by 320 as a y-offset into a graphics plane pointer.
- `compare_pairs_of_bytes`: Compares byte values at offsets 255, 256, 337, and 338 from a5 against d0 and d1, branching to the return if any match.
- `initialize_sprite_entries_in_loop_2`: Computes a source address from two byte values at offsets 394 and 395 of a5, then loops five times writing width, height, position, color, and mask fields into consecutive 34-byte structures starting at the pointer stored at offset 356 of a5.
- `frag_movea_move_bsr_adda_subq_bne_rts`: Short code fragment that copies the memory at an offset from a5 to a1, then copies 24 to the memory at an offset from a5, then calls another routine, then adds 24 to a1, then subtracts 1 from the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `initialize_snake_segments`: Calls an allocation routine five times via a helper subroutine, initializing each returned segment structure with a position pointer, speed values of two at offsets 96, 100, and 102, a direction word of 3066 at offset 64, a flags word of 1025 at offset 88, clearing the word at offset 66, and setting offset 68 to minus one.
- `allocate_graphics_memory_blocks`: Calls the library function at offset -198 from a6 to allocate five chunks of 64 bytes each, storing the base pointer at offset 162 of a5.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `frag_movea_btst_bne_rts`: Short code fragment that copies an address to a0, then tests bit 6 of the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `copy_bytes_and_configure_timer`: Copies 32 bytes from a0 to the buffer pointed to by offset 68 of a5 in a loop.
- `frag_movea_clr_move_rts`: Short code fragment that copies an address to a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies an address to a0, then copies 15 to the memory at an offset from a0, then copies 1920 to the memory at an offset from a0, then returns.
- `start_audio_playback_channel`: Writes audio parameters from the structure in a1 to the custom AUD0LCH, AUD0LEN, AUD0PER, and AUD0VOL registers.
- `convert_nibbles_to_ascii_digits`: Extracts four-bit nibbles from a 32-bit value in d0 by shifting right, converts each nonzero nibble to an ASCII character by adding 48, and stores the resulting bytes into a buffer pointed to by a0.
- `frag_move_2`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0 (4 times in a row).
- `expand_character_data_rows`: Loops d1 times, reading a byte from a0, subtracting 32, using it as an index into the table at offset 4 of a5 with stride 192.
- `allocate_and_copy_copper_list`: Allocates a block of memory by calling the system library, stores the returned pointer into a global variable at offset 24 of the structure pointed to by a5+8, then copies 48 longwords from the old copper list into the new allocation in a loop.
- `write_coprocessor_command_words`: Writes two command sequences through a2: the first combines d1 shifted left 8 with 85, then 65534, 384, and d2; the second combines the high byte of d1 with 197, then 65534 and a long constant.
- `compare_and_adjust_copper_values`: Reads a byte from offset 411 of the structure in a5, looks up two values from a table indexed by that byte and by d0, stores d0 into offset 411, then loads the copper list pointer from offset 24 of the structure at a5+8, adds 192 to it, and calls another routine with that address.
- `wait_vposr_bit_set`: Waits for bit 0 of the vertical beam position register at offset 4 in the custom chip registers to clear, then waits for it to set again, synchronizing to a new frame.
- `update_display_and_sprites`: Calls a wait routine, then loads the pointer at offset 76 of the structure in a5 into a0 and calls a display-update routine on it.
- `render_level_objects_and_check_input`: Sets a flag at offset 410 of the structure in a5, clears counters at offsets 248 and 330, then draws fourteen groups of pixel-block rows from embedded data tables using three different color palettes (selected by values 5122, 7436, 3590, 5895) via a shared block-rendering subroutine.
- `render_two_pixel_block_rows`: Masks d4 to its low byte and calls another routine to render a pixel block from the source in a0 using a palette table loaded at address 8800 into a3.
- `initialize_display_bitmaps_and_sprites`: Sets bit 6 of the INTENA register at address a fixed address to enable interrupts, then calls another routine six times total (once for the main bitmap and five in a loop) to set up display structures, storing a bitmap pointer at offset 84, dimensions at offsets 64 and 66, and other parameters at offsets 88 and 102 of the structure in a0.
- `copy_bytes_then_convert_nibbles`: Copies ten bytes from the buffer in a0 to a destination 200 bytes ahead of a0.
- `process_keyboard_input_line`: Scans up to ten 16-byte records starting at offset 12 of the structure in a5 for one whose field at offset 10 falls between two threshold values, then shifts and pads a 10-character display buffer with spaces.
- `frag_move_clr_cmpi_beq_bsr_rts`: Short code fragment that copies 1 to the memory at an offset from a5, then clears the memory at an offset from a5 (2 times in a row), then compares the memory at an offset from a5 with 2, then branches if the last result was zero, then copies 1 to the memory at an offset from a5, then calls another routine, then returns.
- `process_disk_command_response`: Checks whether the game state at offset 16 of the structure in a5 equals one, then loops reading disk sectors via blitter operations into a screen buffer and processing command bytes from a response buffer at offset 200.
- `copy_disk_data_to_buffer`: Checks a mode word at offset 182 of the structure in a5; if it equals 2, walks a linked list of five-byte records starting from the pointer at offset 200 and copies each record's five bytes from a source table at offset 282.
- `initialize_disk_buffer_records`: Calls two disk I/O helpers to read and write sectors using the address at offset 12 of a5.
- `load_and_scroll_level_data`: Allocates a 512-byte buffer, reads a disk file into it in chunks via Exec ReadIORequest, then enters a vertical-blank-synchronized loop that compares 32 word values from the loaded data against a table at offset 66 of a sub-structure and adjusts each entry by powers of two when the source value is greater.
- `copy_word_array_to_buffer`: Computes a destination address from offset 8 of a5 plus 80 plus 64, then loops 32 times copying words from the buffer at offset 64 of a5 (skipping the first word) into consecutive 4-byte-spaced slots in the destination.
- `issue_disk_read_command`: Calls a helper routine, sets the command field at offset 28 of the I/O request at offset 44 of a5 to 2, stores address and size fields computed from d0, d1, and d2 (multiplied by 512), then calls DoIO via the executive library.
- `issue_disk_write_then_read`: Calls a helper, sets command 3 at offset 28 of the I/O request at offset 44 of a5 with address and size fields from d0, d1, d2 scaled by 512, calls DoIO, then changes command to 4 and calls DoIO again.
- `frag_bsr_movea_move_clr_jsr_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a5 to a1, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then returns.
- `call_library_vector_162`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `call_library_vector_162_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `apply_bitmask_to_pixel_block`: Loops five times over a pixel block grid, reading a byte from the source in a0 and subtracting 32 to index into a palette table loaded via a5.
- `pop_first_byte_from_queue_a`: Reads the count byte at offset 414 of the structure in a5; if zero it returns with d0 cleared.
- `pop_first_byte_from_queue_b`: Reads the count byte at offset 425 of the structure in a5; if zero it returns with d0 cleared.
- `pop_first_byte_from_queue_c`: Reads the count byte at offset 436 of the structure in a5; if zero it returns with d0 cleared.
- `pop_first_byte_from_queue_d`: Reads the count byte at offset 447 of the structure in a5; if zero it returns with d0 cleared.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
