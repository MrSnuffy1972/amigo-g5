# Game 2987 (Bubble Dizzy): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02987). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 49 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 283 of 283 named (0 author symbols), 283 of 283 described (96 by rule, 174 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 179 of 179 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 186580 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5680 of 5680 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 602 |
| data | 283986 |
| padding | 5716 |
| unused | 610816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Bubble Dizzy.adf:VC | 1 | 182 | 3 |
| Bubble Dizzy.adf:GAMECODE#unpacked | 1 | 5169 | 256 |
| Bubble Dizzy.adf:bootblock | 1 | 29 | 2 |
| logged disk load from Bubble Dizzy.adf boot-block load | 1 | 0 | 0 |
| logged disk load from Bubble Dizzy.adf boot-block load | 1 | 300 | 22 |
| Bubble Dizzy.adf:VC#unpacked | 1 | 0 | 0 |
| Bubble Dizzy.adf:SPRITES.RAW#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Bubble Dizzy/Bubble Dizzy.adf:MAP2: IMP: File Imploder-packed, unpacked with ancient (1878 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:PANEL.RAW: IMP: File Imploder-packed, unpacked with ancient (3748 -> 6432 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP3: IMP: File Imploder-packed, unpacked with ancient (1932 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP4: IMP: File Imploder-packed, unpacked with ancient (2228 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP5: IMP: File Imploder-packed, unpacked with ancient (2160 -> 5120 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP1: IMP: File Imploder-packed, unpacked with ancient (9334 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FIN.PIC: IMP: File Imploder-packed, unpacked with ancient (10168 -> 30752 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP2: IMP: File Imploder-packed, unpacked with ancient (7776 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:OXYGEN.RAW: IMP: File Imploder-packed, unpacked with ancient (558 -> 1440 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP3: IMP: File Imploder-packed, unpacked with ancient (11474 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP4: IMP: File Imploder-packed, unpacked with ancient (10260 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FONT2.RAW: IMP: File Imploder-packed, unpacked with ancient (1492 -> 2560 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:HEIGHTMAP5: IMP: File Imploder-packed, unpacked with ancient (11820 -> 81920 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:TITLEPIC.RAW: IMP: File Imploder-packed, unpacked with ancient (25066 -> 51264 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:BUBBLES.RAW: IMP: File Imploder-packed, unpacked with ancient (348 -> 1024 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:TITLE.RAW: IMP: File Imploder-packed, unpacked with ancient (7840 -> 30752 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:BLOCKS.RAW: IMP: File Imploder-packed, unpacked with ancient (31340 -> 64032 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FONT3.RAW: IMP: File Imploder-packed, unpacked with ancient (1368 -> 2560 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:FONT1.RAW: IMP: File Imploder-packed, unpacked with ancient (426 -> 640 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:SPRITES.RAW: IMP: File Imploder-packed, unpacked with ancient (48706 -> 153664 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:BDM: IMP: File Imploder-packed, unpacked with ancient (28066 -> 55324 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:GAMECODE: Imploder Data (xfd)-packed, unpacked with ancient (19218 -> 36476 bytes)
- Bubble Dizzy/Bubble Dizzy.adf:MAP1: IMP: File Imploder-packed, unpacked with ancient (1626 -> 5120 bytes)
- reference crashes at an address (HLE illegal instruction an address at an address: through vector 0, as before (vector 4 is 0 again)): 31 executed addresses of the slide through empty memory after it (an address) are not game code and are excluded from proof 4
- Bubble Dizzy/Bubble Dizzy.adf: the boot block reads 22528 bytes from disk offset 878592 to an address (found statically); recovered as a unit
- Bubble Dizzy/Bubble Dizzy.adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Bubble Dizzy/Bubble Dizzy.adf:VC: crunched executable unpacked with ancient scan (IMP: File Imploder, 17514 -> 32916 bytes), 11 of 11 windows confirmed in reference RAM, loaded at an address: recovered as u5
- Bubble Dizzy/Bubble Dizzy.adf:SPRITES.RAW#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- Bubble Dizzy/Bubble Dizzy.adf: 2 logged loads cover 0 bytes of the image
- Bubble Dizzy/Bubble Dizzy.adf:VC: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data
- 2 never-loaded region(s), 186580 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Bubble Dizzy.adf:VC

- `reset_and_jump_to_boot`: Ors zero into d2 as a no-op, sets the stack pointer to chip RAM address an address, loads the address of a vector table entry at pc-relative offset 20 into a0, stores it at absolute address 128, and executes a trap instruction.
- `init_chip_and_copy_boot_block`: Sets the stack pointer to chip RAM top, disables all DMA channels and interrupts by writing 32767 to DMACON, INTENA, and INTREQ, clears COLOR00, raises the processor priority to supervisor level 7, calls a helper routine with two data pointers, then copies 256 bytes from a global buffer to a destination loaded from a pointer table entry before executing a trap instruction 2.
- `decompress_imp_compressed_chunk`: Checks for an 'IMP!' magic header at the source pointer in a0, then decompresses a chunk by copying literal bytes backward from the source into the destination buffer pointed to by a1.

### Bubble Dizzy.adf:GAMECODE#unpacked

