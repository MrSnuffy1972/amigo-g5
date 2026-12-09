# Game 6244 (gear works (1992)(hollyware)[cr2]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06244). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901248 top-level bytes in 144 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 160 of 160 named (0 author symbols), 160 of 160 described (14 by rule, 123 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4382 of 4382 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 20752 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5976 of 5976 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 366188 |
| code | 26592 |
| data | 463210 |
| padding | 20170 |
| unused | 25088 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gear Works (1992)(Hollyware)[cr2].adf:cw | 3 | 17 | 1 |
| Gear Works (1992)(Hollyware)[cr2].adf:GEARWORKS | 1 | 5946 | 156 |
| Gear Works (1992)(Hollyware)[cr2].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Gear Works (1992)(Hollyware)[cr2].adf:fine1.bmap#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine2.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4192 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:logo.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2388 -> 8960 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine1.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7532 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:sidney.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3264 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:sfinge.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4396 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine6.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4704 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:bricks.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (13104 -> 40992 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine5.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3500 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:bricks1.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (11784 -> 40992 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine13.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10036 -> 19216 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:pzarossa.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3820 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:bigbang.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3148 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:slot.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3608 -> 15392 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.game1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (35196 -> 56176 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.game2: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (36904 -> 51904 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:panel.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1848 -> 8960 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine3.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4796 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine11.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4792 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.intro: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (37892 -> 51064 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.game: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (35456 -> 64484 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:partenon.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3224 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine10.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5660 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine7.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5424 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:liberta.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3628 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:arena.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2932 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:eiffel.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2904 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.gameover: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10260 -> 14208 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:castello.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4116 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:incas.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2928 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine4.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6092 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.slot: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (8892 -> 21708 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:icons.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4128 -> 40992 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine12.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7028 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:cina.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3428 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:mod.progetto: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (14224 -> 20048 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:Pisa.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5016 -> 32000 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine9.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5680 -> 20752 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:LOADER.BMAP: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16288 -> 32032 bytes)
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine8.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5576 -> 20752 bytes)
- 27 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gear works (1992)(hollyware)[cr2]/Gear Works (1992)(Hollyware)[cr2].adf:fine1.bmap#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- 1 never-loaded region(s), 20752 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `read_keypad_input` (GEARWORKS): Reads a byte from the CIAA serial data register and processes keypad scancodes to update a global variable. Kind: keypad input validation. Pass path: The check passes when the keypad input matches a predefined code stored in u1__d0_1AD04. On successful match, the routine sets _u1__d0_1B502 = 0xb and _u1__d0_1B504 = 2, then calls u1__sub_1B4DE()..

## Functions


### Gear Works (1992)(Hollyware)[cr2].adf:cw

- `initialize_library`: Opens a library using a global variable as the name, stores the returned library pointer in a global variable, calls functions from the library, then closes the library and returns.

### Gear Works (1992)(Hollyware)[cr2].adf:GEARWORKS

