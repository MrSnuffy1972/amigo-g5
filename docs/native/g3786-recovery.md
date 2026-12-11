# Game 3786 (GearWorks v1.0): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03786). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2030635 top-level bytes in 154 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 569 of 569 named (0 author symbols), 569 of 569 described (221 by rule, 192 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 4624 of 4624 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 53176 bytes, 211 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11498 of 11498 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 396277 |
| code | 44248 |
| data | 1590053 |
| padding | 57 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 150 | 7 |
| GEARWORKS | 1 | 5942 | 156 |
| cw | 3 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 747 | 55 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 638 | 62 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 751 | 30 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 18 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 151 | 45 |
| OSEmu.400 (raw code file, load address unknown) | 1 | 2323 | 211 |
| fine1.bmap#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- GearWorks_v1.0/GearWorks_v1.0.hdf: hard-disk image (AmigaDOS OFS, 2304 blocks): its filesystem parses and all 108 files in it are byte-identical to the extracted tree GearWorks_v1.0_hdf, which is recovered file by file; no block outside the filesystem holds data
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/LOADER.BMAP: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (16288 -> 32032 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/Pisa.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5016 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/arena.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2932 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/bigbang.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3148 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/bricks.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (13104 -> 40992 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/bricks1.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (11784 -> 40992 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/castello.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4116 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/cina.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3428 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/eiffel.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2904 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine1.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7532 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine10.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5660 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine11.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4792 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine12.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (7028 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine13.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10036 -> 19216 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine2.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4192 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine3.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4796 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine4.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (6092 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine5.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3500 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine6.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4704 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine7.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5424 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine8.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5576 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine9.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (5680 -> 20752 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/icons.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4128 -> 40992 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/incas.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2928 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/liberta.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3628 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/logo.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (2388 -> 8960 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.game: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (35456 -> 64484 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.game1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (35196 -> 56176 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.game2: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (36904 -> 51904 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.gameover: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10260 -> 14208 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.intro: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (37892 -> 51064 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.progetto: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (14224 -> 20048 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/mod.slot: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (8892 -> 21708 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/panel.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1848 -> 8960 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/partenon.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3224 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/pzarossa.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3820 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/sfinge.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4396 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/sidney.bmp: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3264 -> 32000 bytes)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/slot.bmap: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3608 -> 15392 bytes)
- 36 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 253 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/OSEmu.400: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- GearWorks_v1.0/GearWorks_v1.0_hdf/GearWorks/data/fine1.bmap#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 jump target
- 1 never-loaded region(s), 20752 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `read_keypad_input` (GEARWORKS): Reads a byte from the CIAA serial data register and processes keypad scancode values into decimal digits stored in a global variable. Kind: keypad input validation. Pass path: The routine processes keypad input and validates it against a known sequence. When the correct sequence is entered (as indicated by the loop checking `_u1__d0_1AD1E` against `u1__d0_1AD04`), it sets `_u1__d0_1B502 = 0xb` and `_u1__d0_1B504 .
- `update_score_and_check_completion` (runtime segment an address): Updates a score value by multiplying it by ten and adding a digit, then performs bitwise operations on memory regions. Kind: checksum trap. Pass path: The routine updates score and checks completion; on success, it continues execution and eventually calls u5__sub_1016() with specific values in registers, indicating a valid checksum or code verification has occurred..

## Functions


### game.slave

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `initialize_audio_and_dma`: Initializes audio channels by clearing volume and length registers, sets up DMA control register, and performs several memory operations including loading library handles and calling initialization routines.
- `halt_in_infinite_loop`: Loops forever with no exit.
- `decode_bitstream_data`: Processes compressed data by reading bits from a stream, performing bitwise operations, and writing decoded bytes to a destination buffer based on control values.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_and_xor_loop`: Performs a bitwise right shift operation on a value while decrementing a counter, and continues shifting until the counter reaches zero.
- `push_return_and_branch`: Pushes the constant 5 onto the stack, branches to a location a short distance ahead, and then, using the value read from a fixed offset of the program counter, pushes the return address and adjusts it by four before returning.

### GEARWORKS

- `initialize_system_resources`: Sets up library handles, configures hardware registers, and manages memory allocation for graphics while performing various setup operations including enabling DMA channels.
- `loop_level_cycle`: Iterates through up to twelve entries by incrementing a global index, loading target values from a table into another global variable, and repeating until the counter matches the target.
- `initialize_game_state`: Initializes various global variables related to game state, input handling, and screen rendering.
- `filter_and_store_records`: Reads longwords from a buffer until it encounters a sentinel value of -2, then filters those whose upper 16 bits fall within a specific range and stores their pointers and lower words into a global output table.
- `frag_lea_tst_blt_movea_move_bra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at a1, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 (advancing a1) to the memory at a0, then jumps to another point in the code, then returns.
- `frag_movea_lea_lsl_move_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then copies an indexed entry from a1 to the memory at an offset from a0 (2 times in a row), then returns.
- `copy_word_table_and_lookup`: Copies 16 consecutive words from a buffer pointed to by a global pointer into a fixed destination table, then reads a global index, multiplies it by 6, and uses that offset to copy one longword and one word into additional global locations.
- `fill_interleaved_word_pairs`: Writes interleaved pairs of words into two separate destination buffers pointed to by global pointers, where each pair consists of a sequential counter starting at 384 and incrementing by 2, paired with a word read from a shared source table.
- `frag_tst_beq_clr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_move_andi_bne_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then returns.
- `frag_move_cmpi_bne_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was not zero, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movem_movea_adda_bsr_rts`: Short code fragment that saves registers on the stack, then copies a1 to a0, then adds d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `decode_compressed_stream`: Reads packed data from a bit stream using helper routines that refill a bit buffer and extract variable-length codes, decoding literal bytes by reading 8 bits at a time or back-references by reading distance and length codes then copying bytes from an earlier position in the output buffer.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `load_map_data_file`: Constructs a filename from two global byte values offset by decimal 97 and 48 respectively, opens the file via dos.Open with mode 1005, reads it in two chunks of 3206 and 1280 bytes into two separate buffers, then closes the file.
- `load_panel_bitmaps`: Opens a bitmap file via dos.Open with mode 1005, reads 1848 bytes into a global buffer pointer, closes the file, and calls another routine to process the loaded data at that buffer.
- `load_clock_bird_bitmaps`: Sequentially opens three bitmap files via dos.Open with mode 1005, reading 6176 bytes at offset 0, 3072 bytes at offset 6176, and 6144 bytes at offset 9248 into a single global buffer pointer, closing each file after reading.
- `load_indexed_data`: Reads file names from a table using an index, opens each file, reads specific amounts of data into a buffer at different offsets, and closes the file.
- `load_indexed_level_data`: Uses a global index shifted left by 2 to look up a filename from one table and a size from another, opens the file via dos.Open with mode 1005, reads that many bytes into a global buffer, closes the file, and calls another routine to process the data.
- `load_preservation_data`: Opens a data file via dos.Open with mode 1005, reads it in two chunks of 3206 and 1280 bytes into two separate global buffers, then closes the file.
- `load_logo_bitmap`: Opens a file named Logo.bmap via dos.Open with mode 1005, reads 2388 bytes into a global buffer, then closes the file and calls another routine to process the data.
- `open_read_and_process_file`: Reads a filename pointer from a table indexed by a global counter, calls dos.Open with mode 1005 to open it, then reads up to 41000 bytes into a buffer via dos.Read and closes the file with dos.Close.
- `frag_moveq_move_divu_swap_ext_lsl_addi`: Short code fragment that loads 0 into d1, then copies a fixed memory address to d1, then divides d1 by 3 (unsigned), then swaps the halves of d1, then sign-extends d1, then shifts d1 left by 3, then adds 3914 to d1, then copies d1 to a2.
- `load_file_into_buffer`: Opens the file whose path is pointed to by the first field of the parameter structure in a2 with read access (mode 1005), reads up to 65000 bytes into a global buffer, and closes the file handle stored in a global variable.
- `load_large_data_block`: Opens a file whose name is passed in register d1 via dos.Open with mode 1005, reads 36694 bytes into a global buffer, then closes the file without any post-processing call.
- `load_indexed_data_with_pointer`: Uses a global index shifted left by 2 to look up a filename from one table and a size from another, stores a pointer from a third table into a global variable, opens the file via dos.Open with mode 1005, reads that many bytes into a global buffer, closes the file, and calls another routine to process the data.
- `load_loader_bitmap`: Opens a file named Loader.bmap via dos.Open with mode 1005, reads 16288 bytes into a global buffer, then closes the file and calls another routine to process the data.
- `initialize_graphics_buffers`: Allocates memory for multiple graphics-related data structures and initializes them with predefined word sequences, setting up copper list buffers and sprite configuration data.
- `free_memory_and_close_libraries`: Checks multiple global pointers for null values, frees memory blocks of various sizes using exec.FreeMem, and closes library handles using exec.CloseLibrary.
- `fill_display_word_list`: Loops a number of times given by d0, writing four words per iteration into the buffer at a1: an accumulated value from d3 shifted left by 8 plus 1, the constant -256, the constant 384, and a running total from d1.
- `frag_move_btst_beq_movea_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 3 of d0, then branches if the last result was zero, then copies a fixed memory address to a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `frag_movea_move_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to the memory at an offset from a0 (3 times in a row), then returns.
- `update_sprite_position_and_swap_list`: Calls a blit routine, then computes a destination offset from the constant 319 by extracting nibbles and doubling, storing it into a global word at offset 6154.
- `blit_four_screen_strips`: Configures the blitter for a full-width copy with both A and D modulo set to 42, then loops four times copying from a source pointer derived from a global base plus offset 38 to a destination offset 4 bytes ahead.
- `initialize_grid_processing`: Clears two global words, computes two pointers into separate tables by multiplying the input in d0 by 36 and storing them as globals, then calls two subroutines.
- `initialize_audio_channels_and_start_dma`: Loops twice over a channel table starting at a global address, setting the word at offset 14 to 32767 and clearing the word at offset 8 in each 16-byte entry.
- `render_frame_with_blitter`: Updates camera scroll offsets, computes parallax positions for three layers from a global scroll value, then performs multiple blit passes to compose the visible screen from bitmap sources and tile-map data using custom modulo and mask settings.
- `frag_movea_move_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then calls another routine, then returns.
- `blit_screen_with_descriptor`: First blits four strips from a fixed chip-memory source to a destination derived from a global base plus offset 440.
- `blit_indexed_screen_pair`: Configures the blitter for a full-width copy with A modulo 28 and D modulo 36, then loops four times.
- `blit_tiled_screen_regions`: Configures blitter registers with specific modulo values and runs a nested loop structure that iterates twice in the outer loop and four times in the inner loop, performing screen blitting operations with calculated source and destination addresses.
- `frag_moveq_move_movea_adda`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then copies a fixed memory address to a0, then adds 808 to a0, then copies 0 to d4.
- `blit_tiled_screen_grid`: Configures the blitter with A modulo 18 and D modulo 38, then runs a nested loop: the outer loop iterates d4 times and the inner loop four times.
- `frag_movea_adda_move_lsr_bra`: Short code fragment that copies a fixed memory address to a0, then adds 1876 to a0, then copies a fixed memory address to d0, then shifts d0 right by 1, then jumps to another point in the code.
- `copy_table_entries_in_pairs`: Loads a table pointer from a global variable, adds an offset to it, reads a word value from another global variable, then calls a routine twice with different parameters to copy table entries.
- `copy_two_table_entries`: Divides d0 by 10 to get a quotient and remainder, then calls another routine twice: first with a source pointer from a table indexed by the quotient, copying to the address in a0, then with a source indexed by the remainder, copying to a0 plus 1.
- `frag_moveq_move_adda_dbra_rts`: Short code fragment that loads 3 into d3, then loads 7 into d2, then copies the memory at a1 to the memory at a0, then adds 40 to a0, then adds 10 to a1, then loops back while counting down d2, then adds 1920 to a0, then loops back while counting down d3, then returns.
- `frag_move_rts`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 8340 to a fixed memory address, then copies 49184 to a fixed memory address, then copies 80 to a fixed memory address, then returns.
- `restore_saved_interrupt_state`: Writes back the interrupt-control value saved earlier and then writes the enable bits to the interrupt control register again.
- `handle_interrupt_and_update`: Reads a hardware register, checks a global variable for zero, and updates a table entry with a value from another global variable when the check passes.
- `add_and_clamp_words`: Adds corresponding words from two memory locations, clamps the result to a maximum of 64, and clears the destination word if overflow occurs.
- `process_color_components`: Clears a global variable, checks another global variable for zero, and processes data from a table.
- `handle_audio_dma_and_countdown_timer`: Tests a global word at offset a fixed address, then calls an audio start routine with d0 set to 3.
- `update_movement_state`: Updates position accumulators and handles velocity changes for game objects, including collision detection and animation state modifications.
- `check_audio_channel_bounds_and_queue`: Adds 8 to two input coordinates in d0 and d1, then loops once over a single audio channel entry.
- `advance_scroll_offset_and_call_handler`: Reads a global long at offset 16704 and exits if it is negative, if a flag at offset 13486 is nonzero, or if the value is at least an address.
- `process_input_and_update_state`: Reads CIAA_PRA for fire button status, computes a grid index from two coordinate globals, and handles three cases based on game state: spawning an object at a computed position with a timer of 50, clearing bit 7 or bits 3-4 in a table entry and decrementing a counter, or calling routines for collision and animation.
- `update_display_page_pointers`: Updates three 8-byte display page descriptors at a global pointer, selecting source bitmap data based on a mode variable and a secondary state flag.
- `fill_buffer_with_word_pairs`: Writes a series of word pairs into a buffer starting at an address stored in a global variable.
- `append_indexed_word_records`: Reads a pointer from a global variable and loops twice, each time reading a 32-bit value from a table at 16-byte strides.
- `write_indexed_word_pairs_to_buffer`: Loops over a counter in d1, advancing a source pointer in a2 by 16 bytes each iteration.
- `set_sprite_dimensions_and_fill_entries`: Stores four word values (38, 38, 48, 32) at offsets 6, 10, 14, and 18 of the structure pointed to by a global pointer.
- `set_sprite_dimensions_and_fill_entries_2`: Stores four word values (40, 40, 56, 32800) at offsets 6, 10, 14, and 18 of the structure pointed to by a global pointer.
- `fill_display_entries_from_pointer`: Loops three times writing pairs of words into the buffer pointed to by a1, starting at offset 224.
- `check_collision`: Examines tile-based collision data to determine if an object interacts with terrain, updating a movement direction flag based on terrain properties before returning.
- `check_sprite_collisions`: Examines sprite collision data for a given tile entry, testing target addresses within a specific range for matching type and flag bits, and updates collision status based on bit patterns.
- `process_sprite_collisions`: Iterates through a grid of sprite entries, checking for collisions based on specific bit patterns and interaction rules, then updates sprite states accordingly.
- `process_tile_data_3`: Processes tile data by clearing specific bits in a word array and updating global variables, looping through predefined counts to handle multiple iterations.
- `process_input_and_update_scroll`: Reads a 16-bit status word from a global pointer, checks its lower two bits for activity and bit 3 for direction, then selects a speed value based on the byte at offset one of that word.
- `process_tile_data_2`: Processes tile data by clearing specific bits in a word array and updating global variables, looping through predefined counts to handle multiple data entries.
- `process_tile_flags`: Reads tile data from a buffer, checks conditions on tile flags, and modifies specific bits in the tile data based on comparisons.
- `frag_moveq_ori_bra`: Short code fragment that loads 1 into d3, then loads 0 into d6, then merges 4 into the memory at a2, then jumps to another point in the code.
- `count_matching_words_compare`: Iterates over eight groups of nineteen 16-bit words (stride of 74 words between group starts) read through a pointer from a global variable, counting words that have both bit 3 and bit 5 set.
- `update_animation_state`: Updates animation-related state variables including counters and flags based on conditional checks, then performs arithmetic operations on coordinates before returning.
- `read_joystick_direction_state`: Reads the JOY1DAT register, computes a Gray-code transition mask by shifting and XORing, then tests specific bits to determine directional input.
- `advance_pseudo_random_generator`: Loads a 32-bit global seed, doubles it, XORs with a constant if the high bit was set or result is zero, stores back to the global, then divides the low word by the value in d1 and returns the remainder in the high word of d0.
- `pack_coordinates_into_structure_bytes`: Adds 137 to d0 and 52 to d1, combines with d2, then stores the resulting values as individual bytes at offsets 0, 1, 2, and 3 of the structure pointed to by a0, packing carry bits from additions into specific bit positions of byte 3.
- `pack_coordinates_and_set_flag_word`: Adds 137 to d0 and 52 to d1, combines with d2, stores the resulting bytes at offsets 0 through 3 of the structure in a0 with carry bits packed into byte 3, then copies the longword at offset 0 to offset 72 and sets bit 7 of that copy.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 303 to d0, then copies 64 to the memory at a0 (advancing a0), then loops back while counting down d0, then copies 106 to a fixed memory address, then returns.
- `initialize_two_entry_structures`: Loops twice, each iteration copying a longword from a source table to offset 4 of a destination structure, writing 32767 at offset 14, storing an incrementing counter (starting at 50, step 50) at offset 8, and writing -30 at offset 2, advancing the destination pointer by 16 bytes each pass.
- `validate_and_queue_audio`: Validates audio-related data conditions and queues audio DMA requests when conditions are met, updating global pointers and calling another routine with specific parameters.
- `finalize_list_entry_and_accumulate_delta`: Reads a global pointer to a word, sets bit 7 of its low byte and writes it back, stores -1 to another global, clears the pointer global, then if bit 5 was set computes the difference between two globals and adds that difference to a third accumulator global.
- `check_and_update_map_entry`: Checks map entry conditions, updates global variables related to map coordinates, and sets up a data structure for blitting operations when validation passes.
- `blit_visible_map_region_with_bltcon`: Reads row and column coordinates from globals, clears bit 6 of the current map entry, then configures BLTCON0 to 2544 with full-word masking and calls a blit subroutine four times at computed source offsets.
- `blit_four_rows_from_source_map`: Reads a signed offset from a table indexed by d2, skips if negative, otherwise loads a base address from a global, computes a chip-memory source pointer, then loops four times writing BLTAPTH, BLTDPTH, and BLTSIZE registers to copy 1025 words per row with source stride 10240 and destination stride 5760, calling another routine to wait for blitter completion.
- `blit_full_screen_region_in_loops`: Configures BLTCON0 to 2544 with full-word masking, then runs a triple-nested loop (8 outer iterations by 19 inner by 3 innermost) that sets BLTAPTH from a table entry plus offset, BLTDPTH to the destination in a0, and BLTSIZE to 1025, calling a blit helper each time.
- `blit_four_rows_from_dual_sources`: Reads a global base address, sets BLTAPTH to it and BLTBPTH to base plus 128, sets both BLTCPTH and BLTDPTH to the destination in a0, writes BLTSIZE as 514 words, then loops four times advancing source pointers by 32 bytes and destination by 5760 bytes, calling another routine to wait for blitter completion each iteration.
- `fill_display_buffer_from_pattern_table`: Loops four times over a global pattern table at offset 3 plus an outer counter, reading one byte per entry and writing it 37 times consecutively into a destination buffer pointed to by a global plus an offset in d5.
- `scatter_pattern_bytes_to_display_buffer`: Loads a global pattern table pointer into a4, optionally calls another routine if d0 exceeds 30, adjusts the source pointer based on whether d0 is between 15 and 30, then computes four destination pointers spaced 2240 apart from a global base plus offset 81 plus d0.
- `or_combine_four_bitmaps`: Combines four source bitmaps into a destination by OR-ing four longwords per iteration across three separate loops.
- `build_animation_entry_table`: Iterates over a 9-by-20 grid of word entries read from a global data pointer, and for each negative entry stores an incrementing offset, a computed source address derived from the negated value, and clears two adjacent words in a 12-byte output record.
- `blit_animation_frames_via_blitter`: Configures the blitter for full-word masking and OR mode, then walks a linked list of animation entries, decrementing a countdown per entry.
- `initialize_and_load_screen_data`: Copies a global chip-memory address to two other globals with an offset of 11520 bytes added to the second, then clears 5760 longwords at that base address in a loop.
- `blit_sprite_with_mode_select`: Configures the blitter for full-word masking and OR mode, then checks a global flag to choose between two sets of blitter modulo values, source table pointers, line increments, and control words.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bclr.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_ori`: Short code fragment that merges 0 into d0, then merges 10 into d0, then merges 20 into d0, then merges 30 into d0, then merges 128 into d0, then merges 138 into d0, then merges 148 into d0, then merges 158 into d0.
- `swap_pointers_and_init`: Swaps two global pointers, stores a pointer to a data block and sets a countdown counter to 20, then calls several initialization routines.
- `process_joystick_input_3`: Reads joystick data from a hardware register, compares it with a stored previous value, and updates byte values in a table based on edge detection of direction changes.
- `update_scroll_position_and_wrap`: Adds a velocity word to a position accumulator, then checks whether the result falls within a range bounded by 148 and 188; if so it reverses the velocity and sets a direction flag.
- `frag_move_moveq_jsr_rts`: Short code fragment that copies 1 to a fixed memory address, then loads 0 into d0, then calls another routine, then returns.
- `clear_and_set_globals`: Clears a global word, calls a grid-counting routine with index 1, sets several global words to specific values (1, 0, 0, 8, and 7), then loads two text pointers from a table into registers d0 and d1 along with a source address in a1 and a destination buffer in a0, and calls a text-rendering routine before returning.
- `read_keypad_input`: Reads a byte from the CIAA serial data register and processes keypad scancode values into decimal digits stored in a global variable.
- `read_joystick_and_cycle_char`: Reads the joystick port data register, detects direction changes via bit comparison, and on a rightward transition increments a character code stored through a global pointer, wrapping from 'Z' back to 'A'. On a leftward transition it decrements the character with the same wrap-around.
- `insert_sorted_entry`: Inserts a new entry into a sorted table, shifts existing entries if necessary, and formats a numeric value into a text buffer for display.
- `render_high_score_list`: Clears a global word, calls a grid-counting routine, then renders a header line from a table.
- `display_copyright_screen`: Clears a global word, calls a grid-counting routine, then loads two text pointers from a table and renders them at two positions by calling a text-rendering routine with different coordinate globals.
- `update_background_layers`: Clears a global word, writes initial color values to four chip-memory slots, calls a grid-counting routine, then reads the VHPOSR register to compute a scroll value stored in a global variable.
- `validate_grid_pattern`: Checks if four grid values match corresponding pattern bits and updates global variables when all comparisons succeed.
- `process_joystick_input`: Reads joystick data, detects transitions, and modifies a byte in a table while clamping its value between 113 and 115.
- `frag_movem_addq_move_jsr_rts`: Short code fragment that saves registers on the stack, then adds 1 to d1, then copies a fixed memory address to d2, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to d2, then calls another routine, then returns.
- `frag_clr_moveq_cmp_bne_bsr_addq_rts`: Short code fragment that clears d1, then loads 1 into d0, then compares d1 with a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then calls another routine, then adds 1 to d1, then compares d1 with 5, then branches if the last result was not zero, then returns.
- `blit_four_rows_to_screen`: Configures the blitter to transfer four rows of data from a source address to a destination address, looping four times with specific parameters.
- `initialize_level_one_state`: Clears 8000 longs of chip memory to zero, copies a level data block into the screen buffer via a blit helper, computes two ASCII digit characters from a global counter with wraparound at 57, sets two word globals to 11 and 2, calls a setup routine and a sprite blit routine, then busy-waits in two loops polling bit 7 of CIAA_PRA for a fire-button press before storing a pointer into a structure at offset 50.
- `clear_chip_memory_and_load`: Clears 8000 longwords starting at a global chip-memory pointer to zero, then calls a loading routine and three sub-routines that set up bitmaps and blit data using pointers from global variables.
- `blit_sprite_commands`: Loops from zero to 95 inclusive, each iteration extracting the high nibble of the counter as a command index, calling a setup routine, then jumping through another routine.
- `load_and_initialize_scene`: Calls a routine, then opens a file using a path from a global structure pointer via another routine.
- `blit_copper_list_repeatedly`: Configures the blitter with full first-word mask, zero last-word mask, AMOD 2, CMOD 34, DMOD 34, and BLTCON1 0.
- `frag_move_subq_bsr_adda_dbra_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then subtracts 1 from d1, then calls another routine, then adds 4 to a0, then loops back while counting down d1, then returns.
- `blit_tiles_with_mask_select`: Reads a word from the address in a0, optionally subtracts 2 when a global flag is zero, and uses it to compute BLTCON0 and a destination pointer from a global base plus offsets scaled by the value.
- `blit_full_screen_buffer`: Calls a loader routine, copies a level data block into the screen buffer via a helper, then configures the blitter with full masks, zero modulo values, BLTCON0 of 2544, and a size word of 51238 to copy the entire chip-memory screen buffer in one operation, waits for completion, and stores a pointer at offset 50 of a global structure.
- `initialize_game_round`: Clears a large screen buffer, loads sound files from disk, initializes three random slot positions, and enters a main loop polling CIAA_PRA for joystick input and updating slot reel positions with countdown timers.
- `handle_fire_button_input`: Checks if a global word value is negative and returns immediately if so, otherwise reads the fire button status from CIAA_PRA and returns without further action.
- `frag_addi_andi_cmp_bne_moveq_rts`: Short code fragment that adds 16 to d0, then masks d0 with 65504, then compares d0 with 192, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_addq_cmpi_blt_subi_rts`: Short code fragment that adds 4 to the memory at a4, then compares the memory at a4 with 192, then branches if the comparison was less, then subtracts 192 from the memory at a4, then returns.
- `frag_move_btst_beq_bne_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was not zero, then returns.
- `fill_command_list_with_pattern`: Loops 400 times, each iteration calling a sprite blit helper, incrementing a global counter that wraps from 13 back to -13, then computing a pattern value by taking the absolute value of the counter, shifting and OR-ing it through three stages with shifts of 1, 4, and 4 bits, adding 2, and storing the result as a word into the command list buffer.
- `frag_move_btst_beq_rts`: Short code fragment that copies a fixed memory address to d0, then tests bit 7 of d0, then branches if the last result was zero, then returns.
- `frag_move_addq_dbra_rts`: Short code fragment that copies 384 to d1, then copies 31 to d0, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_movea_move_addq_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then copies 384 to d1, then copies 7 to d0, then copies d1 to the memory at a1 (advancing a1), then adds 2 to d1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `delay_then_render_block_sequence`: Executes a busy-wait loop decrementing from an address down to zero.
- `blit_four_rows_from_chip_base`: Sets up a blitter transfer from a source at a global chip-memory pointer plus offset 1454 to a fixed destination at another global pointer plus 32.
- `blit_four_rows_to_indexed_dest`: Configures the blitter with full masks, AMOD 44, DMOD 36, BLTCON0 2544, and a source at a global chip pointer plus offset 4018.
- `blit_sprite_with_audio_trigger`: If the input in d0 equals 5 and a global flag is zero, sets the flag to 1 and calls an audio DMA request routine; otherwise clears the flag.
- `blit_four_rows_wide`: Sets up a blitter transfer from a global chip-memory pointer plus offset 1280 to a fixed destination at another global pointer plus 32, looping four times.
- `blit_four_blocks_to_screen`: Configures the blitter with specific parameters and loops three times to blit four rows of data to the screen buffer at chip-memory offset 10.
- `draw_lives_score_and_coins`: Converts three global word values and one more into two-digit ASCII pairs by dividing by 10 and adding the character zero, stores them into label buffers near strings for LIVES and SCORE. Also converts a large score value by dividing by 1000 and extracting individual digits via repeated division by 10 in a loop.
- `draw_grid_and_word_labels`: Loops eight times drawing strings from a table of pointers at incrementing column positions spaced 17 pixels apart.
- `draw_coin_count_display`: Converts a global word value into two ASCII digit characters by dividing by 10 and adding the character zero, storing them into a buffer.
- `blit_four_rows_from_word_table`: Saves a0 and a1 on the stack, then configures the blitter with full masks, AMOD 12, DMOD 38, BLTCON0 2544.
- `blit_four_rows_from_offset`: Configures the blitter with full masks, AMOD 8, DMOD 36, and loops four times to blit data from a global chip-memory pointer plus offset 22.
- `blit_tiles_from_offset_table`: Configures the blitter for a copy with full word masks, destination modulo 36, and control register 2544, then loops over two rows using an offset table to compute source addresses.
- `draw_string_with_inversion`: Computes a screen position from row and column inputs scaled by 40 pixels per cell, then reads characters from a null-terminated string to draw them with optional bitwise inversion.
- `blit_string_with_bitmask`: Computes a screen position from row and column inputs scaled by 40 pixels per cell, then reads characters from a null-terminated string to draw them using bitmask operations.
- `write_copper_list_from_global`: Loops three times writing pairs of 16-bit values to a copper list buffer, each pair consisting of a vertical coordinate and high/low words of a global address.
- `swap_and_write_copper_list`: Swaps two global 32-bit pointers, then loops twice writing pairs of 16-bit values to a copper list buffer with updated coordinates and swapped pointer values.
- `queue_audio_dma_request`: Compares an input pointer in a1 against two global bounds; if it is greater than the current pending pointer and at least the lower bound, it stores the pointer and channel number globally.
- `start_pending_audio_dma`: Checks that a pending audio pointer exists and no other is already active, then copies length, period, and volume fields from the structure into the appropriate AUD0 channel registers scaled by the channel number.
- `frag_movem_movea_moveq_lsl_move_rts`: Short code fragment that saves registers on the stack, then copies an address to a2, then loads 1 into d2, then shifts d2 left by d0, then shifts d0 left by 4, then copies an address to an indexed entry from a2, then copies 1 to an indexed entry from a2, then restores saved registers from the stack, then returns.
- `reset_audio_and_find_max_sample`: Initializes three volume globals to 64, clears two other globals, then scans 127 bytes from offset 952 of a data structure to find the maximum byte value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (3 times in a row), then copies 7 to a fixed memory address, then returns.
- `update_audio_and_gear_state`: Processes gear-related control inputs and updates gear position and state variables based on input values, including handling gear movement, while also managing audio registers AUD0LCH, AUD1LCH, and AUD2LCH.
- `update_gear_position`: Processes gear-related control inputs and updates gear position and state variables based on input values, including handling gear movement, speed calculations, and DMA configuration changes.
- `update_timer_and_state`: Extracts a 12-bit value from a word at offset 0 of a structure, stores it at offset 24, and compares it against a value at offset 16.
- `update_gear_state`: Processes gear-related control inputs and updates gear position and state variables based on input values.

### cw

- `initialize_library`: Opens a library using a global variable as the name, stores the returned library pointer in a global variable, calls functions from the library, then closes the library and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `scan_string_for_colon_then_call`: Reads a flag from a global variable and, when it is non-zero, scans the zero-terminated string in a0 one byte at a time, jumping past the loop when a colon is found.
- `frag_movem_movea_move_beq_cmpi_bne_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 58, then branches if the last result was not zero, then restores saved registers from the stack, then returns, then copies a1 to a0, then jumps to another point in the code.
- `frag_moveq_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then compares d1 with an address, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `store_task_reference`: The routine calls another routine through a pointer stored in a global variable and, if a register value is zero or a table entry is negative, stores the register value into a field of the returned structure.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to d0, then returns.
- `copy_filename_bytes_to_buffer`: Selects a source pointer either from a global default or from an address computed by doubling d1 twice and adding offset 52.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_moveq_bra`: Short code fragment that restores saved registers from the stack, then loads 0 into d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_lea_tst_beq_move_bra`: Short code fragment that loads the address of a location in the code into a0, then tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 (advancing a0) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies the memory at a1 (advancing a1) to the memory at a2 (advancing a2), then jumps to another point in the code.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a2)+, then returns.
- `initialize_copper_dma_tables`: Obtains a pointer from another routine and stores it in a global variable, then writes jump opcodes followed by either fixed target addresses or a pointer to the global variable at many offsets of the pointed-to block.
- `frag_movem_moveq_lea_move_suba_jsr_dbra`: Short code fragment that saves registers on the stack, then loads 7 into d2, then loads the address of a location in the code into a2, then loads the address of a location in the code into a1, then copies d2 to a fixed memory address, then subtracts a0 from a0, then calls another routine, then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `frag_move_movea_jmp`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then copies the memory at an offset from a1 to a1, then copies a1 to a fixed memory address (2 times in a row), then copies the top of the stack to a1, then jumps to the address in a0.
- `frag_movem_movea_clr_move_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then copies 1 to the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_move_movea_addq_rts`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a1 to a0, then adds 6 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `clear_message_struct`: Invokes a helper routine at entry, then clears several fields of the structure in a0 at offsets 12 and 16, conditionally frees memory based on flags at offsets 20 and 8, and calls the helper routine again when those flags were set.
- `frag_move_rts_2`: Short code fragment that copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then copies a0 to d0, then returns.
- `frag_move_asl_adda_clr_rts`: Short code fragment that copies a1 to the memory at an offset from a0, then copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then shifts d0 left by 2, then adds d0 to a1, then copies a1 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_movem_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then copies 8 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_clr_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 9 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then copies 36 to the memory at an offset from a0, then returns.
- `frag_add_rts`: Short code fragment that adds d0 to d0 (3 times in a row), then returns.
- `init_struct_with_defaults`: Initializes a structure pointed to by a1 with default values: stores a pointer to a global variable at offset 0, fills offsets 8 through 16 with the sentinel value a fixed address, stores another global pointer at offset 52, sets two word-sized flags at offsets 58 and 62, clears several fields, and sets bytes at offsets 25 and 26 to 1 and 2 respectively.
- `frag_move_rts_5`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_6`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_7`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_8`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_move_clr_rts`: Short code fragment that copies a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then returns.
- `process_bitfield_2`: Processes a bitfield by reading from a table based on input values, performing bitwise operations, and updating internal state variables.
- `frag_btst_bne_and_beq_or_bra`: Short code fragment that tests bit d6 of the memory at an offset from a1, then branches if the last result was not zero, then masks d1 with d3, then tests bit d6 of the memory at an offset from a1, then branches if the last result was zero, then merges d5 into d1, then jumps to another point in the code.
- `process_bitfield`: Processes a bitfield by reading from a table based on input values, performing bitwise operations, and updating internal state variables before returning.
- `write_bitfield_header_entry`: Computes a value from d1 by adding 7, shifting right 3, and masking off the low bit, then stores it as a word at offset 0 of the structure in a0.
- `frag_clr_move_rts_2`: Short code fragment that clears the memory at an offset from a6, then copies 19840 to the memory at an offset from a6, then copies the memory at an offset from a1 to the memory at an offset from a6, then returns.
- `frag_lsl_or_ext_lea_adda_move_rts`: Short code fragment that shifts d1 left by 4, then merges d2 into d1, then shifts d1 left by 4, then merges d3 into d1, then sign-extends d0, then loads the address of a fixed memory address into a1, then adds d0 to a1 (2 times in a row), then copies d1 to the memory at a1, then returns.
- `read_byte_from_table`: Computes an address from a table pointer at offset 4 of a0 scaled by an input value, then returns a byte formed by OR-ing the byte at that address with the next byte shifted left by four bits.
- `frag_move_lsr_andi_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then masks d0 with 511, then returns.
- `check_bitfield_collision`: Loads a pointer from offset 4 of a structure in a1, extends d0 to long, rotates it right by 3 bits, compares it against values at offsets 0 and 2 of that structure.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `process_tile_data`: Processes tile data by reading from a structure, performing bit operations on coordinates, and writing modified values to memory locations pointed to by a table.
- `frag_bclr_addq_cmp_bhi_move_movem_rts`: Short code fragment that clears bit d0 of an indexed entry from a1, then adds 1 to d2, then compares d4 with d2, then branches if the comparison was higher (unsigned), then copies d3 to d0, then restores saved registers from the stack, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_movem_bsr_moveq_move_not_rts`: Short code fragment that saves registers on the stack, then calls another routine, then loads 0 into d0, then loads 0 into d1, then copies 319 to d2, then loads 56 into d3, then inverts d3, then calls another routine, then restores saved registers from the stack, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_coordinates`: Updates coordinate values in a structure by incrementing counters and performing boundary checks, then calls another routine to process tile data.
- `frag_move_addq_cmp_bcc_bra`: Short code fragment that copies d7 to d0, then adds 1 to d1, then compares d1 with d3, then branches if the carry flag is clear, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bclr_add_lea_move_rts`: Short code fragment that clears bit d0 of the memory at an offset from a6, then adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a0, then copies an address to an indexed entry from a0, then returns.
- `frag_tst_bmi_bset_bne_move_ext_rts`: Short code fragment that tests d0, then branches if the last result was negative, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then copies d0 to the memory at an offset from a0, then sign-extends d0, then returns.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_cmp_beq_addq_bset_bne_bra`: Short code fragment that compares d0 with the memory at an offset from a6, then branches if the last result was zero, then adds 1 to d0, then sets bit d0 of the memory at an offset from a6, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_moveq_move_lsl_lea_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies a2 to an indexed entry from a0, then copies 32800 to a fixed memory address, then returns.
- `calculate_and_store_values`: Computes several values from the input registers and a pointer derived from offset 10 of the structure in a1, then writes four bytes to consecutive offsets of the resulting buffer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_jmp`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_jsr_jmp_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `jump_vector_entry_10`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_11`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_12`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_13`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_14`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_and_process`: Sets specific values in multiple global variables, calls another routine, and performs a loop until a condition becomes false.
- `frag_clr_subq_move_bra`: Short code fragment that clears a fixed memory address, then subtracts 1 from a fixed memory address, then clears a fixed memory address (3 times in a row), then copies 5 to a fixed memory address (3 times in a row), then jumps to another point in the code.
- `filter_and_store_coordinates`: Filters coordinate data based on range checks and stores valid entries into a destination buffer with specific formatting.
- `frag_move_tst_bne_rts`: Short code fragment that copies an address to the memory at a1, then copies 1 to a fixed memory address (2 times in a row), then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_lea_tst_blt_movea_move_bra`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at a1, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 (advancing a1) to the memory at a0, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_lea_lsl_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then shifts d0 left by 1, then copies an indexed entry from a1 to the memory at an offset from a0 (2 times in a row), then returns.
- `copy_and_scale_data`: Copies word values from one memory location to another in a loop, then performs multiplication and table lookup operations before storing results.
- `fill_and_increment_sequence`: Fills a sequence of words with incrementing values starting from a base, copying data from one buffer to another in a loop.
- `frag_tst_beq_clr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `frag_move_andi_bne_rts_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 3, then branches if the last result was not zero, then returns.
- `frag_move_cmpi_bne_btst_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was not zero, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movem_movea_adda_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies a1 to a0, then adds d0 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `jump_vector_entry_15`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `decode_bit_stream`: Processes a bit stream by reading bits from a buffer, updating internal state variables, and storing decoded bytes to a destination buffer based on control flow decisions.
- `frag_moveq_bra`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `process_game_state`: Updates a game state variable based on comparisons with constants 2 and 3, and calls another routine with different parameters depending on the comparison results.
- `shift_and_store_bits`: Processes bit data by shifting register values, performing loop operations on memory locations, and storing results while handling conditional branches based on comparison results.
- `return_constant`: Returns the constant 1 in d0 to the caller without any other effect.
- `bk_refill_bit_buffer_3`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_and_process_bits`: Shifts bits in a register and processes them through a loop, reading from a memory location and updating the register value accordingly.
- `format_and_load_files`: Formats character data into strings and loads multiple files using library calls for file operations.
- `load_and_process_bitmap`: Loads a bitmap file, processes it with library calls, and then calls another routine to handle the loaded data.
- `load_multiple_bitmaps`: Loads multiple bitmap files sequentially using library calls for file operations and handles each load result.
- `load_and_process_graphics`: Loads several graphics files using library calls, processes them with additional operations, and then calls another routine to handle the loaded data.
- `lookup_and_process_data`: Performs table lookups based on indexed values, loads data through library calls, and processes it by calling another routine.
- `initialize_resource`: Initializes a resource by calling a library function with specific parameters, stores the result in a global variable, and conditionally executes additional library calls based on the result.
- `load_bitmap_data`: Loads bitmap data from a memory location, performs a library call with specific parameters, and conditionally executes another routine based on the global variable's value.
- `handle_data_operations`: Manages data processing by performing table lookups, calling library functions for memory operations, and executing multiple subroutines to handle data flow and storage.
- `process_table_entry`: Processes a table entry by calculating an index, loading data from memory, calling a library function, and conditionally invoking another routine if the loaded data is not zero.
- `setup_library_call`: Sets up parameters for a library call, executes the call, and conditionally performs additional library operations based on the result stored in a global variable.
- `update_pointer_table`: Updates a pointer table entry by loading data from memory, performing a library call with specific parameters, and conditionally invoking another routine based on the global variable's value.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_movea_adda_lsr_bra`: Short code fragment that copies d0 to the memory at a3, then copies a fixed memory address to a0, then adds 1876 to a0, then copies a fixed memory address to d0, then shifts d0 right by 1, then jumps to another point in the code.
- `process_table_entries`: Processes table entries by calculating division results, calling another routine twice with different parameters, and performing memory operations on indexed table locations.
- `copy_two_table_entries_2`: Divides a value by 10 to get quotient and remainder, then calls another routine twice: first with a source pointer from a table indexed by the quotient, copying to the address in a0, then with a source indexed by the remainder, copying to a0 plus 1.
- `frag_moveq_move_adda_dbra_rts_2`: Short code fragment that loads 3 into d3, then loads 7 into d2, then copies the memory at a1 to the memory at a0, then adds 40 to a0, then adds 10 to a1, then loops back while counting down d2, then adds 1920 to a0, then loops back while counting down d3, then returns.
- `frag_move_rts_9`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 63964 to a fixed memory address, then copies 49184 to a fixed memory address, then copies 80 to a fixed memory address, then returns.
- `frag_move_rts_10`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `adjust_color_values`: Adjusts color data values by performing arithmetic operations, bit shifting, and comparisons, then stores modified results back to memory locations while clearing specific flags.
- `process_color_data`: Processes color data by reading values from memory, performing bit operations and arithmetic, clamping negative results to zero, and storing the final combined value back to memory in a loop.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `handle_interrupt_request`: Checks interrupt request status, clears a global variable if a specific bit is set, handles timer operations, and conditionally calls another routine when a counter reaches zero.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_game_logic_2`: Initializes game state variables including joystick input handling, clears counters, sets up display buffers, and configures hardware registers for video output.
- `check_input_flag`: Tests a bit in a data register and branches if clear, otherwise reads a global variable and branches if non-zero.
- `update_game_state_2`: Updates game state variables based on input from hardware registers and conditional checks, then performs actions like clearing flags and calling routines based on those conditions.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `initialize_game_logic`: Initializes game state variables and manages conditional updates based on memory values.
- `frag_tst_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 4 to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then copies 4 to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `toggle_and_check_flag`: Toggles a bit in a global variable and checks another global variable's value, updating flags accordingly.
- `frag_moveq_jsr_bra`: Short code fragment that loads 0 into d0, then calls another routine, then loads 1 into d0, then calls another routine, then loads 2 into d0, then calls another routine, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares a fixed memory address with 3, then branches if the last result was not zero, then copies 4 to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_bra_3`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was not zero, then copies 4 to a fixed memory address, then copies an address to a fixed memory address, then jumps to another point in the code.
- `initialize_display_registers`: Initializes display registers by setting multiple values to -1, performs a library call, and conditionally updates memory locations based on a test result.
- `frag_move_moveq_jsr_rts_2`: Short code fragment that copies 1 to a fixed memory address, then loads 0 into d0, then calls another routine, then returns.
- `clear_and_setup_variables`: Clears several variables, sets up specific register values, and calls another routine with parameters after clearing multiple global variables.
- `frag_moveq_move_cmp_bne_rts`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns.
- `update_score_and_check_completion`: Updates a score value by multiplying it by ten and adding a digit, then performs bitwise operations on memory regions.
- `update_level_display`: Initializes a display buffer with '1 ' and updates a counter digit, handling overflow by resetting to '1' when exceeding '9'.
- `update_character_cycle`: Updates a character in a global variable based on joystick input, cycling from 'A' to 'Z' and wrapping around.
- `handle_character_cycle`: Processes character cycling through a range from 'A' to 'Z', updating display registers and managing a character buffer with temporary storage.
- `frag_lea_move_moveq_cmp_bgt_adda_dbra_r`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d0, then loads 7 into d1, then copies the memory at a0 to d2, then compares d0 with d2, then branches if the comparison was greater, then adds 8 to a0, then loops back while counting down d1, then returns.
- `frag_lea_cmpa_blt_move_suba_bra`: Short code fragment that loads the address of a fixed memory address into a1, then compares a1 with a0, then branches if the comparison was less, then copies the memory at a1 to the memory at an offset from a1, then copies the memory at an offset from a1 to the memory at an offset from a1, then subtracts 8 from a1, then jumps to another point in the code.
- `format_number_string`: Converts a long integer into a three-digit decimal string representation in reverse order, storing the result at a memory location pointed to by a0.
- `update_game_state`: Initializes game state variables, performs arithmetic operations on numeric values, and updates memory locations with computed results while handling string conversion for display purposes.
- `process_video_frame`: Reads joystick input from hardware registers, compares it with previous values, computes edge transitions using bit manipulation, and modifies byte values in a memory table based on input conditions.
- `validate_display_data`: Compares specific bits of a value with corresponding data from memory locations, performs bitwise operations to extract and compare nibbles, and updates global variables with fixed constants.
- `handle_joystick_input`: Reads joystick port values, detects input changes through bit testing, modifies byte values in memory tables based on direction inputs, and adjusts memory pointers with boundary checks.
- `frag_movem_addq_move_jsr_rts_2`: Short code fragment that saves registers on the stack, then adds 1 to d1, then copies a fixed memory address to d2, then calls another routine, then restores saved registers from the stack, then copies a fixed memory address to d2, then calls another routine, then returns.
- `frag_clr_moveq_cmp_bne_bsr_addq_rts_2`: Short code fragment that clears d1, then loads 1 into d0, then compares d1 with a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then calls another routine, then adds 1 to d1, then compares d1 with 5, then branches if the last result was not zero, then returns.
- `frag_movea_mulu_adda`: Short code fragment that copies a fixed memory address to a0, then multiplies d0 by 20 (unsigned), then adds d0 to a0, then adds 672 to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `initialize_audio_dma`: Configures audio DMA settings by modifying hardware registers, sets up audio channel parameters, and initializes memory locations with specific values for audio playback.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_26`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_27`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_28`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `frag_move_rte_bra`: Short code fragment that copies 32767 to a fixed memory address, then returns from the exception, then jumps to another point in the code.
- `tiny_moveq_rts_5`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `halt_in_infinite_loop_2`: Loops forever with no exit.
- `decode_bitstream_2`: Reads bits from a buffer into a register, most significant bit first, and refills the buffer when needed.
- `frag_moveq_bra_2`: Short code fragment that loads 8 into d1, then loads 8 into d4, then jumps to another point in the code.
- `load_and_compare`: Loads a byte value of 2 into register d1 and calls another routine, then compares the result in d2 with values 2 and 3 to control flow, followed by loading 8 into d1 and calling the same routine again.
- `decode_bitstream`: Depacker bit reader that collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed data.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `bk_read_bits_2`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### OSEmu.400 (raw code file, load address unknown)

- `initialize_memory_structure`: Initializes a memory structure by setting up pointers and writing jump table entries, then updates a global pointer to the allocated memory.
- `frag_bsr_movea_move_sf_lea_bra`: Short code fragment that calls another routine, then copies d0 to a1, then copies 9 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies a0 to the memory at an offset from a1, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_pea_move_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `frag_movem_cmpm_bne_tst_moveq_rts`: Short code fragment that saves registers on the stack, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_btst_beq_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was zero, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `swap_and_clear_stack_slot`: Increments a counter byte in a structure pointed to by a register, swaps three pointer fields between a structure and a table entry, writes a constant to the structure pointed to by the swapped pointer, stores the current stack argument into the slot pointed to by the third table entry, decrements the counter byte and, if the counter was one, writes to a global variable to disable interrupts.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_move_rts`: Short code fragment that saves registers on the stack, then copies an indexed entry from a1 to d1, then copies d0 to an indexed entry from a1, then copies d1 to d0, then restores saved registers from the stack, then returns.
- `frag_movea_move_andi_jmp`: Short code fragment that copies the top of the stack to a0, then copies a7 to the user stack pointer, then copies d0 to a7, then masks the status register with 57343, then jumps to the address in a0.
- `frag_movea_move_cmpi_beq_bset_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to d1, then compares d0 with 255, then branches if the last result was zero, then sets bit d0 of d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_moveq_bset_beq_dbra_rts`: Short code fragment that loads 31 into d0, then sets bit d0 of d1, then branches if the last result was zero, then loops back while counting down d0, then loads 255 into d0, then returns.
- `frag_move_moveq_bclr_and_rts`: Short code fragment that copies d1 to the memory at an offset from a1, then loads 255 into d1, then clears bit d0 of d1, then masks the memory at an offset from a1 with d1 (3 times in a row), then returns.
- `frag_cmpi_beq_movea_move_bclr_rts`: Short code fragment that compares d0 with 255, then branches if the last result was zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to d1, then clears bit d0 of d1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_movea_move_and_not_or_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the stack, then masks d0 with d1, then inverts d1, then masks d1 with the memory at an offset from a0, then merges d0 into d1, then copies d1 to the memory at an offset from a0, then copies the top of the stack to d0, then returns.
- `frag_move_addq_rts_2`: Short code fragment that copies 16384 to a fixed memory address, then adds 1 to the memory at an offset from a6, then returns.
- `frag_subq_bge_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the comparison was greater or equal, then copies 49152 to a fixed memory address, then returns.
- `frag_addq_rts`: Short code fragment that adds 1 to the memory at an offset from a6, then returns.
- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_if_condition_met`: Sets a bit in a byte of a global variable and then conditionally clears that bit based on the value of another byte in the same variable and a flag in a stack argument.
- `frag_movea_move_rts_2`: Short code fragment that copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then returns.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_moveq_bset_bra`: Short code fragment that loads 0 into d0, then sets bit 31 of d0, then jumps to another point in the code.
- `decrement_loop_via_table`: The routine reads a 16-bit count from an offset in a structure pointed to by a0 and, if the count is non-zero, repeatedly calls a routine obtained from a table indexed by an offset from a6 until the count reaches zero.
- `copy_bytes_backward`: Copies bytes from one memory location to another in reverse order, decrements a counter, and continues copying until the counter reaches zero.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `copy_words_backward`: Copies words from one memory location to another in reverse order, decrements a counter by four, and continues copying until the counter reaches zero.
- `frag_move_subq_bne_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 4 from d0, then branches if the last result was not zero, then returns.
- `process_memory_structure`: Tests input values for zero, performs bit operations on data, saves registers, calls other routines, and handles conditional execution based on test results.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 8 to a7, then returns.
- `frag_movem_addq_lsr_lea_movea_suba_bsr`: Short code fragment that saves registers on the stack, then adds 7 to d0, then shifts d0 right by 3, then loads the address of a fixed memory address into a0, then copies a location in the code to a3, then subtracts a4 from a4, then calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `frag_tst_bne_btst_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests bit 2 of d1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movem_addq_lsr_movea_bra`: Short code fragment that saves registers on the stack, then adds 7 to d0, then shifts d0 right by 3, then copies a location in the code to a0, then copies a location in the code to a3, then copies a0 to a4, then jumps to another point in the code.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bsr_moveq_cmpi_beq_addi_cmpa_bne_b`: Short code fragment that calls another routine, then loads 0 into d4, then compares the memory at a0 (advancing a0) with 255, then branches if the last result was zero, then adds 64 to d4, then compares a0 with a3, then branches if the last result was not zero, then jumps to another point in the code.
- `validate_memory_pointer`: Validates a memory pointer by checking if it points to a valid location and updates a counter based on the validation result.
- `frag_addq_move_addi_bra`: Short code fragment that adds 4 to a7, then copies the top of the stack to d0, then adds 1 to a0, then adds 64 to d4, then jumps to another point in the code.
- `setup_memory_access`: Processes memory pointers, shifts values left by three bits, calculates addresses, and prepares for further memory operations with bit testing and conditional branching.
- `frag_clr_dbra_bsr_tst_rts`: Short code fragment that clears the memory at a2 (advancing a2), then loops back while counting down d2, then calls another routine, then tests d0, then returns.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_tst_beq_movem_jsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_beq_movem_jsr_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_move_andi_bne_lea_movea_bsr`: Short code fragment that saves registers on the stack, then copies d1 to d2, then masks d2 with 4, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies a location in the code to a3, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_cmpa_beq_bsr_bra`: Short code fragment that copies a location in the code to a0, then compares a0 with 0, then branches if the last result was zero, then copies a location in the code to a3, then calls another routine, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_moveq_move_cmpi_bne_addi_bra`: Short code fragment that loads 0 into d2, then loads 0 into d3, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 255, then branches if the last result was not zero, then adds 64 to d3, then jumps to another point in the code.
- `update_counter_and_mask`: Updates a counter value based on comparisons between two long integers and performs bit masking operations on the result before returning.
- `frag_tst_beq_cmpa_bcc_movem_lea_bsr_mov`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then compares a1 with a location in the code, then branches if the carry flag is clear, then saves registers on the stack, then loads the address of a fixed memory address into a4, then calls another routine, then restores saved registers from the stack, then copies d0 to a1, then returns.
- `frag_movem_movea_suba_bsr_add_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a4, then subtracts a4 from a1, then calls another routine, then adds a4 to d0, then copies d0 to a1, then restores saved registers from the stack, then returns.
- `bit_field_operations`: Performs bitwise operations on memory locations using shift and mask instructions, clearing specific bits in a bitfield based on input parameters.
- `frag_movem_bra`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `frag_addq_movem_cmpi_bcs_bne_subq_bra`: Short code fragment that adds 1 to a0, then restores saved registers from the stack, then compares d0 with 8, then branches if the carry flag is set, then compares the memory at a0 (advancing a0) with 255, then branches if the last result was not zero, then subtracts 8 from d0, then jumps to another point in the code.
- `frag_tst_beq_subq_btst_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then tests bit d0 of the memory at a0, then branches if the last result was zero, then jumps to another point in the code.
- `clear_bit_field_bits`: Clears individual bits within a bitfield structure by processing byte-aligned bit positions and updating memory locations accordingly.
- `frag_movem_bra_2`: Short code fragment that restores saved registers from the stack, then jumps to another point in the code.
- `frag_addq_movem_cmpi_bcs_sf_subq_bra`: Short code fragment that adds 1 to a0, then restores saved registers from the stack, then compares d0 with 8, then branches if the carry flag is set, then clears the memory at a0 (advancing a0), then subtracts 8 from d0, then jumps to another point in the code.
- `frag_tst_beq_subq_bclr_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then clears bit d0 of the memory at a0, then jumps to another point in the code.
- `frag_move_movea_movem_rts`: Short code fragment that copies d1 to d0, then copies a3 to a7, then restores saved registers from the stack, then returns.
- `frag_moveq_bra_5`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `insert_node_into_sorted_list`: The routine inserts a node pointed to by the second argument into a singly linked list pointed to by the first argument, keeping the list ordered by a byte at offset nine in each node.
- `frag_lea_nop_movem_movea_tst_beq_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then pauses for one no-operation step, then saves registers on the stack, then copies a0 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a2 to a2, then jumps to another point in the code.
- `frag_tst_beq_movea_bsr_bra`: Short code fragment that tests the memory at a2, then branches if the last result was zero, then copies the memory at a2 to a2, then copies the memory at an offset from a2 to a0, then calls another routine, then tests d0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_movem_tst_rts`: Short code fragment that copies a2 to d0, then restores saved registers from the stack, then tests d0, then returns.
- `frag_moveq_bra_6`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_tst_beq_movea_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `swap_linked_nodes`: Swaps the contents of two linked list nodes by updating pointers and copying data between memory locations in a doubly-linked structure.
- `frag_move_rts_3`: Short code fragment that copies the memory at a2 to the memory at a1, then copies a2 to the memory at an offset from a1, then copies a1 to the memory at an offset from a0, then copies a1 to the memory at a2, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_movem_movea_move_beq_exg_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then copies the memory at a1 to d0, then branches if the last result was zero, then copies d0 to the memory at a0, then exchanges d0 and a1, then copies a0 to the memory at an offset from a1, then restores saved registers from the stack, then returns.
- `frag_movem_addq_move_exg_rts`: Short code fragment that saves registers on the stack, then adds 4 to a0, then copies the memory at an offset from a0 to d0, then copies a1 to the memory at an offset from a0, then exchanges d0 and a0, then copies several registers to or from memory, then copies a1 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_move_movea_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d0, then copies a1 to the memory at a0, then copies several registers to or from memory, then copies d0 to a0, then copies a1 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_beq_exg_addq_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a1 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then exchanges d0 and a1, then copies a0 to the memory at a1, then adds 4 to the memory at a1, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 to a1, then copies a0 to the memory at a1, then copies a1 to the memory at an offset from a0, then restores saved registers from the stack, then returns.
- `check_interrupt_status`: Checks interrupt request and enable registers to determine active interrupts, then returns information about the highest priority interrupt.
- `frag_lea_dbra_move_movem_rte`: Short code fragment that loads the address of the memory at an offset from a2 into a2, then loops back while counting down d2, then copies 4 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `handle_interrupts`: Saves all general-purpose and address registers onto the stack, calls another routine, reads interrupt status from hardware registers, performs bitwise operations to check specific bits, and based on the results either updates sprite data or branches to different handlers while managing register values.
- `update_sprite_data`: Updates sprite data by reading timer values from CIA hardware registers, performing bit manipulation on the data, and returning a combined 16-bit value.
- `frag_movem_rte`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `frag_bsr_pea_movea_move_bra`: Short code fragment that calls another routine, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then jumps to another point in the code.
- `frag_movea_cmpa_beq_move_rts`: Short code fragment that copies a location in the code to a0, then compares a0 with 0, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then branches if the last result was zero, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_bne_rts_2`: Short code fragment that copies a fixed memory address to d0, then tests bit 14 of d0, then branches if the last result was zero, then tests bit 6 of d0, then branches if the last result was not zero, then copies 52225 to a fixed memory address, then returns.
- `read_cia_timers`: Reads timer values from CIA hardware registers, performs bit manipulation on the data, and returns a combined 16-bit value.
- `frag_subq_bra`: Short code fragment that subtracts 1 from d0, then jumps to another point in the code.
- `process_interrupt_flags`: Processes interrupt flags by testing specific bits in hardware registers and returns a value indicating which interrupt is active.
- `frag_btst_beq_move_pea_movea_bra`: Short code fragment that tests bit 8 of d6, then branches if the last result was zero, then copies 256 to d1, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then jumps to another point in the code.
- `frag_btst_beq_move_pea_movea_bra_2`: Short code fragment that tests bit 9 of d6, then branches if the last result was zero, then copies 512 to d1, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then jumps to another point in the code.
- `frag_btst_beq_move_pea_movea_bra_3`: Short code fragment that tests bit 10 of d6, then branches if the last result was zero, then copies 1024 to d1, then pushes the address of a location in the code onto the stack, then copies a fixed memory address to a1, then copies the memory at an offset from a1 to the stack, then copies the memory at an offset from a1 to a1, then jumps to another point in the code.
- `frag_movem_rte_2`: Short code fragment that restores saved registers from the stack, then returns from the exception.
- `tiny_move_rts`: Small routine of 2 instructions that copies (a0) to d2, then returns.
- `frag_lea_movea_move_and_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a6, then copies the memory at an offset from a0 to d0, then masks d0 with the memory at an offset from a0, then returns.
- `frag_move_movem_rte`: Short code fragment that copies 8192 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `increment_counter_and_set_flags`: The routine increments a counter byte in a structure, updates a byte field in a structure pointed to by A1 and stores the A1 pointer into a table indexed by a nibble from the structure, sets a global variable and a flag byte, then decrements the counter and conditionally updates the global variable.
- `unlink_interrupt_node`: Removes a node from an interrupt chain by updating pointers in the linked list structure and disables interrupts during the operation.
- `unlink_and_clear_interrupt`: Unlinks a structure from a chain by reading its next pointer into A4, updating the previous node's back-pointer (or setting the tail in A3 to A2 if null), then writes 49152 to INTENA to disable interrupts.
- `process_joystick_input_2`: Processes mouse input data by reading hardware registers, calculating movement differences, and updating a mouse state structure with position information.
- `process_mouse_input_2`: Processes mouse input data by reading hardware registers, calculating movement differences, and updating a mouse state structure with position and button information.
- `process_mouse_input`: Reads mouse movement values from hardware registers, calculates differences between current and previous positions, applies scaling transformations, and stores results to a global data structure.
- `initialize_input_flags`: Clears memory locations in a global structure, sets specific byte and word values, copies data from global variables to memory locations, and returns without further processing.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_move_moveq_rts`: Short code fragment that copies the memory at an offset from a1 to a fixed memory address, then loads 0 into d0, then returns.
- `update_string_and_call`: Updates a character in a string buffer with an incremented value and calls a function through a jump table using a global variable as an index.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_move_cmp_beq_clr_moveq_rts`: Short code fragment that copies a location in the code to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then copies a location in the code to d1, then compares d1 with the memory at an offset from a1, then branches if the last result was zero, then clears the memory at an offset from a1, then loads 0 into d0, then returns.
- `frag_clr_moveq_rts`: Short code fragment that clears the memory at an offset from a1, then loads 0 into d0, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies a1 to d0, then returns.
- `update_input_flags`: Checks a bit in a global array and sets a flag in a word value if the bit is set, then updates several values in a global structure based on input processing.
- `frag_pea_move_addq_rts_2`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies a location in the code to the stack, then adds 4 to the top of the stack, then returns.
- `process_character_lookup`: Loads a character from a lookup table using a byte value as index and stores it in a global variable, with conditional logic for negative values and overflow handling.
- `frag_not_and_movem_rts`: Short code fragment that inverts d0, then masks a fixed memory address with d0, then restores saved registers from the stack, then returns.
- `frag_move_movea_beq_jsr_bra`: Short code fragment that copies a4 to the stack, then copies d1 to a4, then copies the memory at a4 (advancing a4) to d0, then branches if the last result was zero, then calls the routine whose address is in a2, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `format_integer_string`: Converts a signed integer to a decimal string representation, handling negative numbers by adding a minus sign and managing overflow conditions.
- `convert_integer_to_string`: The routine converts an integer in D0 to a decimal ASCII string at the address in A1, writing digits in reverse then swapping them in place to obtain the correct order, and terminates the string with a null byte.
- `frag_move_rts_11`: Short code fragment that copies the status register to d0, then returns.
- `frag_move_beq_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `initialize_copper_table`: Initializes a copper table by setting up pointers and writing jump table entries, then updates a global pointer to the allocated memory.
- `enable_interrupt_and_process`: Enables interrupts, increments a counter in a structure, writes a value to offset 8 of another structure, and calls a routine before decrementing the counter.
- `frag_bne_move_bra`: Short code fragment that branches if the last result was not zero, then copies 6 to the memory at an offset from a1, then jumps to another point in the code.
- `decrement_counter_and_disable_interrupts`: Writes byte value 7 to offset 8 of the structure in a1, saves registers, advances a0 by 20 bytes and calls another routine.
- `call_cache_clear_u`: Library stub: loads its arguments and the exec library base, calls CacheClearU and returns its result to the caller.
- `frag_movem_bset_moveq_move_cmp_beq_dbra`: Short code fragment that saves registers on the stack, then sets bit 6 of a fixed memory address, then loads 2 into d0, then copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the last result was zero, then loops back while counting down d0, then clears bit 6 of a fixed memory address, then restores saved registers from the stack, then returns.
- `tiny_moveq_rts_6`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_beq_rts_2`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then returns.
- `setup_interrupt_handler`: Sets up an interrupt handler by initializing a memory structure with pointers and jump table entries, then configures hardware registers for interrupt processing.
- `frag_moveq_not_bset_move_bra`: Short code fragment that loads 127 into d1, then inverts d1, then sets bit d0 of d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_lsl_move_bne_rts`: Short code fragment that shifts d0 left by 2, then copies an indexed entry from a6 to d1, then branches if the last result was not zero, then copies a1 to an indexed entry from a6, then copies d1 to d0, then returns.
- `frag_moveq_bset_move_bra`: Short code fragment that loads 0 into d1, then sets bit d0 of d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_lsl_cmpa_bne_clr_rts`: Short code fragment that shifts d0 left by 2, then compares a1 with an indexed entry from a6, then branches if the last result was not zero, then clears an indexed entry from a6, then returns.
- `frag_movea_move_bra`: Short code fragment that copies a location in the code to a6, then copies a fixed memory address to d0, then jumps to another point in the code.
- `execute_flagged_operations`: Clears a high bit in a global byte value, then checks each bit of another global byte value and executes corresponding routines from a table if the bits are set.
- `frag_movea_bra`: Short code fragment that copies the memory at a6 to a0, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a6 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a6 to a0, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a6 to a0, then jumps to another point in the code.
- `frag_movea_move_beq_movem_jsr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies a0 to d1, then branches if the last result was zero, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a0 to a0, then saves registers on the stack, then calls the routine whose address is in a0, then restores saved registers from the stack, then jumps to another point in the code.
- `clear_interrupt_flag`: Clears bit 7 of a byte in a table, updates another byte in the same table, and writes the modified value back to that table.
- `manage_interrupt_flags`: Sets up interrupt enable flags, reads a byte from a structure, clears its high bit, then updates two bytes in the structure based on input conditions and interrupt status.
- `frag_or_move_and_beq_ori_rts`: Short code fragment that merges d0 into the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then masks d0 with the memory at an offset from a6, then branches if the last result was zero, then copies the memory at an offset from a6 to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then copies 49152 to a fixed memory address, then copies d1 to d0, then returns.
- `frag_movea_move_beq_rts`: Short code fragment that copies the memory just below a4 (moving a4 down) to a1, then copies a location in the code to d0, then branches if the last result was zero, then returns.
- `install_exception_handlers`: Obtains a base address from another routine and caches it in a global variable.
- `tiny_moveq_move_rts`: Small routine of 3 instructions that loads 0 into d0, then copies d0 to d1, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies d1 to the memory at a0, then copies d0 to d1, then returns.
- `frag_move_rts_12`: Short code fragment that copies a location in the code to d0, then copies d0 to d1, then returns.
- `frag_beq_adda_tst_bne_subq_bra`: Short code fragment that branches if the last result was zero, then adds a0 to a0 (2 times in a row), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 4 from a0, then jumps to another point in the code.
- `populate_data_structure`: Initializes a data structure by copying values from another structure to an array, handling null termination and recursive data processing.
- `frag_lea_movea_jsr_movem_move_rts`: Short code fragment that loads the address of the memory at an offset from a7 into a7, then copies a location in the code to a2, then calls another routine, then restores saved registers from the stack, then copies d0 to d1, then returns.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `update_memory_values`: Performs conditional arithmetic operations on memory locations based on input comparison, updating values in a structure with results from function calls.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies d3 to d0, then copies d0 to d1, then returns.
- `tiny_moveq_move_rts_2`: Small routine of 3 instructions that loads 0 into d0, then copies d0 to d1, then returns.
- `tiny_moveq_move_rts_3`: Small routine of 3 instructions that loads 1 into d0, then copies d0 to d1, then returns.
- `frag_movea_clr_move_rts`: Short code fragment that copies d1 to a0, then clears the memory at a0 (advancing a0) (2 times in a row), then clears the memory at a0, then copies d1 to d0, then returns.
- `frag_movem_lsr_move_rts`: Short code fragment that restores saved registers from the stack, then shifts d0 right by 2, then copies d0 to d1, then returns.
- `frag_moveq_bra_7`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_move_addi_rts`: Short code fragment that copies a location in the code to d0, then adds 308 to d0, then returns.
- `tiny_moveq_move_rts_4`: Small routine of 3 instructions that loads 0 into d0, then copies d0 to d1, then returns.
- `tiny_moveq_rts_7`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `concatenate_paths_with_separator`: Stores a null terminator at the destination buffer, then copies characters from the first source pointer until the terminator, inserting a slash if the last copied character is not a slash, and finally copies characters from the second source pointer until its terminator.
- `process_io_completion_2`: Processes an I/O completion result by storing various values into a structure, then copies characters from a source buffer to a destination buffer.
- `process_io_completion`: Processes an I/O completion result by storing various values into a structure, then copies characters from a source buffer to a destination buffer until reaching a null terminator.
- `frag_pea_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_movem_movea_move_beq_cmpi_bne_rts_2`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then compares d0 with 58, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_moveq_cmpi_bne_rts_2`: Short code fragment that loads 0 into d0, then compares d1 with an address, then branches if the last result was not zero, then loads 255 into d0, then returns.
- `store_task_reference_2`: The routine calls another routine through a pointer stored in a global variable and, if a register value is zero or a table entry is negative, stores the register value into a field of the returned structure.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to d0, then returns.
- `copy_indexed_string_to_buffer`: Copies a null-terminated string from a table entry selected by d1 (or a default table) into the buffer at a0, stopping at the terminator or after d3 bytes, then returns -1 in d0 and d1.
- `copy_string_with_limit`: Copies characters from one buffer to another with a limit, handling special cases for zero-length strings and updating counters during the copy process.
- `frag_movem_moveq_bra_2`: Short code fragment that restores saved registers from the stack, then loads 0 into d0, then jumps to another point in the code.
- `initialize_dma_tables`: Initializes DMA tables by setting up pointers and writing jump table entries throughout a block of memory, configuring hardware registers for DMA operations.
- `clear_coprocessor_registers`: Saves registers on the stack, then loops eight times writing the loop counter (from 7 down to 0) into a hardware register at address 19648, calling a routine each iteration.
- `frag_move_movea_jmp_2`: Short code fragment that copies a1 to the stack, then copies a location in the code to a1, then copies the memory at an offset from a1 to a1, then copies a1 to a fixed memory address (2 times in a row), then copies the top of the stack to a1, then jumps to the address in a0.
- `frag_bne_moveq_bra`: Short code fragment that branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `initialize_memory_structure_2`: Initializes a memory structure with default values including clearing fields, setting sentinel values, and copying data from a library call result.
- `frag_pea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_movem_movea_clr_move_rts_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then clears the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_rts_3`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a1 to a0, then copies the memory at an offset from a0 to a2, then copies 1 to the memory at a2, then copies d0 to the memory at an offset from a2, then copies d1 to the memory at an offset from a2, then restores saved registers from the stack, then returns.
- `frag_move_movea_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies the memory at an offset from a1 to a0, then adds 6 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `clear_message_struct_2`: Invokes a helper routine at entry, then clears several fields of the structure in a0 at offsets 12 and 16, conditionally frees memory based on flags at offsets 20 and 8, and calls the helper routine again when those flags were set.
- `frag_move_rts_4`: Short code fragment that copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then copies a0 to d0, then returns.
- `frag_move_asl_adda_clr_rts_2`: Short code fragment that copies a1 to the memory at an offset from a0, then copies a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then shifts d0 left by 2, then adds d0 to a1, then copies a1 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then returns.
- `frag_movem_move_clr_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 8 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_clr_dbra_rts_4`: Short code fragment that saves registers on the stack, then copies 9 to d0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then copies 36 to the memory at an offset from a0, then returns.
- `frag_add_rts_2`: Short code fragment that adds d0 to d0 (3 times in a row), then returns.
- `init_struct_with_defaults_2`: Initializes a structure pointed to by a1 with default values including storing pointers, filling with sentinel values, setting flags, clearing fields, and writing specific bytes.
- `frag_move_rts_13`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_14`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_15`: Short code fragment that copies d0 to the memory at an offset from a1, then returns.
- `frag_move_rts_16`: Short code fragment that copies d0 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_andi_bne_lsr_subq_clr_dbra_rts`: Short code fragment that masks d1 with 2, then branches if the last result was not zero, then shifts d0 right by 1, then subtracts 1 from d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_pea_bra_4`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_move_clr_rts_2`: Short code fragment that copies a0 to the memory at an offset from a1, then clears the memory at an offset from a1, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then returns.
- `update_texture_mapping`: Loads values from multiple structures, performs arithmetic and bit operations, and updates texture mapping data in memory.
- `initialize_sprite_buffer`: Writes a header into a word buffer pointed to by a0, using values from registers and an unused register, then fills the next fourteen words with a constant pattern.
- `frag_move_beq_rts_3`: Short code fragment that copies a1 to d0, then branches if the last result was zero, then copies the memory at an offset from a1 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then copies d0 to a fixed memory address (2 times in a row), then returns.
- `frag_clr_move_rts_3`: Short code fragment that clears the memory at an offset from a6, then copies 19840 to the memory at an offset from a6, then copies the memory at an offset from a1 to the memory at an offset from a6, then returns.
- `frag_pea_bra_6`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then jumps to another point in the code.
- `frag_lsl_or_ext_lea_adda_move_rts_2`: Short code fragment that shifts d1 left by 4, then merges d2 into d1, then shifts d1 left by 4, then merges d3 into d1, then sign-extends d0, then loads the address of a fixed memory address into a1, then adds d0 to a1 (2 times in a row), then copies d1 to the memory at a1, then returns.
- `read_byte_from_table_2`: Computes an address from a table pointer at offset 4 of a0 scaled by an input value, then returns a byte formed by OR-ing the byte at that address with the next byte shifted left by four bits.
- `frag_move_lsr_andi_rts_2`: Short code fragment that copies a fixed memory address to d0, then shifts d0 right by 8, then masks d0 with 511, then returns.
- `check_collision_bits`: Performs collision detection by checking bits in a memory structure using calculated offsets, then returns a bitmask representing which bits were set during the check.
- `set_collision_bits`: Sets bits in a memory structure based on calculated offsets and bit positions, returning a value that represents the state of previously checked bits.
- `frag_movem_bsr_moveq_move_not_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then loads 0 into d0, then loads 0 into d1, then copies 319 to d2, then loads 56 into d3, then inverts d3, then calls another routine, then restores saved registers from the stack, then returns.
- `perform_bitwise_operations`: Saves registers to the stack, performs calculations using word-sized values, calls another routine, and then restores registers before returning.
- `frag_bclr_add_lea_move_rts_2`: Short code fragment that clears bit d0 of the memory at an offset from a6, then adds d0 to d0 (2 times in a row), then loads the address of a location in the code into a0, then copies an address to an indexed entry from a0, then returns.
- `manage_bit_flags`: Sets bits in a flag byte at offset 166 of the structure in a6, updates a word value at offset 10 of the structure in a0, and returns the updated value.
- `frag_moveq_move_lsl_lea_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a1 to d0, then shifts d0 left by 2, then loads the address of a location in the code into a0, then copies a2 to an indexed entry from a0, then copies 32800 to a fixed memory address, then returns.
- `calculate_and_store_values_2`: Computes several values from the input registers and a pointer derived from offset 10 of the structure in a1, then writes four bytes to consecutive offsets of the resulting buffer.