- `program_entry_initialization`: Calls initialization routines for memory, display lists, fonts, panels, tiles, and sprites, then loads a file via trap 3.
- `handle_vbl_disk_interrupts`: On bit 4 of the interrupt request register, acknowledges it and branches elsewhere; on bit 5, saves all registers, calls a sub-routine, optionally clears a global flag and adjusts a counter via a pointer in a loaded table address, then calls further sub-routines based on two global word flags, increments a frame counter at offset 318, restores registers, acknowledges the interrupt, and returns from exception.
- `frag_movem_jsr_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_clr_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies 136 to a fixed memory address, then copies 32776 to the memory at an offset from a6, then copies 1 to a fixed memory address, then clears a fixed memory address (3 times in a row), then returns.
- `handle_keyboard_interrupt`: Saves all registers, checks CIA-A interrupt control register bit 3 for a keyboard interrupt, reads the serial data register, and sets the control register to decimal 87 to initiate a read.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of a fixed memory address into a1, then clears the memory at a0 (advancing a0), then compares a0 with a1, then branches if the last result was not zero, then returns.
- `build_display_list_at_chip_address`: Writes a sequence of long-word and word values starting at chip RAM address decimal 21072 to construct a display processor command list, calling a helper routine three times with different parameters to fill word tables for coprocessor instructions.
- `build_second_display_list_block`: Writes display processor commands starting at chip RAM address decimal 21492, beginning by calling a helper to emit 31 filler entries.
- `build_third_display_list_block`: Writes display processor commands starting at chip RAM address decimal 21492, first calling a helper to emit 31 filler entries.
- `fill_words_with_increments`: Writes a running sequence of word values into a table, four words per iteration: a counter, the high half of a 32-bit value, the counter plus two, and the low half of that value.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies d1 to the memory at a0 (advancing a0), then copies d0 to the memory at a0 (advancing a0), then adds 2 to d1, then loops back while counting down d7, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 21072 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then copies 34272 to the memory at an offset from a6, then returns.
- `copy_memory_block_backwards`: Saves registers d0 through d3 and a0 through a1, copies d0 into a0 and d1 into a1 as source and destination pointers.
- `frag_move_subq_bne_movem_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 2 from d2, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `advance_lcg_and_scale`: Advances a 32-bit global linear congruential generator state by doubling it in a loop and XOR-ing with a constant when the high bit was set, then multiplies the result by the input word from d0 and returns the high 16 bits.
- `validate_chip_memory_regions`: Loads chip RAM address decimal an address into a0 and calls another routine; if it returns zero in d0, loads address decimal an address and calls the same routine again; if that also returns zero, loads address decimal an address and calls it a third time.
- `validate_chip_memory_block`: Clears a global longword, then checks whether the longword at the address in a0 equals the constant decimal an address; if not, it writes that constant there and re-checks both locations, returning zero via a global pointer copy on mismatch.
- `search_table_for_matching_string`: Saves registers d2-d7 and a0-a6 on the stack, loads a pointer from global offset 294 into a2, reads a word count from it, then loops comparing bytes from the string in a0 against successive entries pointed to by offsets within the table.
- `test_bit_and_copy_block`: Loads a long from offset 24 of the structure in a2, advances the pointer by 4, tests bit 0 of the loaded value, and if set increments it before calling a backward memory copy routine with pointers from d0 and a1.
- `wait_for_disk_and_clear_color`: Executes a supervisor call trap, tests d0 for zero and branches if so, clears the COLOR00 hardware register, writes 3840 to it, then tests bit 6 of CIAA_PRA and loops back if set or falls through otherwise.
- `traverse_linked_list_and_copy_byte`: Saves registers d2 through d7 and a0 through a6, loads a global pointer into a3, reads a 16-bit count from offset 0, then walks forward through linked nodes by following the pointer at offset 28 for count minus 1 steps.
- `copy_bytes_into_display_list`: Takes a byte count in d1 and a source pointer in a1, writes the count and a computed address into a structure at offset 24 from a3, then loops copying bytes from the source to the destination pointer while advancing both.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `validate_chunk_fourcc_tag`: Pushes a1 onto the stack, executes trap 2 to obtain a pointer into a0, then pops a0 back.
- `frag_move_bra`: Short code fragment that copies an address to the memory at a0, then jumps to another point in the code.
- `frag_lea_move_moveq_rol_addq_andi_dbra`: Short code fragment that loads the address of a location in the code into a0, then copies 177 to d7, then loads 0 into d1, then loads 0 into d0, then copies the memory at a0 to d0, then rotates d0 left by d1, then copies d0 to the memory at a0 (advancing a0), then adds 1 to d1, then masks d1 with 7, then loops back while counting down d7.
- `frag_move_lea_moveq_addi_dbra_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then loads the address of a fixed memory address into a0, then loads 0 into d0, then copies 191 to d1, then copies d0 to the memory at a0 (advancing a0), then adds 168 to d0, then loops back while counting down d1, then returns.
- `swap_display_list_pointers_conditionally`: Tests a global word at offset 318 and branches back to itself if zero.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then copies 8063 to d0, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `reset_custom_registers_and_sprites`: Loads the custom chip base into a6, clears color register 0 at offset 384, sets both DMA control registers at offsets 150 and 154 to decimal 32767 enabling all DMA and interrupts.
- `poll_joystick_fire_buttons`: Checks a global flag for value 39; if set, clears it and toggles another word variable, then reads CIAA_PRA to check bit 7 (fire button) and sets a direction-change flag accordingly.
- `scale_and_pack_nibbles`: Loops over a count in d7, reading a 16-bit word from the source table in a0 each iteration.
- `clamp_wrapping_counter_value`: Checks a flag byte at a global address; if nonzero, reads a signed delta from another global byte and adds it to a 16-bit counter at a third global address.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `scale_and_pack_nibble_tables`: Checks two global flags; when both are zero it loads a source table address, a destination pointer from a global, a count of 15, and a scale factor from another global, then calls a nibble-packing routine.
- `frag_lea_moveq_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 31 into d7, then copies a fixed memory address to d0, then calls another routine, then returns.
- `load_and_distribute_chip_data`: Loads a file into chip memory at address a fixed address via a trap #3 call, then copies 175 longwords from that buffer into two destination areas (one cleared first) and finally copies 16 words to a third area in fast RAM. The source data is referenced as OXYGEN.RAW.
- `initialize_display_and_clear_state`: Loops 175 times writing the value 8184 followed by a zero word into two chip RAM areas at addresses 5312 and 6024 respectively, then calls another routine twice with parameters from global offsets, clears several global words to zero, stores 164 into two of them, and calls a final routine before returning.
- `encode_four_byte_tile_record`: Writes four bytes to the buffer in a1: a low byte from d2, a byte derived from d1 shifted right by 1, a second coordinate byte from d2 plus d3, and a flags byte built by testing whether each value exceeds 255 or whether d1 is odd, then OR-ing bit 7.
- `run_scene_dispatch_loop`: Calls a setup routine, writes a constant into the structure at a6 plus 128, clears several global words, then enters a loop that reads a scene index from a global word, looks up a function pointer in a PC-relative table indexed by that value times four, and calls it.
- `check_scene_ready_flag`: Checks four bytes at offsets 96, 97, 100, and 101 of a structure pointed to by a global pointer; returns one if all are nonzero, otherwise zero.
- `map_character_to_sprite_offset`: Compares a global byte at offset 144 against the ASCII values for characters P through T (decimal 80 to 84) and selects a corresponding word value (0, 13, 91, 109, or 96).
- `draw_tiled_sprite_grid`: Calls a setup routine with a data table and a global index, then draws two horizontal lines at y-position 170 using the same index.
- `load_scene_data_and_advance_counter`: Checks a global flag at offset 492; if zero it copies 16 words from one chip RAM area to another, calls several sub-routines to build display data and load raw files, sets the flag to one, then waits until a counter at offset 318 exceeds one.
- `initialize_struct_fields_defaults`: Writes default values into fields of the structure pointed to by a6: sets offset 64 to 256, fills offset 68 with all-ones, clears offset 66, sets offset 102 to 2, copies a global word to offset 84, and stores the constant 49172 at offset 88.
- `process_chunk_list_entries`: Loops through a data structure starting at a PC-relative address, checking each entry's first longword against an end marker.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_level_data_and_counters`: Checks two global flags; when both are clear it sets the first flag, calls a display-list builder, copies a block of data using a helper routine with a size word, then copies 16 longwords from chip RAM address decimal an address to decimal an address in a loop.
- `frag_move_clr_lea_dbra_rts`: Short code fragment that copies a0 to a fixed memory address, then clears a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then copies 351 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_addq_andi_bne_bsr_move_movea_add_r`: Short code fragment that adds 2 to a fixed memory address, then masks a fixed memory address with 7, then branches if the last result was not zero, then calls another routine, then copies a fixed memory address to d1, then copies a fixed memory address to a0, then masks d1 with 7, then adds d1 to d1, then copies a location in the code to the memory at an offset from a0, then returns.
- `advance_animation_frame_index`: Loads a global pointer into a0 and adds a global word offset from address decimal 340 to it, then reads a byte through that combined address.
- `gather_bytes_from_strided_table`: Uses d0 as an index into a source table at a fixed address, reading bytes at offsets 0, 80, 160, 240, 320, 400, 480, and 560 (stride of 80) and writing each to consecutive byte positions in a destination area starting at another fixed address.
- `copy_strided_byte_blocks`: Loops 8 times copying 40 bytes per iteration from a source region offset by 1 byte within a block at a fixed address to a destination block at the same base address.
- `advance_sprite_animation_counters`: Tests two global words at offsets 326 and 378; if both are nonzero it calls a sub-routine to encode sprite rows, then increments three separate global bytes at offsets 376, 372, and 374 by one, two, and three respectively, each masked with 255 to wrap within a byte.
- `load_raw_files_and_scatter_data`: Loads a file named BUBBLES.RAW into chip RAM at address 22004 via a trap 3 call, stores a constant longword into a global variable, then three times calls a scatter routine to distribute word records from successive chip RAM source addresses into two destination arrays, followed by a processing routine for each block.
- `scatter_word_records_to_two_arrays`: Nested loop: the outer loop runs 32 times and the inner loop 15 times.
- `generate_random_color_palette_entries`: Loops 16 times, each iteration calling a pseudorandom number generator with seed 120 and complementing a register to track whether the result was zero.
- `encode_sprite_rows_from_tables`: Loads a pointer from a global offset into a0, then three times calls a sub-routine to copy word data from fixed chip RAM source addresses using coordinates stored at global offsets 372, 374, and 376; afterwards it calls another sub-routine three times with pc-relative table pointers, destination chip RAM addresses, and the same coordinate values to encode sprite row data.
- `encode_sprite_row_data_into_buffer`: Computes source and destination pointers from a coordinate in d2, then loops 16 times reading a word from the source table.
- `encode_four_byte_sprite_record`: Writes four bytes to the buffer in a1: a low byte from d2, a byte from d1 shifted right by 1, a second coordinate byte equal to d2 plus 15, and a flags byte starting at 128 with bits added for overflow conditions on each value and for an odd d1.
- `frag_andi_lsl_add_moveq_move_bsr_rts`: Short code fragment that masks d1 with 65520, then shifts d1 left by 2, then adds d1 to d0, then loads 1 into d6, then copies 2056 to d5, then calls another routine, then returns.
- `check_four_flags_set_action`: Counts how many of four byte flags at offsets 18, 32, 33, and 21 within the structure pointed to by a0 are nonzero; if all four are set, it writes a longword value into a global variable and sets another global word to 1.
- `check_four_flags_set_action_2`: Counts how many of four byte flags at offsets 37, 32, 19, and 34 within the structure pointed to by a0 are nonzero; if all four are set, it writes a different longword value into the same global variable and clears another global word to 0.
- `initialize_blitter_registers`: Sets multiple fields in the structure at a6 including blitter control registers at offsets 40 through 58, writing constants such as a mask value of -1, dimension words, and source pointers; then tests bit 6 of the byte at offset 2 of that structure and returns.
- `load_font_raw_files`: Calls trap 3 three times in sequence to load three font files (FONT1.RAW, FONT2.RAW, FONT3.RAW), each time passing a filename string in a0 and a destination buffer address in a1.
- `load_panel_raw_and_init_layout`: Loads a file named PANEL.RAW into chip RAM at address 29116 via a trap 3 call with the filename pointer in a0 and destination in a1, then calls another routine to initialize the text display layout before returning.
- `load_and_unpack_block_tiles`: Calls trap 3 to load BLOCKS.RAW into a chip-memory buffer, then unpacks it by copying words from four interleaved positions (offsets 0, 40, 80, 120) across a grid of 20 columns and 24 rows into a contiguous destination at an absolute address; finally copies 16 additional words from a separate source table to the end of that destination.
- `build_tile_pointer_tables`: Loops 500 times, storing the same base address into two parallel pointer tables in chip memory and incrementing the source address by 128 bytes each iteration, building arrays of tile row pointers at 128-byte intervals.
- `load_single_raw_file`: Calls trap 3 once to load a single file, passing a filename string in a0 and a destination buffer address in a1, then returns.
- `build_display_list_from_tile_table`: Reads a global tile index, computes a row offset into a tile data table at a fixed address and looks up two color values from a lookup table.
- `copy_sprites_from_source_table`: Iterates through a table of entries, each with a destination offset, source index, and counter; copies a 4-byte word from the source table at 28868 to the destination table at 26868 when the counter decrements below zero, resetting the counter otherwise.
- `load_heightmap_file`: Calls trap 3 once to load the HEIGHTMAP file, passing a filename string in a0 and a destination buffer address in a1, then returns.
- `load_sprite_tile_descriptors`: Loads a file via trap 3 using a filename pointer and a buffer address, then sets up four register pointers to chip-memory tables before calling another routine.
- `unpack_sprite_tile_descriptor_list`: Iterates through a linked list of sprite descriptors (terminated by a -1 word), unpacking 200-byte tile records from a global table at offset 32E5C into separate pixel-data and attribute buffers pointed to by a2 and a3.
- `compute_frag_clip_bounds`: Reads a fragment descriptor indexed by d2 from a table at chip address 59f4 (stride 16 bytes), extracting source pointers, width, and height.
- `scan_table_for_delimiter`: Loads the address of a data table into a0 and scans forward, calling another routine to skip entries.
- `frag_clr_move_rts_2`: Short code fragment that clears the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then returns.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `advance_cyclic_word_entry`: Decrements a 16-bit counter at offset 2 of the structure in a0 and returns if still non-negative.
- `initialize_global_state_variables`: Stores fixed constants a fixed address and a fixed address into two global words, then clears four other globals.
- `increment_counter_draw_fragment`: Increments a global counter word at offset 560, reads two coordinate words from offsets 386 and 390 and subtracts a third word at offset 382 to produce a width in d1, then loads an index from offset 394 into d2.
- `compute_clamped_scroll_offsets`: Reads the high word of a global longword at offset 390 into d0.
- `frag_movea_lea_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `clear_entity_array_and_load_defaults`: Clears an array of 18 entries starting at global offset 564, each entry being 30 bytes (five longwords and five words) zeroed via a dbra loop.
- `frag_moveq_bsr_move_addq_dbra_rts`: Short code fragment that loads 7 into d7, then calls another routine, then copies d0 to the memory at an offset from a0, then adds 4 to a0, then loops back while counting down d7, then returns.
- `frag_tst_bne_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then calls another routine (3 times in a row), then returns.
- `update_scroll_entity_positions`: Loops over 18 entries of 30 bytes each starting at a global table, updating their position by adding velocity fields via a helper call, checking bounds against constants 240 and 160, resetting timers or velocities when out of range, and calling collision-checking subroutines that set a flag in d4 to trigger further processing.
- `iterate_sprite_entries_for_clipping`: If a global flag is zero, iterates over 18 entries of 30 bytes each starting at chip address 59f4.
- `initialize_entity_spawn_slots_2`: Checks a global flag at offset 304 and returns if nonzero, otherwise reads a global value at offset 382, adds 200 to it, swaps the result into d4.
- `initialize_entity_spawn_slots`: Loops over 8 entries of 4 bytes in a0, incrementing a counter at offset 2 of each entry.
- `frag_lea_move_lsl_adda_andi_add_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies the memory at an offset from a0 to d0, then shifts d0 left by 3, then adds d0 to a1, then copies the memory at an offset from a0 to d0, then masks d0 with 3, then adds d0 to d0, then copies an indexed entry from a1 to the memory at an offset from a0, then returns.
- `check_any_entity_active_flag`: Iterates over 18 entries of 30 bytes each starting at global offset 564.
- `frag_move_bsr_andi_addi_neg_rts`: Short code fragment that copies 512 to d0, then calls another routine, then masks d0 with 127, then adds 64 to d0, then negates d0, then returns.
- `compute_minimum_height_across_entries`: If a global flag is zero, clears a long at chip address 416, then iterates over 18 entries of 30 bytes starting at chip address 59f4.
- `compute_minimum_height_from_table`: Initializes three globals to -1, then checks spatial bounds using globals at offsets 386 and 390 against parameters in d0 and d1.
- `frag_move_beq_movea_subq_rts_bsr`: Short code fragment that copies a fixed memory address to d0, then branches if the last result was zero, then copies d0 to a0, then subtracts 1 from the memory at an offset from a0, then branches if the last result was zero, then returns, then copies 1 to the memory at an offset from a0, then calls another routine, then returns.
- `periodically_spawn_entity_from_type`: Increments a global word at offset 518 masked to 3 bits, and when it wraps to zero calls another routine with argument 64.
- `update_entity_timers_and_heights`: Loops over 18 entries of 30 bytes each starting at global offset 564.
- `initialize_four_global_regions`: Calls another routine four times in sequence, each time passing a different PC-relative source table address in a0 and a different global destination address in a1 (offsets 420, 428, 436, and 444).
- `frag_move_bsr_rts`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1 (2 times in a row), then copies the memory at a1 to the memory at an offset from a1, then calls another routine, then returns.
- `copy_blocks_to_buffer_with_end_check`: Copies 64 blocks of 35 bytes each from a source pointed to by a1 into a fixed buffer at global offset 1104.
- `check_object_screen_bounds_and_invoke`: Clears a global word at chip address 562 and sets a long at chip address 524 to minus one.
- `check_object_screen_bounds`: Reads position and velocity fields from a structure in a0, computes two bounding coordinates for each axis, and compares them against global camera positions at addresses 386 and 390 with a margin of 22 pixels.
- `frag_move_sub_bsr_movea_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then subtracts a fixed memory address from d1, then copies the memory at an offset from a0 to d2, then copies a0 to the stack, then calls another routine, then copies the top of the stack to a0, then returns.
- `shift_word_history_buffer_downward`: Shifts seven consecutive 16-bit words in a chip memory block upward by one slot: the value at offset 12 is copied to offset 14, offset 10 to offset 12, and so on down to offset 0 copied to offset 2.
- `check_entity_overlap_with_viewport`: Reads the x-coordinate from offset 0 and y-coordinate from offset 4 of the entity in a0, then checks whether each falls within a range defined by two global viewport values at offsets 386 and 390 with margins of 22 pixels.
- `frag_movem_lea_movea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `check_entity_overlap_and_store_value`: Reads coordinates from offsets 0 and 4 of the entity in a0, checks them against global viewport bounds at offsets 386 and 390 with margins of 22 pixels horizontally and 19 pixels vertically.
- `frag_movem_lea_movea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `check_entity_overlap_with_wider_margin`: Reads coordinates from offsets 0 and 4 of the entity in a0, checks them against global viewport bounds at offsets 386 and 390 with margins of 22 pixels horizontally and 16 pixels vertically.
- `frag_movem_lea_movea_bsr_rts_3`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 979 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_lea_move_dbra_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies 979 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `update_display_buffers_and_scroll_state`: Calls several sub-routines to fill display buffer areas at chip addresses 3952, 4568, 5312, and 6024 using a global value from offset 484 as a parameter.
- `frag_tst_bne_cmpi_bgt_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 168, then branches if the comparison was greater, then returns.
- `frag_add_cmpi_bge_move_clr_ble_rts`: Short code fragment that adds d0 to a fixed memory address, then compares a fixed memory address with 1, then branches if the comparison was greater or equal, then copies 1 to a fixed memory address, then clears a fixed memory address, then compares a fixed memory address with 164, then branches if the comparison was less or equal, then copies 164 to a fixed memory address, then returns.
- `advance_timer_with_direction`: Tests a global word at address 488; if zero and a byte at address 144 equals 95, it clears that byte, negates the direction word at address 490, sets the flag at 488 to one, and returns.
- `frag_tst_beq_move_bsr_subq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies an address to d0, then calls another routine, then subtracts 2 from a fixed memory address, then clears a fixed memory address, then returns.
- `find_free_slot_in_eight_entry_table`: Scans an 8-entry table of 8-byte records starting at chip address 3408 for a record whose first word is zero.
- `decrement_timers_and_render_active`: Iterates over 8 entries of 8 bytes starting at chip address 3408.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `frag_tst_beq_subq_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 2 from a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `frag_tst_beq_subq_addq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 2 from a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then adds 2 to a fixed memory address, then returns.
- `scan_bitmask_for_occupied_cell`: Scans a bitmask table starting at address a fixed address with entries of 40 bytes each, searching for a set bit within a range defined by global variables at addresses 500 and 386.
- `scan_bitmask_rows_for_occupied_cell`: Reads a current column index from one global variable, a row count plus six from another, and a target column from a third, then scans up to 13 rows of a 40-byte-per-row table at a fixed address for a set bit in the bitmask starting at the computed byte offset.
- `switch_camera_preset_by_id`: Checks a word at offset 520 and two bytes at offsets 362 and 363, returning early if any are nonzero.
- `frag_clr_cmpi_bge_addi_move_add_rts`: Short code fragment that clears a fixed memory address, then compares a fixed memory address with an address, then branches if the comparison was greater or equal, then adds 12288 to a fixed memory address, then copies a fixed memory address to d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `initialize_entity_and_set_state`: Checks four global words at offsets 520, 408, 364, and 366; if the first is zero, the second is nonzero, the third is nonzero, and the fourth is zero, it sets the fourth to one, loads a pointer from offset 416 into a0, clears word 20 of that structure, writes one to word 26, calls another routine, and stores the constant -an address into global offset 396.
- `clamp_horizontal_scroll_range`: Reads the word at offset 390 and the word at offset 406, and if the first is greater than the second by less than 10, clears the long at offset 390, stores the value of offset 406 into offset 390 as a word, and sets the word at offset 408 to 1.
- `handle_game_over_transition`: Checks two global words at offsets 522 and 474 for early exit conditions, then displays text strings via a rendering routine, waits for joystick input by polling CIAA_PRA bit 7, resets gameplay globals including the counter at offset 538 and state flag at offset 380, calls several sub-routines to reload level data from a pointer table indexed by the word at offset 542, and sets post-transition flags before returning.
- `render_character_string_via_font_lookup`: Reads bytes sequentially from a0, subtracting 32 from each to index into a PC-relative lookup table.
- `draw_timed_overlay_fragments`: Decrements a global counter at chip address 498.
- `compute_scroll_speed_factors`: Computes the absolute differences between fixed constants (a fixed address and a fixed address) and the values at offsets 386 and 390, extracts the high 16-bit words as signed deltas, takes the larger absolute delta, divides a fixed address by it to get a scale factor, then multiplies each delta by that factor and stores the two results into the longs at offsets 504 and 508.
- `apply_scroll_speed_to_position`: Initializes d4 to 0, then if the word at offset 386 is not equal to 148, adds the long at offset 504 to both that global and the long at offset 0 of the structure pointed to by a0, setting d4 to 1.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine (3 times in a row), then returns.
- `draw_fragment_strip_loop`: Loops eight times, each iteration calling a fragment-drawing routine with a fixed width of 92 and a y-position from a global variable at offset 512, advancing the x-position by a per-step delta read from a table.
- `frag_move_rts_2`: Short code fragment that copies 65520 to a fixed memory address, then returns.
- `display_oxygen_bonus_message`: Checks a global counter at offset 522 against 3 and returns if it is greater or equal.
- `frag_lea_moveq_addq_cmpi_bne_move_subq`: Short code fragment that loads the address of a location in the code into a0, then loads 3 into d7, then adds 1 to the memory at a0, then compares the memory at a0 with 58, then branches if the last result was not zero, then copies 48 to the memory at a0, then subtracts 1 from a0, then loops back while counting down d7, then returns.
- `handle_level_end_sequence`: Dispatches on a state word at global offset 522: when it equals three it calls a sub-routine, sets a timer to 136, advances the state, multiplies a count by ten and loops calling another routine that many times; when it equals four it decrements the timer and draws text strings from PC-relative addresses using a rendering call.
- `frag_movem_move_bsr_rts`: Short code fragment that saves registers on the stack, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `frag_lea_moveq_move_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 5 into d7, then copies 48 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `check_proximity_and_adjust_scroll`: Checks that the long at offset 524 is not -1 and that the long at offset 396 is non-negative, then computes a distance as the word at offset 390 plus 22 minus the word at offset 526, exiting if it is negative or 18 or more.
- `initialize_text_display_layout`: Calls an interleaved byte-block transpose routine twice with different source and destination addresses and loop counts of 3 and 0, then calls another setup routine.
- `frag_move_beq_subi_bsr_addq_bra_rts`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then branches if the last result was zero, then subtracts 32 from d2, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then returns.
- `merge_four_bitplanes`: Reads four bytes at stride 40 from a source tile table selected by d2, ORs them into a mask, clears and then sets corresponding byte positions across four bitplane destinations in the buffer pointed to by a0.
- `transpose_interleaved_byte_block`: Copies bytes from a source buffer in a0 into a destination buffer in a1 using an interleaved stride pattern, with an outer loop of d7+1 iterations and an inner loop of 8 copies per iteration.
- `scatter_bytes_to_strided_planes`: Copies 32 bytes from a packed source buffer at a fixed address into four separate planar destination buffers starting at another fixed address, using an outer loop of 4 iterations.
- `copy_bytes_to_strided_planes`: Copies 32 bytes from a fixed source address into four planar destination buffers at fixed addresses without any loop.
- `render_four_bitplane_strip`: Checks a dirty flag at global offset 384; if nonzero, calls a setup routine, then loops four times calling a bitplane-merge routine with incrementing tile indices starting at 21 and a fixed y-position of 240.
- `render_single_bitplane_strip`: Checks a dirty flag at global offset 385; if nonzero, calls a setup routine, then makes a single call to a bitplane-merge routine with tile index 24, y-position 720, and a tile number derived from a value at global offset 538 masked to the low 3 bits plus 16.
- `frag_clr_move_st_bsr_rts`: Short code fragment that clears a fixed memory address, then copies 2 to a fixed memory address, then clears a fixed memory address, then copies 2 to a fixed memory address, then sets a fixed memory address to all ones (2 times in a row), then calls another routine (2 times in a row), then returns.
- `add_bcd_value_to_counter`: Stores a 32-bit value from d0 into a four-byte BCD counter at a fixed address, then performs four successive abcd.b subtractions to add each byte of the value (from most significant to least significant) into the corresponding byte of the counter with BCD carry propagation.
- `draw_periodic_fragment_sprite`: Decrements a countdown word at global offset 554 and tests bit 2 of the result; if that bit is set, calls a fragment-drawing routine with width 120, height 48, and fragment index 165.
- `load_level_data_and_setup`: Reads a level number from global offset 542, adds 48 to convert it to ASCII, and stores the result into two display buffer addresses.
- `frag_cmpi_bne_clr_not_rts`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was not zero, then clears a fixed memory address, then inverts a fixed memory address, then returns.
- `frag_clr_bsr_rts`: Short code fragment that clears a fixed memory address, then calls another routine, then returns.
- `fill_word_tables_by_flag`: Tests a global flag word at offset 550 and, depending on whether it is nonzero or zero, writes four 16-bit words into each of two PC-relative tables.
- `check_two_coordinate_overlaps`: Clears a global flag at offset 550, then reads two 16-bit coordinates from the structure pointed to by a0 and compares them against two global position values at offsets 386 and 390.
- `sort_and_render_highscore_list`: Calls a bubble-sort pass over a table of 8-byte records at global offset 3070, then loops ten times reading a sort key from each record, shifting it left by 5 to compute an index into a display buffer starting at chip address 26174, and calls a rendering routine for each entry.
- `convert_long_to_hex_ascii`: Reads a 32-bit long from the address in a0, byte-swaps it, then extracts four nibbles by rotating left 4 bits at a time.
- `sort_paired_longs_bubble_pass`: Performs one bubble-sort pass over 10 entries of 8-byte records in a global table.
- `process_entity_with_subroutine_chain`: Copies the entity pointer from a0 into a2, loads a sub-structure pointer from offset 8 of that entity, reads a longword from it, and calls a processing routine.
- `advance_timer_and_switch_state`: Checks that a state word at offset 8 of the structure in a3 is zero, then increments a counter at offset 20 and compares it to a limit at offset 32.
- `frag_move_clr_subq_lea_bsr_rts`: Short code fragment that copies d0 to the memory at an offset from a3, then clears the memory at an offset from a3, then subtracts 3 from the memory at a2, then loads the address of a location in the code into a0, then copies a0 to the memory at a3, then calls another routine, then returns.
- `frag_lea_move_cmp_beq_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to d0, then compares d0 with the memory at a3, then branches if the last result was zero, then copies d0 to the memory at a3, then calls another routine, then returns.
- `frag_move_beq_subq_rts`: Short code fragment that copies the memory at an offset from a3 to d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was zero, then returns.
- `frag_tst_bne_move_addq_clr_bsr_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 99 to the memory at an offset from a2, then adds 4 to the memory at a2, then clears the memory at an offset from a3, then calls another routine, then returns.
- `update_wrapping_counter_state`: Checks if a word at offset 24 of the structure in a2 equals 103 and a word at offset 6 of the structure in a3 is zero; if both conditions hold, sets that word to 1 and adjusts the pointer at a2 by adding 3 then subtracting 4.
- `increment_counter_and_check_wrap`: Increments a 16-bit counter at offset 12 of the structure in a3, then compares it to a target value at offset 14.
- `frag_move_rts_3`: Short code fragment that copies 2 to the memory at an offset from a3, then returns.
- `update_entity_sprite_selection`: Copies the entity pointer from a0 into a2, loads a sub-structure from offset 8, and calls a processing routine.
- `apply_velocity_with_boundary_bounce`: Adds the velocity at offset 12 of the structure in a3 to the position at offset 8, and if the new position equals or is the negative of the bound at offset 20, negates the velocity.
- `update_bouncing_position_with_state`: Reads a position from offset 0 and a velocity from offset 4 of the structure in a3, then checks two state words at offsets 28 and 30.
- `frag_add_cmp_ble_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with d3, then branches if the comparison was less or equal, then copies d3 to d0, then copies 1 to the memory at an offset from a3, then adds d0 to d2, then copies d0 to the memory at a3, then copies d2 to the memory at a2, then returns.
- `frag_neg_tst_beq_add_bne_move_bra`: Short code fragment that negates d1, then negates d3, then tests the memory at an offset from a3, then branches if the last result was zero, then negates d1, then adds d1 to d0, then branches if the last result was not zero, then copies 3 to the memory at an offset from a3, then jumps to another point in the code.
- `frag_add_cmp_bge_move_rts`: Short code fragment that adds d1 to d0, then compares d0 with d3, then branches if the comparison was greater or equal, then copies d3 to d0, then copies 1 to the memory at an offset from a3, then adds d0 to d2, then copies d0 to the memory at a3, then copies d2 to the memory at a2, then returns.
- `toggle_direction_state_flag`: Reads a 16-bit state word at offset 28 of the structure in a3 and exits if it is less than or equal to 1.
- `process_sprite_animation_frame`: Loads the sub-structure at offset 8 of the object in a0 into a3, then checks that the long word at offset 0 of that sub-structure is zero and the long word at offset 4 is negative.
- `apply_velocity_with_boundary_bounce_2`: Adds the velocity at offset 4 of the structure in a3 to the position at offset 0, and if the new position equals or is the negative of the bound at offset 8, negates the velocity.
- `adjust_level_counter_by_input`: Tests a global word at offset 494 and returns if zero; then checks a byte at offset 144 for value 11 or 12.
- `reset_state_and_trigger_disk_access`: Clears three global words at offsets 522, 520, and 380, then writes 255 to a byte at offset 334 and sets the adjacent byte.
- `process_scene_transition_sequence`: Checks a global state word at offset 542 for value 3 and returns otherwise.
- `decrement_timers_and_trigger_event`: Decrements a global word at address 386 by 2 and returns if it is still greater than negative 30.
- `update_global_countdown_timer`: Increments a global word at absolute address 386 by 2 and returns if it remains non-negative.
- `tick_periodic_fragment_clip`: Tests a global word at absolute address 556; if nonzero it decrements it by 1, then checks whether the result has bit 2 set.
- `initialize_game_state`: Compares a global counter against a threshold; if below, sets display registers to 96 and zero, calls several sub-routines to load graphics data into chip memory via blitter, initializes the Custom blitter at a fixed address, copies a 22-byte text string from a local buffer into a table entry indexed by the counter (padded with spaces and '00'), then clears a global flag and returns.
- `process_keyboard_input_buffer`: Reads a byte from a global variable at address 144; if nonzero, clears it and processes it as a key code.
- `sort_and_render_highscore_list_2`: Calls another routine to sort data, then draws a header string at chip address 2688.
- `frag_move_beq_cmp_subi_bsr_addq_bra_rts`: Short code fragment that copies the memory at a2 (advancing a2) to d2, then branches if the last result was zero, then compares d2 with 255, then branches if the last result was zero, then subtracts 32 from d2, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then returns.
- `merge_four_tiles_into_block`: Computes a destination pointer from two offsets added to a global base, then selects one of two source tile tables based on whether an index in d2 exceeds 39.
- `copy_bitmap_tile_block`: Copies a three-dimensional block of bytes from a source pointed to by a global variable into a destination at a fixed address, using nested loops of 39 outer iterations, 4 inner iterations each copying 40 bytes with a 2-byte gap between groups.
- `frag_lea_moveq_move_dbra_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then loads 23 into d0, then copies 46 to the memory at a0 (advancing a0), then loops back while counting down d0, then clears a fixed memory address, then returns.
- `frag_movem_lea_movea_bsr_rts_4`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_movem_lea_movea_bsr_rts_5`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a0 to a0, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `match_and_copy_text_string`: Compares 22 bytes from a fixed buffer against successive entries in a table of linked strings; when all 22 bytes match, it copies 22 bytes from the matched entry's data pointer into the buffer and returns, otherwise it advances to the next entry or stops at a sentinel value.
- `handle_level_complete_transition`: Calls another routine, checks a global flag at offset 494, then compares a counter at offset 470 against 19.
- `swap_active_and_pending_state_blocks`: Checks that a global flag at offset 344 is nonzero and another at offset 350 is not negative one, then toggles bit 0 of the word at offset 346.
- `register_file_path_pointers`: Loads three pairs of addresses using PC-relative lea instructions: each pair consists of a source string pointer from a local data area and a destination pointer to a fixed memory location.
- `write_magic_fourcc_to_pointer`: Preserves register a1 on the stack, executes a supervisor trap, restores a1 from the stack, then stores the 32-bit constant a fixed address into the longword pointed to by a1 before returning.
- `frag_movea_move_dbra_bsr_rts`: Short code fragment that copies a1 to a2, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then copies a2 to a0, then copies a2 to a1, then calls another routine, then returns.
- `initialize_hardware_and_copy_buffer`: Sets CIAA data direction register A to 3 and CIAB data direction register B to 255, stores two input pointers into global variables, calls three subroutines, copies 128 longwords from one buffer region to another offset by 128 entries, then calls a routine whose address is stored in a global variable.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `initialize_hardware_and_copy_block_2`: Writes the value three to a CIA-A data direction register and 255 to a CIA-B register, saves two input address values into globals, then calls several sub-routines for hardware setup.
- `frag_lea_bset_bclr_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_lea_bset_bclr_rts_2`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then clears bit 3 of the memory at a0, then sets bit 3 of the memory at a0, then returns.
- `compute_sprite_hash_and_match`: Counts null-terminated string entries from a chip memory pointer, computes a hash by summing each entry's first byte multiplied by 13 with modular masking to 2047, divides the result by 72 and adds 6 to index into a table at offset 512 of a global structure.
- `match_sprite_pattern_copy_rows`: Reads a two-byte pattern descriptor at offset 432 of the structure in a0, where the first byte gives a count and the second byte is a character code (with bit 6 stripped if above 90), then loops comparing that code against successive bytes from a pointer stored at offset 12 of the frame in a4.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to a7, then loads 0 into d1, then jumps to another point in the code.
- `divide_index_and_compare`: Divides a value by eleven and compares the quotient's low word with a stored word in a structure.
- `compare_halved_indices_and_toggle_flags`: Reads a word from offset 26 of the structure in a4, halves it into d1, pushes it on the stack, then sets bit 2 of the byte at offset 256 from a3.
- `toggle_bits_and_call_handler`: Sets bit 1 then decrements a word register, sets and clears bit 0 of the same byte at a5 with nop padding between, sets bit 0 again, calls another routine via bsr, then branches unconditionally to an earlier address in the code.
- `frag_move_cmp_beq`: Short code fragment that copies d6 to the memory at an offset from a4, then compares d1 with the top of the stack, then branches if the last result was zero.
- `frag_move_bra_2`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 84 to the memory at an offset from a3, then copies 64 to the memory at an offset from a3, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_btst_beq_bclr_rts`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 100 to the memory at an offset from a3, then copies 8 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a3, then returns.
- `poll_joystick_fire_button`: Sets bit 1 of a byte at offset 256 from a3, then tests bit 4 of the CIAA peripheral request/assert register; while that bit is clear it toggles bit 0 of the same status byte with delays between transitions and calls a subroutine, otherwise it clears a word at offset 26 from a4.
- `frag_bsr_clr_rts`: Short code fragment that calls another routine, then clears the memory at an offset from a4, then returns.
- `configure_disk_sync_transfer`: Writes disk DMA control words: it sets a sync word, a buffer pointer taken from a structure, and transfer length words, waiting on a global status bit and a CIA-A status bit along the way.
- `search_table_and_verify_checksum`: Loops up to 10 times scanning a source buffer for two consecutive words equal to 17545, extracts interleaved bits from two longwords using mask a fixed address and compares the result shifted left by 8 against d0; on match it XORs 64 pairs of longwords as a checksum while writing masked-and-doubled data to a destination buffer, then decrements a counter at offset 28 of the structure in a4 and retries or exits.
- `compute_checksum_and_compare`: Loops 64 times XORing pairs of longwords from two source regions into an accumulator while simultaneously masking and shifting data through a mask in d7 to produce two output longwords per iteration stored at a1; after the loop it compares the accumulated checksum against a value read from offset minus 516 from the original source, returning if they match or falling through to additional processing.
- `frag_bsr_subq_bge_moveq_bra`: Short code fragment that calls another routine, then subtracts 1 from the memory at an offset from a4, then branches if the comparison was greater or equal, then loads 2 into d0, then jumps to another point in the code.
- `decompress_imp_fragment`: Validates an IMP! magic header at the source pointer in a0, then copies uVar7 bytes backward from the compressed stream (a3) to the destination buffer (a4).
- `initialize_display_via_trap`: Loads a local address into a0 and an absolute address into a1, executes trap 3 to invoke a system call, then reloads a0 with the same absolute address and calls another routine before returning.
- `initialize_display_and_audio_tables`: Builds a table of 128 screen pointers spaced 256 bytes apart starting from offset 1984 in the structure at a0, then scans a byte array at offset 958 to find the maximum value and uses it to compute a row offset.
- `frag_move_clr_rts`: Short code fragment that copies 15 to a fixed memory address, then clears a fixed memory address (4 times in a row), then returns.
- `update_audio_channel_volumes`: Clears a global word at offset 370, increments a frame counter in a structure pointed to by a5, and compares it against a limit word at offset 6 of that structure.
- `frag_moveq_move_add_jmp`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then returns.
- `frag_move_beq_cmp_lsr_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then copies a location in the code to d0, then branches if the last result was zero, then compares d0 with 2, then branches if the last result was zero, then copies the memory at an offset from a2 to d0, then shifts d0 right by 4, then jumps to another point in the code.
- `frag_move_andi_lea_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then masks d0 with 15, then loads the address of a location in the code into a0, then adds d0 to d0, then copies the memory at an offset from a2 to d1, then adds d0 to d1, then copies an indexed entry from a0 to d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a2, then returns.
- `frag_moveq_move_sub_cmp_bcc_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then subtracts d0 from the memory at an offset from a2, then copies the memory at an offset from a2 to d0, then compares d0 with 113, then branches if the carry flag is clear, then copies 113 to the memory at an offset from a2, then copies 113 to d0, then copies d0 to the memory at an offset from a1, then returns.
- `advance_position_with_wraparound`: Reads a signed byte from offset 23 of the structure in a2, adds it to the 16-bit value at offset 0 of that structure, and if the result is greater than or equal to 856 (decimal), masks off the low 12 bits and ORs in 856 to clamp or wrap the position.
- `apply_movement_delta_with_clamping`: Copies a byte from offset 23 of the structure in a2 to offset 27 and clears offset 23, then adds or subtracts that value from the word at offset 0 depending on the sign flag at offset 26; if the result exceeds the bound at offset 28 it clamps to that bound and zeroes it, otherwise it stores the final position into a global variable.
- `subtract_and_clamp_minimum`: Subtracts a word from d0 from the value at offset 0 of the structure in a2, then compares the result to the word at offset 28 of that structure; if the result is less than or equal to that minimum, it replaces the value with the minimum and clears the minimum field to zero.
- `compute_displacement_from_table`: Reads a byte from offset 23 of the structure in a2; if nonzero, stores it at offset 30.
- `frag_sub_move_lsr_andi_add_rts`: Short code fragment that subtracts d2 from d0, then copies d0 to the memory at an offset from a1, then copies the memory at an offset from a2 to d0, then shifts d0 right by 2, then masks d0 with 60, then adds d0 to the memory at an offset from a2, then returns.
- `frag_moveq_move_cmp_bcs_lsr_add_bmi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then compares d0 with 16, then branches if the carry flag is set, then shifts d0 right by 4, then adds the memory at an offset from a2 to d0, then compares d0 with 64, then branches if the last result was negative, then loads 64 into d0, then jumps to another point in the code.
- `frag_andi_neg_add_bpl_moveq_move_rts`: Short code fragment that masks d0 with 15, then negates d0, then adds the memory at an offset from a2 to d0, then branches if the last result was not negative, then loads 0 into d0, then copies d0 to the memory at an offset from a2, then copies d0 to the memory at an offset from a1, then returns.
- `initialize_sprite_frame_entries`: Clears words at offsets 4 and 8 of the structure in a5, loads a table address from a global pointer, indexes into it using word 0 shifted left by 3, then calls a sprite-loading routine four times with destination pointers at offsets 160, 176, 192, and 208 from a6 and frame indices 1, 2, 4, and 8.
- `load_sprite_frame_data`: Looks up a sprite frame via a jump table indexed by a byte from a3, copies its properties into the structure in a2, then selects an animation frame from a second table using a direction byte and stores it at offset 24.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a2, then jumps to another point in the code.
- `store_position_and_call_subroutine`: Stores d7 into a word at offset 150 of the structure in a6, copies d0 to offset 6 of the structure in a1 and to offset 0 of the structure in a2, then clears the byte at offset 31 of that structure.
- `frag_addq_tst_bne_cmpi_beq_move_rts`: Short code fragment that adds 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then compares a fixed memory address with 2, then branches if the last result was zero, then copies 1 to a fixed memory address, then copies a location in the code to a fixed memory address, then returns.
- `copy_audio_channel_parameters`: Clears a global word at chip RAM address corresponding to AUD0LCH, then copies four sets of audio channel parameters (a long for length/count and a word for control) from offsets 12, 46, 80, and 114 of the source structure in a2 into consecutive 16-byte slots starting at hardware address a fixed address.
- `frag_moveq_move_add_jmp_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a2 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.

### Bubble Dizzy.adf:bootblock

- `boot_block_load_and_start`: Loads two memory segments via DoIO, disables interrupts, copies nineteen bytes of data to chip RAM at address sixty-four, sets the supervisor stack pointer, and jumps to the loaded program entry point.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address, then copies 96 to a fixed memory address, then jumps to the address in a2.

### logged disk load from Bubble Dizzy.adf boot-block load

- `disable_interrupts_and_copy_block`: Writes 32767 to both the interrupt-enable and DMA-control registers to disable all interrupts and DMA, clears a word at address a fixed address, then loops 256 times copying longwords from a local source to a destination starting at absolute address 256 in chip RAM, and finishes with trap 0.
- `clear_chip_memory_and_load_block`: Raises the interrupt priority to supervisor level 3, sets the stack pointer to chip RAM at address a fixed address, then clears a long-word block from chip RAM address 1536 up to a fixed address.
- `frag_lea_movea_move_subq_bne_jmp`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at a0 to a1, then copies a1 to a2, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d1, then branches if the last result was not zero, then jumps to the address in a2.
- `initialize_hardware_and_copy_block`: Writes constants to a global and to a CIA-B register, saves two address values into globals and calls several routines.
- `frag_lea_bset_bclr_rts_3`: Short code fragment that loads the address of the memory at an offset from a3 into a5, then sets bit 6 of the memory at a5, then sets bit 5 of the memory at a5, then sets bit 4 of the memory at a5, then sets bit 3 of the memory at a5, then clears bit 7 of the memory at a5, then clears bit 3 of the memory at a5, then returns.
- `frag_lea_bset_bclr_rts_4`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then sets bit 7 of the memory at a0, then sets bit 3 of the memory at a0, then clears bit 3 of the memory at a0, then sets bit 3 of the memory at a0, then returns.
- `select_level_from_checksum`: Computes a checksum by summing 13-byte blocks of data from chip memory, masks the result to 11 bits, divides by 72, and uses the quotient as an index into a table at offset 512 of a structure in a global pointer.
- `match_compressed_data_block`: Scans a count-prefixed list of encoded entries at offset 432 of the structure in a0, comparing each decoded byte (subtracting 32 from values above 90) against a byte sequence pointed to by a pointer stored at offset 12 of the frame in a4.
- `frag_movea_moveq_bra_2`: Short code fragment that copies the memory at an offset from a4 to a7, then loads 0 into d1, then jumps to another point in the code.
- `divide_index_and_compare_2`: Divides a value by eleven and compares the quotient's low word with a stored word in a structure.
- `step_disk_motor_toward_target`: Reads a target track from offset 26 of the structure in a4 and compares it with the current track in d6, setting bit 2 of the hardware register at offset 256 from a3 when they differ.
- `pulse_disk_motor_signal`: Sets bit 1 then toggles bit 0 of the byte at a5 twice with nop delays between each toggle, calls another routine via bsr, and branches back to an earlier address in the caller.
- `frag_move_cmp_beq_2`: Short code fragment that copies d6 to the memory at an offset from a4, then compares d1 with the top of the stack, then branches if the last result was zero.
- `frag_move_bra_3`: Short code fragment that copies 8 to the memory at an offset from a3, then copies 2 to the memory at an offset from a3, then copies 84 to the memory at an offset from a3, then copies 64 to the memory at an offset from a3, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_hardware_registers_via_a3`: Stores the constants 8, 2, 100, and 8 as bytes at offsets 3840, 3328, 1536, and 1792 respectively from a base pointer in register a3.
- `wait_for_fire_button_release`: Loads a pointer from offset 256 of a3 into a5, sets bit 1 there, then tests bit 4 of CIAA_PRA; if set it toggles bit 0 of the pointed byte twice with nop delays and calls another routine in a loop until the fire button is released, otherwise branches to an exit path.
- `frag_bsr_clr_rts_2`: Short code fragment that calls another routine, then clears the memory at an offset from a4, then returns.
- `configure_disk_sync_transfer_2`: Writes disk DMA control words: it sets a sync word, a buffer pointer taken from a structure, and transfer length words, waiting on a global status bit and a CIA-A status bit along the way.
- `search_bit_interleaved_table_entry`: Stores 4 at offset 28 of the structure in a4, shifts d0 left by 8 into d6, then loops up to 10 times scanning through a table pointed to by a0 for two consecutive words equal to 17545; on a match it extracts interleaved bits using masks an address and 3840, compares the result with d6, and advances the pointer by 1024 bytes per iteration; if no match is found after all iterations it branches to an exit path.
- `unpack_bit_interleaved_data_block`: Loops 64 times reading pairs of 32-bit words from two source tables pointed to by a0 and a2, XORs all four values together into an accumulator in d6, masks each word with the bit pattern in d7, shifts the masked even-indexed words left by one bit, ORs them with the masked odd-indexed words, and writes the resulting pair of 32-bit values to the output buffer pointed to by a1.
- `frag_bsr_subq_bge_moveq_bra_2`: Short code fragment that calls another routine, then subtracts 1 from the memory at an offset from a4, then branches if the comparison was greater or equal, then loads 2 into d0, then jumps to another point in the code.