- `setup_system_and_graphics`: Initializes system resources by setting up library handles, configuring hardware registers, and managing memory allocation for graphics while performing various setup operations including enabling DMA channels.
- `initialize_game_loop`: Manages game initialization by clearing multiple global variables, processing level data through a loop that increments an index and loads values from a table until reaching a maximum count.
- `clear_and_initialize`: Clears multiple global variables and sets initial values for screen rendering parameters.
- `filter_and_store_event_records`: Reads longwords from the buffer in a0 until it finds the sentinel value -2.
- `frag_lea_tst_blt_movea_move_bra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at a1, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 (advancing a1) to the memory at a0, then jumps to another point in the code, then returns.
- `frag_movea_lea_lsl_move_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then copies an indexed entry from a1 to the memory at an offset from a0 (2 times in a row), then returns.
- `copy_word_table_and_lookup_entry`: Copies 16 consecutive words from the buffer pointed to by a global pointer into a fixed destination table.
- `fill_interleaved_word_pairs_from_table`: Writes interleaved pairs of words into two separate destination buffers pointed to by global pointers.
- `frag_tst_beq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_move_andi_bne_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then returns.
- `frag_move_cmpi_bne_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was not zero, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movem_movea_adda_bsr_rts`: Short code fragment that saves registers on the stack, then copies a1 to a0, then adds d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `decode_compressed_byte_stream`: Reads packed data from a bit stream using two helper routines that refill a bit buffer and extract variable-length codes.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `load_map_data_file`: Constructs a filename from two global byte values offset by decimal 97 and 48 respectively, opens the file via dos.Open with mode 1005, reads it in two chunks of 3206 and 1280 bytes into two separate buffers, then closes the file.
- `load_panel_bitmaps`: Opens a bitmap file via dos.Open with mode 1005, reads 1848 bytes into a global buffer pointer, closes the file, and calls another routine to process the loaded data at that buffer.
- `load_clock_bird_bitmaps`: Sequentially opens three bitmap files via dos.Open with mode 1005, reading 6176 bytes at offset 0, 3072 bytes at offset 6176, and 6144 bytes at offset 9248 into a single global buffer pointer, closing each file after reading.
- `load_indexed_level_data`: Uses a global index shifted left by 2 to look up a filename from one table and a size from another, opens the file via dos.Open with mode 1005, reads that many bytes into a global buffer, closes the file, and calls another routine to process the data.
- `load_level_data_file`: Loads level data from a file by using a global index to look up a filename and size in tables, opens the file with dos.Open, reads the specified number of bytes into a buffer, closes the file, and calls another routine to process the loaded data.
- `load_preservation_data`: Opens a file named Pres.dat via dos.Open with mode 1005, reads it in two chunks of 3206 and 1280 bytes into two separate global buffers, then closes the file.
- `load_logo_bitmap`: Opens a file named Logo.bmap via dos.Open with mode 1005, reads 2388 bytes into a global buffer, then closes the file and calls another routine to process the data.
- `open_read_and_process_file`: Reads a filename pointer from a table indexed by a global counter, calls dos.Open with mode 1005 to open it, then reads up to 41000 bytes into a buffer via dos.Read and closes the file with dos.Close.
- `frag_moveq_move_divu_swap_ext_lsl_addi`: Short code fragment that loads 0 into d1, then copies a fixed memory address to d1, then divides d1 by 3 (unsigned), then swaps the halves of d1, then sign-extends d1, then shifts d1 left by 3, then adds 3914 to d1, then copies d1 to a2.
- `load_file_into_buffer`: Opens the file whose path is pointed to by the first field of the parameter structure in a2 with read access (mode 1005), reads up to 65000 bytes into a global buffer, and closes the file handle stored in a global variable.
- `load_large_data_block`: Opens a file whose name is passed in register d1 via dos.Open with mode 1005, reads 36694 bytes into a global buffer, then closes the file without any post-processing call.
- `load_indexed_data_with_pointer`: Uses a global index shifted left by 2 to look up a filename from one table and a size from another, stores a pointer from a third table into a global variable, opens the file via dos.Open with mode 1005, reads that many bytes into a global buffer, closes the file, and calls another routine to process the data.
- `load_loader_bitmap`: Opens a file named Loader.bmap via dos.Open with mode 1005, reads 16288 bytes into a global buffer, then closes the file and calls another routine to process the data.
- `initialize_graphics_resources`: Allocates memory for graphics structures and initializes multiple global pointers with allocated addresses and values.
- `free_memory_and_close_libraries`: Checks multiple global pointers for null values, frees memory blocks of various sizes using exec.FreeMem, and closes library handles using exec.CloseLibrary.
- `fill_display_word_list`: Loops a number of times given by d0, writing four words per iteration into the buffer at a1: an accumulated value from d3 shifted left by 8 plus 1, the constant -256, the constant 384, and a running total from d1.
- `frag_move_btst_beq_movea_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then copies a fixed memory address to a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `update_sprite_position_and_swap_list`: Calls a blit routine, then computes a destination offset from the constant 319 by extracting nibbles and doubling, storing it into a global word at offset 6154.
- `blit_four_screen_strips`: Configures the blitter for a full-width copy with both A and D modulo set to 42, then loops four times copying from a source pointer derived from a global base plus offset 38 to a destination offset 4 bytes ahead.
- `initialize_and_count_entries`: Initializes two global pointers based on an input word value multiplied by 36, clears two global counters, then iterates through a grid of word entries to count those with bit 3 set while updating table pointers.
- `initialize_audio_channels`: Loops twice over a channel table starting at a global address, setting the word at offset 14 to 32767 and clearing the word at offset 8 in each 16-byte entry.
- `update_camera_and_blit_layers`: Updates camera scroll offsets and computes parallax positions for three layers, then performs multiple blit operations to compose the visible screen using custom modulo and mask settings.
- `frag_movea_move_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `blit_screen_with_descriptor`: First blits four strips from a fixed chip-memory source to a destination derived from a global base plus offset 440, then configures the blitter with various parameters based on a descriptor table and performs additional blits using computed source and destination pointers.
- `configure_blitter_copy`: Configures the blitter for a full-width copy with A modulo 28 and D modulo 36, then loops four times.
- `configure_blitter_tiled_2`: Configures the blitter with A modulo 18 and D modulo 38, then runs a nested loop: the outer loop iterates twice and the inner loop four times.
- `frag_moveq_move_movea_adda`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then copies a fixed memory address to a0, then adds 808 to a0, then copies 0 to d4.
- `configure_blitter_tiled`: Configures the blitter with A modulo 18 and D modulo 38, then runs a nested loop: the outer loop iterates d4 times and the inner loop four times.
- `frag_movea_adda_move_lsr_bra`: Short code fragment that copies a fixed memory address to a0, then adds 1876 to a0, then copies a fixed memory address to d0, then shifts d0 right by 1, then jumps to another point in the code.
- `copy_table_entries_2`: Loads a global table address, adds a fixed offset, reads a word from another global location, divides it by 10 to get quotient and remainder, then calls another routine twice with source pointers from a table indexed by the quotient.
- `copy_table_entries`: Divides d0 by 10 to get a quotient and remainder, then calls another routine twice: first with a source pointer from a table indexed by the quotient, copying to the address in a0, then with a source indexed by the remainder, copying to a0 plus 1.
- `frag_moveq_move_adda_dbra_rts`: Short code fragment that loads 3 into d3, then loads 7 into d2, then copies the memory at a1 to the memory at a0, then adds 40 to a0, then adds 10 to a1, then loops back while counting down d2, then adds 1920 to a0, then loops back while counting down d3, then returns.
- `frag_move_rts`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 8340 to a fixed memory address, then copies 49184 to a fixed memory address, then copies 80 to a fixed memory address, then returns.
- `restore_saved_interrupt_state`: Writes back the interrupt-control value saved earlier and then writes the enable bits to the interrupt control register again.
- `handle_interrupt_and_dma`: Processes interrupt-related operations by checking the interrupt request register, clearing a global variable when certain conditions are met, and calling multiple subroutines to manage DMA and audio operations.
- `add_and_clamp_words`: Adds corresponding words from two memory locations, clamps the result to a maximum of 64, and clears the destination word if overflow occurs.
- `process_color_components`: Clears a global variable, checks another global variable for zero, and processes data from a table.
- `handle_audio_dma_and_countdown_timer`: Tests a global word at offset 1CC30, then calls an audio start routine with d0 set to 3.
- `handle_movement_and_collision`: Manages movement calculations and collision detection logic for game objects.
- `check_audio_channel_bounds_and_queue`: Adds 8 to two input coordinates in d0 and d1, then loops once over a single audio channel entry.
- `advance_scroll_offset_and_call_handler`: Reads a global long at offset 4176 and exits if it is negative, if a flag at offset 34E4 is nonzero, or if the value is at least an address.
- `read_input_and_update_state`: Reads the fire button status from a hardware register, computes a grid index from two coordinate values, and handles three cases based on game state: spawning an object, clearing specific bits in a table entry, or decrementing a counter.
- `update_display_page_pointers`: Updates three 8-byte display page descriptors at a global pointer, selecting source bitmap data based on a mode variable and a secondary state flag.
- `fill_sprite_data_block`: Writes a series of 16-bit values to a memory buffer, including fixed values and word pairs derived from a global data structure.
- `append_sprite_records`: Reads a pointer from a global variable and loops twice, each time reading a 32-bit value from a table at 16-byte strides.
- `write_indexed_word_pairs_to_buffer`: Writes interleaved word pairs from a source table to an output buffer, advancing a counter and pointer through each iteration.
- `set_sprite_dimensions`: Stores four word values (38, 38, 48, 32) at offsets 6, 10, 14, and 18 of the structure pointed to by a global pointer.
- `set_sprite_dimensions_and_fill`: Stores four word values (40, 40, 56, 32800) at offsets 6, 10, 14, and 18 of the structure pointed to by a global pointer.
- `fill_display_entries`: Loops three times writing pairs of words into the buffer pointed to by a1, starting at offset 224.
- `check_collision`: Examines tile-based collision data to determine if an object interacts with terrain, updating a movement direction flag based on terrain properties before returning.
- `check_collision_and_update`: Processes collision data for a display entry by iterating through linked list records, checking address ranges and type bits, updating collision status variables, and performing conditional operations based on bit flags.
- `process_sprite_collisions`: Iterates through a grid of sprite entries, checking for collisions based on specific bit conditions and interaction rules, then updates sprite states and global counters accordingly.
- `process_collision_data`: Processes collision detection data by iterating through a table of words, checking bit conditions, and updating global variables based on comparisons between word values and memory locations.
- `update_scroll_speed`: Reads a status word from a global pointer, extracts speed and direction information, updates a scroll position with a calculated value, and manages a global counter and audio queue.
- `clear_and_count_words`: Clears specific bits in a table of words while counting iterations, then copies a global value to another global location.
- `update_tile_flags`: Reads tile data from a buffer, checks if specific bit conditions are met, and modifies flags in the tile data structure.
- `frag_moveq_ori_bra`: Short code fragment that loads 1 into d3, then loads 0 into d6, then merges 4 into the memory at a2, then jumps to another point in the code.
- `count_matching_words_compare`: Iterates over eight groups of nineteen 16-bit words, counting words that have both bit 3 and bit 5 set.
- `update_animation_state`: Updates animation state variables based on frame counters and conditional flags, modifying values in a data structure through pointer operations.
- `read_joystick_direction_state`: Reads the JOY1DAT register, computes a Gray-code transition mask by shifting and XORing, then tests specific bits to determine directional input.
- `advance_pseudo_random_generator`: Loads a 32-bit global seed, doubles it, XORs with a constant if the high bit was set or result is zero, stores back to the global, then divides the low word by the value in d1 and returns the remainder in the high word of d0.
- `pack_coordinates_into_structure_bytes`: Adds 137 to d0 and 52 to d1, combines with d2, then stores the resulting values as individual bytes at offsets 0, 1, 2, and 3 of the structure pointed to by a0, packing carry bits from additions into specific bit positions of byte 3.
- `pack_coordinates_and_set_flag_word`: Adds 137 to d0 and 52 to d1, combines with d2, stores the resulting bytes at offsets 0 through 3 of the structure in a0 with carry bits packed into byte 3, then copies the longword at offset 0 to offset 72 and sets bit 7 of that copy.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 303 to d0, then copies 64 to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 106 to a fixed memory address, then returns.
- `initialize_two_entry_structures`: Loops twice, each iteration copying a longword from a source table to offset 4 of a destination structure, writing 32767 at offset 14, storing an incrementing counter (starting at 50, step 50) at offset 8, and writing -30 at offset 2, advancing the destination pointer by 16 bytes each pass.
- `validate_and_process_map_entry`: Validates a map entry by checking bit conditions and specific values, then calls a processing routine if conditions are met.
- `finalize_list_entry_and_accumulate_delta`: Reads a global pointer to a word, sets bit 7 of its low byte and writes it back, stores -1 to another global, clears the pointer global, then if bit 5 was set computes the difference between two globals and adds that difference to a third accumulator global.
- `process_map_tile`: Processes a map tile by checking specific bit flags and conditionally updating multiple global variables with computed values before returning.
- `blit_visible_map_region_with_bltcon`: Configures blitter registers for full-word masking and calls multiple blitting routines with computed source offsets.
- `blit_four_rows_from_source_map`: Reads a signed offset from a table indexed by d2, skips if negative, otherwise loads a base address from a global, computes a chip-memory source pointer, then loops four times writing BLTAPTH, BLTDPTH, and BLTSIZE registers to copy 1025 words per row with source stride 10240 and destination stride 5760, calling another routine to wait for blitter completion.
- `blit_full_screen_region_in_loops`: Sets up blitter registers for screen-sized operations and executes nested loops to configure and call blitting routines.
- `blit_four_rows_from_dual_sources`: Reads a global base address, sets BLTAPTH to it and BLTBPTH to base plus 128, sets both BLTCPTH and BLTDPTH to the destination in a0, writes BLTSIZE as 514 words, then loops four times advancing source pointers by 32 bytes and destination by 5760 bytes, calling another routine to wait for blitter completion each iteration.
- `fill_display_buffer_from_pattern_table`: Loops four times over a global pattern table at offset 3 plus an outer counter, reading one byte per entry and writing it 37 times consecutively into a destination buffer pointed to by a global plus an offset in d5.
- `scatter_pattern_bytes_to_display_buffer`: Loads a global pattern table pointer into a4, optionally calls another routine if d0 exceeds 30, adjusts the source pointer based on whether d0 is between 15 and 30, then computes four destination pointers spaced 2240 apart from a global base plus offset 81 plus d0.
- `or_combine_four_bitmaps`: Combines four source bitmaps into a destination by OR-ing four longwords per iteration across three separate loops.
- `build_animation_entry_table`: Iterates over a 9-by-20 grid of word entries read from a global data pointer, and for each negative entry stores an incrementing offset, a computed source address derived from the negated value, and clears two adjacent words in a 12-byte output record.
- `blit_animation_frames_via_blitter`: Configures the blitter for full-word masking and OR mode, then walks a linked list of animation entries, decrementing a countdown per entry.
- `initialize_and_load_screen_data`: Copies a memory address to two globals with an offset, clears longwords at the base address, then processes input from hardware registers.
- `blit_sprite_with_mode_select`: Configures the blitter for full-word masking and OR mode, then checks a global flag to choose between two sets of blitter modulo values, source table pointers, line increments, and control words.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bclr.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 0 into d0, then merges 10 into d0, then merges 20 into d0, then merges 30 into d0, then merges 128 into d0, then merges 138 into d0, then merges 148 into d0, then merges 158 into d0.
- `initialize_game_state`: Swaps two global pointers, stores a pointer to a data block and sets a countdown counter to 20, then calls several initialization routines.
- `process_joystick_input_2`: Reads joystick data from a hardware register, compares it with a stored previous value, and updates byte values in a table based on edge detection of direction changes.
- `update_scroll_position_and_wrap`: Adds a velocity word to a position accumulator, then checks whether the result falls within a range bounded by 148 and 188; if so it reverses the velocity and sets a direction flag.
- `frag_move_moveq_jsr_rts`: Short code fragment that copies 1 to a fixed memory address, then loads 0 into d0, then calls another routine, then returns.
- `setup_level_data`: Clears a global word, calls a grid-counting routine with index 1, sets several global words to specific values (1, 0, 0, 8, and 7), then loads two text pointers from a table into registers d0 and d1 along with a source address in a1 and a destination buffer in a0, and calls a text-rendering routine before returning.
- `read_keypad_input`: Reads a byte from the CIAA serial data register and processes keypad scancodes to update a global variable.
- `read_joystick_and_cycle_char`: Reads the joystick port data register, detects direction changes via bit comparison, and on a rightward transition increments a character code stored through a global pointer, wrapping from 'Z' back to 'A'. On a leftward transition it decrements the character with the same wrap-around.
- `update_score_display`: Updates a score display by converting a numeric value into a string representation and storing it in a global buffer, then processes a list of score-related data entries.
- `render_score_list`: Clears a global word, calls a grid-counting routine, then renders a header line from a table while processing score data and rendering digits in reverse order.
- `display_copyright`: Clears a global word, calls a grid-counting routine, then loads two text pointers from a table and renders them at two positions by calling a text-rendering routine with different coordinate globals.
- `update_background_layers`: Clears a global word, writes initial color values to four chip-memory slots, calls a grid-counting routine, then reads the VHPOSR register to compute a scroll value stored in a global variable.
- `update_gear_states`: Processes gear state information by reading from a table and comparing with masked values, updating global variables based on the comparison results.
- `process_joystick_input`: Reads joystick data from a hardware register, compares it with a stored previous value, and updates byte values in a table based on edge detection transitions.
- `frag_movem_addq_move_jsr_rts`: Short code fragment that saves registers on the stack, then adds 1 to d1, then copies a fixed memory address to d2, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to d2, then calls another routine, then returns.
- `frag_clr_moveq_cmp_bne_bsr_addq_rts`: Short code fragment that clears d1, then loads 1 into d0, then compares d1 with a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then calls another routine, then adds 1 to d1, then compares d1 with 5, then branches if the last result was not zero, then returns.
- `blit_four_rows_to_screen`: Configures blitter registers for screen rendering by computing source and destination addresses from global variables and a lookup table, then performs four blitter operations.
- `initialize_level_one_state`: Clears 8000 longs of chip memory to zero, copies a level data block into the screen buffer via a blit helper, computes two ASCII digit characters from a global counter with wraparound at 57, sets two word globals to 11 and 2, calls a setup routine and a sprite blit routine, then busy-waits in two loops polling bit 7 of CIAA_PRA for a fire-button press before storing a pointer into a structure at offset 50.
- `clear_and_load_level`: Clears 8000 longwords starting at a global chip-memory pointer to zero, calls a loading routine, then calls three sub-routines that set up bitmaps and blit data using pointers from global variables.
- `execute_sprite_commands`: Executes sprite-related commands in three sequential loops, each iterating a different number of times while calling setup routines and issuing audio DMA requests.
- `initialize_scene_data`: Initializes scene data by calling setup routines, saving and clearing a global word, copying pointers to structures, then restoring the saved value before making additional calls.
- `blit_copper_list_repeatedly`: Sets up blitter registers with specific mask and mode values, loads a pointer from a table indexed by a global value, and calls a blit helper routine in a loop.
- `frag_move_subq_bsr_adda_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then subtracts 1 from d1, then calls another routine, then adds 4 to a0, then loops back while counting down d1, then returns.
- `blit_tiles_with_mask_select`: Reads a word value from memory, optionally modifies it based on a flag, computes blitter configuration values, and performs multiple blitter operations with varying parameters.
- `blit_full_screen_buffer`: Calls a loader routine, copies a level data block into the screen buffer via a helper, then configures the blitter with full masks, zero modulo values, BLTCON0 of 2544, and a size word of 51238 to copy the entire chip-memory screen buffer in one operation, waits for completion, and stores a pointer at offset 50 of a global structure.
- `initialize_game_round`: Clears a large screen buffer, loads sound files from disk, initializes three random slot positions, and enters a main loop polling CIAA_PRA for joystick input while updating slot reel positions with countdown timers.
- `handle_fire_button_input`: Checks if a global word value is negative and returns immediately if so, otherwise reads the joystick/mouse fire button status from CIAA_PRA and returns without further action.
- `frag_addi_andi_cmp_bne_moveq_rts`: Short code fragment that adds 16 to d0, then masks d0 with 65504, then compares d0 with 192, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_addq_cmpi_blt_subi_rts`: Short code fragment that adds 4 to the memory at a4, then compares the memory at a4 with 192, then branches if the comparison was less, then subtracts 192 from the memory at a4, then returns.
- `frag_move_btst_beq_bne_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then returns.
- `fill_command_list_with_pattern`: Loops 400 times calling a sprite blit helper, increments a global counter that wraps at 13, computes a pattern value from the counter's absolute value through bit shifts and OR operations, then stores the result.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then returns.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies 31 to d0, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_move_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 384 to d1, then copies 7 to d0, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `render_block_sequence`: Performs a busy-wait loop, saves registers, loads a table address, calls a rendering routine, and executes a final loop decrementing a counter until zero.
- `blit_four_rows_from_chip_base`: Configures blitter registers for transferring data from a chip memory location to a fixed destination, sets up four blitter operations with specific parameters and calls the blitter wait routine.
- `blit_four_rows_to_indexed_dest`: Configures blitter registers for transferring data from a chip memory location to an indexed destination, sets up four blitter operations with specific parameters and calls the blitter wait routine.
- `blit_sprite_with_audio_trigger`: If the input in d0 equals 5 and a global flag is zero, sets the flag to 1 and calls an audio DMA request routine; otherwise clears the flag.
- `blit_four_rows_wide`: Configures and executes four blitter transfers, each moving a wide block of data from a source address plus offset 1280 to a destination address plus 32, with specific blitter control settings and incrementing the source address by 8000 each iteration.
- `blit_four_blocks_to_screen`: Configures the blitter with AMOD 4, DMOD 36, BLTCON0 2544, and a source address from a table indexed by d0 shifted left by 2 plus an offset of 15392.
- `draw_lives_score_and_coins`: Converts three global word values and one more into two-digit ASCII pairs by dividing by 10 and adding the character zero, stores them into label buffers near strings for LIVES and SCORE. Also converts a large score value by dividing by 1000 and extracting individual digits via repeated division by 10 in a loop.
- `draw_grid_and_word_labels`: Loops eight times drawing strings from a table of pointers at incrementing column positions spaced 17 pixels apart.
- `draw_coin_count_display`: Converts a global word value into two ASCII digit characters by dividing by 10 and adding the character zero, storing them into a buffer.
- `blit_four_rows_from_word_table`: Saves register values on the stack, configures blitter registers for data transfer, loads a destination address from a word table indexed by input value, and performs four blitter operations.
- `blit_four_rows_from_low_offset`: Configures the blitter with full masks, AMOD 8, DMOD 36, BLTCON0 2544, sourcing from a global chip-memory pointer plus offset 22.
- `blit_tiles_from_offset_table`: Configures the blitter for a copy with full word masks, destination modulo 36, and control register 2544.
- `draw_string_with_inversion`: Computes a screen position from row and column inputs scaled by 40 pixels per cell, then reads characters from a null-terminated string in a0.
- `blit_string_with_bitmask`: Computes a screen position from row and column inputs scaled by 40 pixels per cell, then reads characters from a null-terminated string in a0.
- `write_copper_list_from_global`: Loops three times writing pairs of 16-bit values to a copper list buffer pointed to by a1.
- `swap_and_write_copper_list`: Swaps two global 32-bit pointers, then loops twice writing pairs of 16-bit values to a copper list buffer.
- `queue_audio_dma_request`: Compares an input pointer in a1 against two global bounds; if it is greater than the current pending pointer and at least the lower bound, it stores the pointer and channel number globally.
- `start_pending_audio_dma`: Checks that a pending audio pointer exists and no other is already active, then copies length, period, and volume fields from the structure into the appropriate AUD0 channel registers scaled by the channel number.
- `frag_movem_movea_moveq_lsl_move_rts`: Short code fragment that saves registers on the stack, then copies an address to a2, then loads 1 into d2, then shifts d2 left by d0, then shifts d0 left by 4, then copies an address to an indexed entry from a2, then copies 1 to an indexed entry from a2, then restores saved registers from the stack, then returns.
- `reset_audio_and_find_max_sample`: Initializes three volume globals to 64, clears two other globals, then scans 127 bytes from offset 952 of a data structure to find the maximum byte value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then copies 7 to a fixed memory address, then returns.
- `update_gear_works_state_2`: Processes gear-related data based on input values and updates state variables accordingly, including handling increment/decrement operations.
- `update_gear_works_state`: Processes gear-related data based on input values and updates state variables accordingly, including handling increment/decrement operations.
- `update_timer_and_state`: Extracts a 12-bit value from a word at offset 0 of a structure, stores it at offset 24, and compares it against a value at offset 16.
- `update_gear_state`: Processes gear-related data based on input values and updates state variables accordingly, including handling increment/decrement operations and boundary checks.

### Gear Works (1992)(Hollyware)[cr2].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
