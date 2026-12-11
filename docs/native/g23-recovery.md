# Game 23 (WWFEuropeanRampageTour v1.0 1298): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00023). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4383965 top-level bytes in 47 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 31 of 31 units identical (bytes and relocations), 145 raw-word lines |
| Functions named and described | pass, 345 of 345 named (0 author symbols), 345 of 345 described (114 by rule, 113 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5776 of 5776 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 18303 bytes, 17 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9177 of 9178 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 218231 |
| code | 29110 |
| data | 4133118 |
| padding | 2 |
| unused | 3504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 238 | 30 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.2 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 1332 | 29 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 838 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 595 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 448 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 172 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 196 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 123 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 156 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 106 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2728 | 123 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 527 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 838 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 55 | 30 |
| Disk.1:chunks 1884-1950 (bytes 482304-499456)#unpacked (raw code file, load address unknown) | 1 | 710 | 17 |

## Cases handled

- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: raw disk image (958464 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: raw disk image (970752 bytes, no filesystem): matched against track-loaded segments in 256-byte chunks
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298.hdf: hard-disk image (AmigaDOS OFS, 4672 blocks): its filesystem parses and all 8 files in it are byte-identical to the extracted tree WWFEuropeanRampageTour_v1.0_1298_hdf, which is recovered file by file; no block outside the filesystem holds data
- 7 logged WHDLoad disk loads recovered as units built from the disk image bytes
- runtime segment an address: 352 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 588 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 197 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 62 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 50 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 112 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 57 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 2238 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 499 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 326 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: 6 logged loads cover 481824 bytes of the image
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: chunks 1-1 (bytes 256-512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.07)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: chunks 1884-1950 (bytes 482304-499456) hold a RNC1: Rob Northen RNC1 Compressor stream (17152 -> 18303 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1:chunks 1884-1950 (bytes 482304-499456)#unpacked: high-entropy data file (7.66 bits/byte), classified as packed data
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1:chunks 1884-1950 (bytes 482304-499456)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: chunks 1952-2074 (bytes 499712-531200) hold a RNC1: Rob Northen RNC1 Compressor stream (31488 -> 37938 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: chunks 2076-2494 (bytes 531456-638720) hold a RNC1: Rob Northen RNC1 Compressor stream (107264 -> 126272 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: chunks 2496-2846 (bytes 638976-728832) hold a RNC1: Rob Northen RNC1 Compressor stream (89856 -> 111630 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.1: chunks 2848-3743 (bytes 729088-958464) hold a RNC1: Rob Northen RNC1 Compressor stream (229376 -> 28886 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: 1 logged loads cover 48 bytes of the image
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 1-398 (bytes 256-102144) hold 2 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 99% of the bytes
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 400-760 (bytes 102400-194816) hold a RNC1: Rob Northen RNC1 Compressor stream (92416 -> 84480 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 762-944 (bytes 195072-241920) hold a RNC1: Rob Northen RNC1 Compressor stream (46848 -> 84480 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 946-1128 (bytes 242176-289024) hold a RNC1: Rob Northen RNC1 Compressor stream (46848 -> 84480 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 1130-1806 (bytes 289280-462592) hold a RNC1: Rob Northen RNC1 Compressor stream (173312 -> 84480 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 1808-2126 (bytes 462848-544512) hold a RNC1: Rob Northen RNC1 Compressor stream (81664 -> 84480 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 2128-2212 (bytes 544768-566528) hold a RNC1: Rob Northen RNC1 Compressor stream (21760 -> 41600 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 2214-2372 (bytes 566784-607488) hold a RNC1: Rob Northen RNC1 Compressor stream (40704 -> 41600 bytes)
- WWFEuropeanRampageTour_v1.0_1298/WWFEuropeanRampageTour_v1.0_1298_hdf/WWFEuropeanRampageTour/Disk.2: chunks 2374-3791 (bytes 607744-970752) hold a RNC1: Rob Northen RNC1 Compressor stream (363008 -> 41600 bytes)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `disk_track_read_retry_loop` (Disk.1 +an address loaded at an address (270848 bytes)): Sets up CIA and custom chip registers for disk DMA, then reads a track's sectors from the buffer at a0, retrying on errors and toggling the disk select line via CIAB. Kind: disk track read retry loop with timing/error sensitivity. Pass path: the branch returning CONCAT22(uVar1,in_D0w) where in_D0w >= 0.
- `initialize_render_data` (chunks 1884-1950 (bytes 482304-499456)#unpacked (raw code file, load address unknown)): Initializes rendering data by setting up bit patterns and offsets based on input parameters, then configures hardware registers for display and input handling. Kind: disk hardware check. Pass path: The routine initializes render data based on hardware-specific values (ADKCON, DSKSYNC), suggesting a check against disk drive configuration or track sync patterns. A successful check would proceed with normal rendering initialization; the .

## Functions


### game.slave

- `return_minus_one_at_entry`: Loads the immediate value minus one into d0 and returns immediately, providing a constant return value at program entry.
- `store_a0_and_check_rom_checksum`: Saves a0 to a global, loads a base pointer into a5 and stores it at absolute address four, calls a checksum routine, compares d0 with a magic value, then sets up a callback and jumps through a5.
- `verify_rom_then_call_callback`: Saves d0-d1 and a0-a2, checksums memory at a fixed address, compares the result with a magic value, invokes a callback through a2, restores registers, loads a word from offset forty of a6 into d2 and returns.
- `dispatch_by_loaded_overlay_id`: Saves d0-d1/a0-a2, calls the overlay loader with identifier a fixed address, then compares the returned word against two known overlay ids and jumps through the selected handler table entry.
- `install_trampoline_and_call_library`: Writes a jump instruction and target address into the buffer at a0, calls library offset 32 via a2, restores registers, then jumps through the new trampoline and returns the loaded a0.
- `clear_intreq_bit_and_rte`: Writes 8192 to the INTREQ hardware register to acknowledge an interrupt, executes four no-ops for timing, and returns from the exception with rte.
- `store_incremented_byte_to_global`: Pushes a0, increments the low byte of d0, and if the result is nonzero stores that byte to a program-counter-relative global, then restores a0 and returns.
- `call_library_offset_and_return_handle`: Saves d0-d1 and a0-a2, loads a program-counter-relative string into a0, calls offset 100 of the library base at a program-counter-relative pointer, restores registers, returns the call result in d0 and 58 in d1.
- `seed_register_rotation_constants`: Loads a fixed 32-bit constant into d0, stores it to absolute address 128, then copies rotated variants of it into d5, d2, d3, d4, d6 and d7 before returning.
- `clear_byte_and_rotate_d0`: Clears the byte at offset 3072 from a0, complements all bits of d0, rotates d0 right by one bit, then branches back to an earlier address.
- `toggle_global_flag_bits`: Saves a0 on the stack, loads a nearby program-relative address into a0, exclusive-ORs the byte there with 3, restores a0 and returns.
- `compute_screen_offset_and_call_blit`: Uses d0 as an index into a coordinate table, computes a byte offset from the table entries, adds it to a0, calls a library routine through a2, and returns the adjusted a0.
- `open_two_libraries_and_close_first`: Saves d1 and a0-a2, opens two libraries via the exec library vector at offset 40 using names at two pc-relative addresses, then closes the first library via vector offset 48 and restores registers.
- `close_exec_library_via_vector`: Saves d1 and a0-a2, loads the exec library base from a pc-relative pointer, calls its close-library vector at offset 48, then restores registers and returns.
- `wait_for_vertical_position_change`: Saves d0-d1, reads the VHPOSR hardware register repeatedly up to seven times until its value changes, then restores registers and returns.
- `spin_in_infinite_loop`: Reads the vertical-position hardware register and then enters an infinite loop, never returning to its caller.
- `frag_move_bra`: Short code fragment that copies d0 to the memory at an offset from a0, then jumps to another point in the code.
- `write_d1_to_a0_offset_58`: Stores the low word of d1 into memory at offset 88 from a0, then branches to a wait loop that polls bit 6 of the byte at offset 2 of a0.
- `write_d3_to_a0_offset_58`: Stores the low word of d3 into memory at offset 88 from a0, then branches to a wait loop that polls bit 6 of the byte at offset 2 of a0.
- `store_a3_and_d0_into_a5_struct`: Writes the long value of a3 to offset 84 from a5 and the low word of d0 to offset 88 from a5, then branches to a later address.
- `store_a1_and_d3_into_a5_struct`: Writes the longword in a1 to offset 84 of the a5 structure and the word in d3 to offset 88, then branches onward.
- `write_audio_period_and_wait_busy`: Stores the word value 13322 at offset 88 of the a0 structure, then waits while bit 6 of the byte at offset 2 stays set.
- `or_d2_into_d3_store_word`: Combines d2 into d3 with a word OR, stores the result at offset 88 of the a5 structure, then branches onward.
- `copy_long_and_two_words_advance_a0`: Copies a longword from (a0) to (a1), then a word from (a0) to (a4) and another word to (a3), advancing a0 past all three, then branches onward.
- `store_d0_word_and_clear_a6_field`: Stores the low word of d0 at offset 88 of a0, calls a nearby routine, clears the longword at offset 238 of a6, and returns.
- `wait_for_bit6_clear_in_status_word`: Tests bit 6 of the word at offset 2 of a0 (or a5 on the second path), branching back while it is set and returning once it clears.
- `call_library_offset_24_preserving_regs`: Saves d0-d1 and a0-a2 on the stack, loads the library base from a pc-relative longword, calls the routine at offset 24 of it, then restores the registers and returns.
- `call_library_offset_32_preserving_regs`: Saves d0-d1 and a0-a2 on the stack, loads the library base from a pc-relative longword, calls the routine at offset 32 of it, then restores the registers and returns.
- `library_base_stub_ori_pea_branch`: Clears the low byte of d0 with an ori, pushes the longword at address minus one as a pea, then branches forward to the following code; the bytes are a small stub, not a loop.
- `push_two_pea_values_and_return`: Pushes the immediate values 5 and 9 onto the stack via pea, adjusts the stack pointer by four, then returns to the caller.

### logged disk load from Disk.1

- `main_game_loop_setup_and_frame_sequencer`: Sets supervisor stack, initializes copper and bitplanes, then repeatedly runs the frame sequencer, waits on the vertical position register, and advances the scripted animation index.
- `init_custom_chips_and_copper_list`: Silences interrupts and DMA, configures CIAA and CIAB ports, installs vertical blank and copper interrupt vectors, sets display and copper registers, copies the copper list to chip memory and enables DMA.
- `ciaa_fire_button_toggle_keymap_bit`: Interrupt handler saves a0/d0, acknowledges INTREQ bit 3, reads CIAA_PRA fire button, toggles a byte in the keymap table indexed by the inverted rotated button value, then restores registers and returns from exception.
- `vblank_read_joystick_and_fire_edges`: Vertical blank interrupt saves all registers, increments a frame counter, calls the copper/audio update, builds a button bitmask from joystick direction bytes and CIAA_PRA fire bits, stores newly pressed edges, calls the game tick, restores registers and returns from exception.
- `scale_32_words_by_volume_nibbles`: Reads a signed volume step from a6 offset 1, advances it toward zero, then scales 32 words from the source pointer into the destination pointer by multiplying each nibble, optionally inverting the result when a6 offset 39 is set.
- `scramble_d0_bit_permutation`: Masks d0 with 771, derives a shifted copy in d1, XORs them, then rotates and add-extends bytes to produce a permuted result in d0 and d1 before returning.
- `setup_a1_from_pc_relative_table`: Loads a PC-relative table into a0, scales d0 by eight, adds the table entry at that offset to a1, stores a1 at offset 14 of a6, and advances a0 by the table word.
- `reconstruct_and_copy_buffer`: This routine reconstructs a sequence of 16-bit or 32-bit values from a source memory range and copies or copies-back a block of data to a stack-allocated buffer.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `mask_d0_with_d6_and_refill_bits`: Masks d0 with d6, subtracts d1 from d7 and, if the bit budget went negative, calls the refill routine before shifting d6 right by d1 and returning the masked value.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `read_four_bytes_into_d0`: Loads four bytes from the address in a0 into the low bytes of d0, advancing a0 by four, then returns.
- `decode_and_fill_table`: The routine reads a count, fills a buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.
- `dispatch_compressed_block_decoder`: Uses d0 as an index into tables at fixed addresses to compute a0 and a1 pointers, then branches to the shared decompression entry point.
- `write_f0_and_wait_for_clear`: Writes the byte value 240 to offset 1 of the a6 structure, then spins reading that same byte until it becomes zero before returning.
- `set_two_control_bytes`: Writes the byte value 16 to offset 1 of the a6 structure and the byte value 1 to offset 0, then returns to the caller.
- `copy_ten_thousand_longwords`: Copies 10000 longwords from the source address in a0 to the destination address in a1, incrementing both pointers, then returns.
- `blit_sprite_to_two_buffers`: Looks up a word offset from a table using d1, adds d0 twice, then programs the blitter with modulo, size and pointers to copy a sprite from one buffer to two destinations, waiting on blitter busy between four chunks.
- `blit_sprite_to_single_buffer`: Computes a table-based offset from d1 and d0, sets blitter modulo and size registers, then copies a sprite from the a0 source into one destination buffer in four chunks while polling the blitter busy bit.
- `xor_decompress_into_buffer`: Decodes a run-length stream from a2 into a1, using a3 as XOR key data, copying or XORing words and longwords until the output reaches the end pointer, then returns.
- `swap_copper_list_pointer_pair`: Swaps the two longwords at offsets 2 and 6 of the a6 structure, then writes the new value and four values incremented by 8000 into the copper list at a0.
- `draw_four_line_edges`: Saves d0,d1,d2,d3 into d6,d7,a3,a4, then calls the line routine four times to draw the four edges of a rectangle between the given coordinates.
- `blitter_fill_rect_with_pattern`: Computes a rectangle from d0-d3, builds blitter control words and modulo values, then programs the blitter registers to fill five successive screen rows with the pattern data.
- `disk_track_read_retry_loop`: Sets up CIA and custom chip registers for disk DMA, then reads a track's sectors from the buffer at a0, retrying on errors and toggling the disk select line via CIAB.
- `disk_select_pulse_delay`: Clears then sets bit 0 of CIAB port A to pulse the disk select line, inserts two nops for timing, and loads 2404 into d0 before falling through.
- `write_disk_sync_and_wait_ready`: Writes the low byte of d0 to CIAA offset 1536 and the high byte to offset 1792, then waits until bit 1 of CIAA offset 3328 is set before returning.
- `wait_blitter_done_and_store_status`: Stores a1 into offset 32 of a5, writes 38940 twice to the custom chip register at offset 36, polls bit 1 of offset 30 until set, saves it to offset 156, then writes 16384 to offset 36.
- `decode_planar_bitmap_to_chunky`: Checks for a sync word, skips to a plane offset scaled by d0, then converts 128 pairs of bitplane longs into chunky pixels at a0 using a a fixed address mask and accumulates a checksum in d1.
- `relocate_offset_table_entries`: Saves a0, calls a routine with a pc-relative table, restores a0, then adds a0 to each of 59 word-indexed long entries in a pc-relative offset table.

### logged disk load from Disk.1

- `frag_move_sge_or_moveq_rtr`: Short code fragment that copies an indexed entry from a1 to the top of the stack, then sets d0 if the comparison was greater or equal, then copies the memory just below a1 (moving a1 down) to d5, then merges a fixed memory address into d1, then loads 179 into d2, then restores the condition codes and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `branch_to_audio_init_body`: Executes an unconditional branch to a target further ahead in the same segment, transferring control without touching any registers or memory.
- `branch_to_audio_init_alternate`: Executes an unconditional branch to a nearby target in the same segment, transferring control without modifying registers or memory.
- `init_audio_channels_and_interrupts`: Scans a table to pick a free audio slot, clears thirty channel structures, stores pointers, then programs CIAA, interrupt and DMA registers to enable audio playback.
- `init_four_audio_channels_and_volume`: Points a5 at each of the four audio channel register blocks and calls the channel setup routine with a parameter block, then loads the volume table and sets the master volume word.
- `copy_sound_entry_and_check_type`: Copies the longword at a0 plus d1 into the sound entry at a6, reads the type byte, and if it equals fifteen stores the following byte to the effect flag and clears the next flag.
- `decode_and_start_sound_entry`: Fetches a sound entry, decodes its type and volume, fills the channel structure from the sample table, sets the audio period and DMA mask, and starts playback.
- `ciab_timer_interrupt_disable_dma_and_ack`: Saves d0, stores a pointer at address 120, reads CIAB interrupt control, writes 2 to CIAB timer high, sets DMAEN with bit 15 in DMACON, restores d0, acknowledges INTREQ bit 13 and returns from interrupt.
- `ciab_interrupt_ack_and_return`: Saves d0-d1 and a0/a5-a6, reads the CIAB interrupt control register into d0, calls the sound service routine, restores the registers, acknowledges interrupt bit 13 in INTREQ and returns from the exception.
- `set_audio_periods_and_volume_step`: Points a5 at the custom chip base, copies four audio channel pointer and length pairs from tables into AUD0-AUD3 registers, then adjusts the volume step counter and channel index in the sound state bytes.
- `dispatch_entity_action_by_low_nibble`: Calls a setup routine, reads the action code from the low nibble of the word at offset 2 of a6, and branches to the matching action handler, copying a6 offset 16 to a5 offset 6 first.
- `select_and_apply_entity_movement_step`: Copies a6 offset 16 to a5 offset 6, then either picks a table entry by direction nibble or adds/subtracts a masked step from the position word at a6 offset 16, clamping it between 113 and 856.
- `find_nearest_waypoint_and_set_target`: Scans a 74-byte waypoint table for the first entry not below the position at a6 offset 0, stores the chosen waypoint at a6 offset 24, and sets the direction flag at a6 offset 22.
- `update_vertical_velocity_and_clamp`: Reads the vertical speed and direction fields at offsets 24 and 22 of the object, adds or subtracts the speed byte at offset 23 from the position at offset 16, clamps the position, then looks up a table entry and stores the result at offset 6 of a5.
- `update_horizontal_velocity_and_angle`: Computes a horizontal velocity from the angle byte at offset 27 and the speed nibble at offset 26 using a sine table, adds it to the position at offset 16, stores the result at offset 6 of a5 and advances the angle.
- `dispatch_control_command_nibbles`: Calls a setup routine, then dispatches on the low nibble of the command byte at offset 2 and the high nibble of the byte at offset 3, handling joystick fire bit writes to CIAA and updating object fields.
- `sound_command_dispatch_by_nibble`: Reads the low nibble of the command byte at offset 3 of the sound structure and branches to the matching sound command, handling volume, period, DMA enable and channel selection through a5 and the sound state bytes.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `inline_data_table_after_code`: These two words are data bytes reached by a pc-relative lea, not executable code; they are read as a table by callers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_blit_and_interrupt_routines`: A large routine that calls chip-to-chip and chip-to-buffer blit subroutines with table-indexed offsets, saves registers d0-d3 into d6, d7, a3, a4 for deferred use, passes through jump-table entries to other code via absolute jumps, and touches INTENA, DMACON, INTREQ, VHPOSR, and BLTCON0 custom chip registers during its execution.
- `initialize_custom_and_cias`: Configures CIA-A and CIA-B data direction, interrupt control, and mask registers, installs two vector handlers, copies a 58-long table of coprocessor instructions to chip memory at offset a fixed address, then programs the custom display (BPLCON0, BPLCON1, BPLCON2, COP1LCH, COPJMP1), enables interrupts via INTENA and DMACON, sets supervisor mode, and returns.
- `handle_cia_timer_interrupt`: Clears the CIA-A timer interrupt request bit in the custom INTREQ register, then checks CIAA_ICR for a timer-A trigger.
- `poll_joysticks_and_fire_buttons`: Saves all registers, sets custom INTREQ to trigger a vertical-blank-like interrupt request, increments a global frame counter, and calls another routine.
- `scale_word_table_entries`: Reads a signed counter at offset 1 of the structure in a6; if zero it returns immediately.
- `compute_packed_bitwise_result`: Masks d0 with the constant 771, then performs a sequence of shifts, XORs, and extended rotates to compute a multi-field bitwise transformation.
- `blit_chip_to_chip_with_wait`: Computes a chip-memory offset from a table indexed by d1, then adds it to two base addresses for source and destination in chip RAM. It calculates bltcon-size values from d2 and d3, disables DMA, sets BLTCON0 to a fixed address (no fetch, move mode), writes the computed size to BLTSIZE, loads BLTAPTH and BLTDPTH with the two chip addresses, and writes BLTAMOD and BLTDMOD.
- `blit_chip_to_given_buffer`: Similar to the previous blit routine but takes the destination buffer address in a0 instead of computing it from chip RAM. It computes a source offset from a table indexed by d1, adds it to a chip-RAM base address for the source, calculates BLTSIZE and BLTAMOD/BLTDMOD from d2 and d3, sets BLTAPTH to the caller-supplied buffer in a1 and BLTDPTH to the computed chip source.
- `dispatch_four_blit_subroutine_calls`: Saves d0, d1, d2, and d3 into d6, d7, a3, and a4.
- `blit_with_modulo_and_wait`: Swaps d1 and d2, ensures d1 is the smaller coordinate, computes a chip-RAM source address from a table indexed by d1 added to a base.
- `jump_vector_entry_2`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_regs_and_run_game_init`: Stores d1-d5 into the a6 frame, clears a 218-byte buffer, calls several setup routines, runs two indirect code pointers, and then loops forever.
- `delayed_state_transition_timer`: Checks a6 frame flags and a countdown at offset 38; when it expires, waits on a byte, clears a 218-byte buffer, calls setup routines and jumps into the main loop.
- `dispatch_indexed_jump_table`: Reads a word from the structure at a6, doubles it, adds the offset from the table after the current instruction, and jumps to the resulting address.
- `copy_indexed_word_and_clear_target`: Loads a pointer from offset 46 of a6, copies an indexed word from a6 into its offset 14 field, then clears offset 14 of the pointer at offset 92.
- `copy_two_indexed_words_to_globals`: Copies two words indexed by the values at offsets 2 and 4 of a6 into two fixed global memory locations, then returns.
- `update_sprite_positions`: Copies sprite position data from a global structure to two target locations and clears specific fields in those targets.
- `check_zone_bounds_negative_flag`: Reads word at a0 and, when the zero flag is set, returns -1 if it is negative and below the threshold, else 0; otherwise checks x and y bounds at offsets 0 and 8 and returns -1 or 0 in d0.
- `check_zone_bounds_positive_side`: Reads word at a0; if negative, verifies it is not below the lower limit and that the word at offset 8 lies between the two bounds, returning -1 or 0 in d0.
- `check_x_at_least_123`: Loads the word at a0 into d0, branches away if it is negative or less than 123, otherwise sets d0 to -1 and returns.
- `check_entity_offscreen_vertical_band`: Reads word fields at offsets 0, 8 and 16 of the structure pointed to by a0 and returns -1 only when the entity is active, within the vertical band and horizontally close enough; otherwise returns 0.
- `check_entity_alternate_band_test`: Reads the same a0 word fields but returns -1 when the entity is inactive or outside the alternate vertical band, and 0 when it is active and inside the band.
- `build_four_sprite_descriptors_from_table`: Clears a block of bytes, then copies four records from a source table into a destination buffer, filling in sprite pointers, dimensions and per-entry table values before storing the resulting pointers into globals and the a6 structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_buffer`: Processes input buffer data by reading bytes and updating internal state variables based on conditional checks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `play_rs_m1500_entry_sequence`: Runs a 25-instruction sequence in the play-rs-m1500 runtime segment, entered from outside static flow during the reference run.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_entity_state`: Initializes entity state variables including counters, flags and position values based on input parameters and conditional logic.
- `increment_attack_counter_and_reset_state`: Reads a signed word from a0, takes its absolute value, and for state 70 or 21 increments a byte counter at offset 30 or 15; when the counter reaches 25 it resets state fields and loads animation pointers from a table.
- `update_directional_state_with_timer`: Stores a value from a1 into offset 50 of the structure in a0, clears the word at offset 53, then checks that the type at offset 0 is not -240 and the state field at offset 4 is between 21 and 62.
- `set_attack_pose_for_direction`: Checks the sign of the word at a0 shifted right by four; for direction -8 or 7 with matching target fields it writes pose values -120 or 114 into a0 and sets state 63.
- `set_attack_pose_and_advance_state`: Skips if byte at offset 37 is 8; for direction -8 or 7 with allowed target fields it writes pose values -120 or 114, sets state 21, then advances the state machine and reloads animation pointers.
- `compare_offsets_and_swap_pointers`: Loads byte at offset 31 from a0 into d0, compares it with the byte at offset 31 from a1, and if a0's is not lower swaps a1 and a0, clears byte at offset 66 of a6, loads 704 into d0 and 712 into d1, then branches away.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_adda_lea_jmp`: Short code fragment that copies a1 to the memory at an offset from a6, then adds an indexed entry from a0 to a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `select_opponent_and_swap_x_positions`: Checks the opponent's byte at offset 31; if above 2, clears the active flag, stores the opponent pointer at offset 58, and swaps the two objects' word values at offset 8.
- `decrement_timer_and_advance_attack_phase`: Decrements the word timer at offset 68; when it expires or an attack byte at offset 30 equals 7, resets both objects' attack bytes and increments the phase byte at offset 31.
- `relink_object_after_attack_animation`: For objects with word at offset 8 zero and word at offset 4 between 44 and 64, relinks the object from its offset 46 pointer, adjusts position and offset 4, and patches pointer fields.
- `reset_animation_pointers_and_counter`: Tests the word at offset 12 of the a0 structure; if nonzero loads the address of a nearby table into a1, then stores a1 at offsets 96 and 100 of a0 and clears the word at offset 106.
- `scale_duration_by_ratio`: Sets the word at offset 30 of a0 to the maximum, then if the word at offset 50 of a0 is nonzero computes a scaled value from a1's offsets 54 and 50 divided by a0's offset 50 and stores it at offset 30.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `setup_blitter_parameters`: Configures blitter registers with calculated parameters including source and destination addresses, size values, and modifies DMA control register settings before initiating blitter operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `input_axis_and_button_dispatch`: Calls several input polling routines, inspects the returned direction and button bits, adjusts the word at offset 8 of a0, and updates bytes at offsets 31, 66 and 67 of a6 based on the results.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `advance_animation_frame_or_clear_timer`: Increments the byte at offset 30 of the structure pointed to by a0, clears the long at offset 84 when the frame count exceeds 4 or a flag is set, and tests bits of d0 against the word at offset 12.
- `thirty_seven_instruction_runtime_block`: A 37-instruction block in the play runtime segment entered from outside static flow; the decompiler timed out, so only its size and entry context are known.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jmp`: Short code fragment that copies a2 to the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_position_with_directional_check`: When the zero flag is clear, calls another routine and if still not zero decrements the word at offset 0 of the structure in a0 by 3.
- `increment_position_with_directional_check`: Reads the absolute value of the word at offset 0 of the structure in a0 and tests whether the field at offset 8 is zero with that value above 63, or whether offset 8 is nonzero and offset 4 is between 20 and 70.
- `frag_tst_beq_btst_bne_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests bit 3 of d0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `frag_tst_beq_btst_bne_clr_rts_addq`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests bit 2 of d0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns, then tests bit 7 of d1, then branches if the last result was zero, then adds 1 to the memory at an offset from a0, then returns.
- `increment_counter_check_input`: Increments a 16-bit counter at offset 32 of the structure pointed to by a0.
- `initialize_state_phase_one`: Tests the byte at offset 66 of the structure in a6; if zero and the word at offset 70 is non-negative, it sets that byte to 255, writes 1 to offset 67, stores 200 as a word at offset 68, clears bytes at offset 32 of both a0 and a1, sets the word at offset 70 to 1, and stores a code pointer at offset 62.
- `initialize_state_phase_two`: Tests the byte at offset 66 of the structure in a6; if zero and the word at offset 70 is non-negative, it sets that byte to 255, writes 1 to offset 67, stores 200 as a word at offset 68, clears bytes at offset 32 of both a0 and a1, sets the word at offset 70 to 2, and stores a code pointer at offset 62.
- `frag_cmpi_beq_tst_rts_btst_bne_clr`: Short code fragment that compares the memory at an offset from a1 with 80, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was zero, then returns, then tests bit 7 of the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `reset_object_with_table_lookup`: When bit 7 of d1 is set, the word at offset 20 of the structure in a6 is set to 1 and the byte at offset 72 is checked against 4.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_lea_jmp`: Short code fragment that adds d0 to d0, then loads the address of a fixed memory address into a5, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_object_with_directional_offset`: When bit 7 of d1 is set, the word at offset 20 of a6 is set to 1 and the byte at offset 72 is checked against 4.
- `clamp_state_and_advance_position`: Checks the field at offset 8 of the structure in a0; if zero it returns when offset 4 is below 64, otherwise sets result to 656.
- `clamp_low_state_and_advance_position`: Checks the field at offset 8 of the structure in a0; if zero it returns when offset 4 exceeds 21, otherwise sets result to 664.
- `toggle_flag_and_increment_counter`: Tests the byte at offset 31 of a1; if zero it checks the byte at offset 30 of a0.
- `check_object_state_transition`: Checks flags at offset 31 of two structures, then based on a distance threshold (compared against constants 149 and 168) and flag bits in D1, either resets fields or selects a speed value from a byte at offset 14 using bit tests (yielding 624, 216, or 224), then loads pointer data from a global table indexed by the structure's field at offset 12 and stores it into offsets 96, 100, and 84 of the first structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_lea_jsr_move_add_dbra_rts`: Short code fragment that copies the top of the stack to a0, then loads the address of a location in the code into a1, then calls another routine, then copies the memory at a1 (advancing a1) to d2, then adds d0 to an indexed entry from a0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `select_animation_and_load_framedata`: Tests whether the word at offset 8 of the structure in a0 is zero to choose among four animation indices (544, 528, or 560) based on the sign and magnitude of the word at offset 0.
- `frag_cmpi_bne_bgt_clr_rts_subq`: Short code fragment that compares the memory at an offset from a0 with 47, then branches if the last result was not zero, then compares the memory at a0 with 65412, then branches if the comparison was greater, then clears the memory at an offset from a0, then returns, then subtracts 4 from the memory at a0, then returns.
- `frag_cmpi_bne_blt_clr_rts`: Short code fragment that compares the memory at an offset from a0 with 37, then branches if the last result was not zero, then compares the memory at a0 with 124, then branches if the comparison was less, then clears the memory at an offset from a0, then returns.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 4 to (a0), then returns.
- `frag_subq_bpl_move_cmpi_beq_addq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then copies the memory at an offset from a0 to the memory at an offset from a0, then compares the memory at an offset from a0 with 78, then branches if the last result was zero, then adds 1 to the memory at an offset from a0, then returns.
- `decrement_timer_or_switch_animation`: If the word at offset 60 of the structure in a0 is nonzero it decrements it and returns.
- `decrement_timer_or_flip_animation`: If the word at offset 60 of the structure in a0 is nonzero it decrements it and returns.
- `frag_tst_bpl_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then clears the memory at an offset from a0, then returns.
- `frag_tst_beq_cmpi_bne_btst_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a1 with 80, then branches if the last result was not zero, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `initialize_countdown_from_offset_50`: Tests that the byte at offset 31 of the structure in a0 is nonzero, the byte at offset 19 is zero, and the word at offset 60 is zero; if all conditions hold, it computes 150 minus the word at offset 50 and stores the result into offset 60, then sets the byte at offset 19 to 255.
- `init_fragment_from_table_2`: Stores an index at offset 10 of the structure in a0, computes a table entry offset by multiplying the value at offset 12 by 4 and adding it to a base address, then reads pointers from that entry into offsets 96, 100 and 84 of the structure.
- `init_fragment_from_table`: Stores an index at offset 10 of the structure in a0, computes a table entry offset by multiplying the value at offset 12 by 4 and adding the index, then resolves two relative pointers from a global table to set offsets 96, 100 and optionally 84.
- `decrement_counter_dispatch_or_load`: Decrements a 16-bit counter at offset 106 of the structure in a0; if still non-negative it returns, otherwise reads a signed word from the script stream in a1 and dispatches through a jump table for negative values.
- `toggle_and_set_bitfield_flags`: Reads a byte at offset 274 of the structure in a0, XORs bit (value mod 8) into the byte at offset 0 and another byte pointed to by a6, then ORs bit (value mod 32) into two bytes via a6; finally adds the word at offset 125 to the word at offset 1, clears four consecutive bytes starting at offset 85, and zeroes words at offsets 125 and 126.
- `frag_move_add_movea_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at a0, then copies the memory at an offset from a0 to a1, then returns.
- `frag_move_beq_clr_tst_bne_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies d0 to the memory at an offset from a0, then branches if the last result was zero, then clears the memory at an offset from a0, then copies 65535 to the memory at an offset from a0, then tests the memory at an offset from a6, then branches if the last result was not zero, then copies 100 to the memory at an offset from a0, then returns.
- `frag_move_add_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then adds d0 to the memory at a0, then copies the memory at a1 (advancing a1) to d0, then adds d0 to the memory at an offset from a0, then copies the memory at a1 (advancing a1) to d0, then adds d0 to the memory at an offset from a0, then returns.
- `frag_move_sub_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts d0 from the memory at an offset from a0, then returns.
- `frag_move_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then returns.
- `frag_move_cmp_blt_rts_addq`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then compares d0 with the memory at an offset from a0, then branches if the comparison was less, then copies d0 to the memory at an offset from a0, then returns, then adds 4 to a7, then returns.
- `frag_eori_rts`: Short code fragment that exclusive-ors 1 into the memory at an offset from a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0 (2 times in a row), then returns.
- `frag_move_add_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at a0, then copies the memory at a1 (advancing a1) to d0, then jumps to another point in the code.
- `frag_move_rts_3`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then returns.
- `frag_btst_beq_addq_rts`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then adds 4 to a7, then returns.
- `frag_st_clr_move_rts`: Short code fragment that sets the memory at an offset from a0 to all ones, then clears the memory at an offset from a0, then copies the memory at a1 (advancing a1) to the memory at an offset from a0, then returns.
- `frag_clr_tst_bne_addq_rts`: Short code fragment that clears the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a0 to a3, then copies the memory at a3 to the memory at a0, then returns.
- `frag_move_st_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sets an indexed entry from a0 to all ones, then returns.
- `frag_move_sf_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then clears an indexed entry from a0, then returns.
- `frag_movea_move_eor_bne_add_rts`: Short code fragment that copies the memory at an offset from a0 to a3, then copies the memory at a1 (advancing a1) to d0, then copies the memory at an offset from a0 to d1, then copies the memory at an offset from a3 to d2, then exclusive-ors d1 into d2, then branches if the last result was not zero, then adds the memory at an offset from a3 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_move_cmp_bgt_ext_adda_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies the memory at a1 (advancing a1) to d1, then compares d0 with the memory at an offset from a0, then branches if the comparison was greater, then sign-extends d1, then adds d1 to a1, then returns.
- `frag_btst_bne_addq_rts`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was not zero, then adds 4 to a7, then returns.
- `frag_move_rts_4`: Short code fragment that copies a1 to the memory at an offset from a0, then returns.
- `frag_move_movea_sub_bpl_clr_rts`: Short code fragment that copies 1 to the memory at an offset from a6, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a3 to d0, then subtracts d0 from the memory at an offset from a0, then branches if the last result was not negative, then clears the memory at an offset from a0, then returns.
- `set_flag_and_clamp_offset_50`: Stores 1 into word offset 20 of the structure in a6, then if the byte at offset 19 of the object in a0 is zero and the word at offset 60 is also zero, computes 150 minus the word at offset 50 into offset 60 and sets offset 19 to 255; afterwards subtracts the word at offset 54 from the word at offset 50 and stores the result back, clamping it to zero if negative.
- `frag_move_add_tst_bne_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then adds 2 to a1, then copies the memory at a1 (advancing a1) to d0, then jumps to another point in the code.
- `frag_move_moveq_bsr_movea_rts`: Short code fragment that copies 65280 to the memory at an offset from a6, then copies a0 to the stack, then loads 1 into d0, then copies the memory at an offset from a0 to d1, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_move_bsr_movea_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies a0 to the stack, then copies the memory at an offset from a0 to d1, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_move_rts_5`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then returns.
- `select_action_by_distance_and_type`: Computes the absolute difference between the word at offset 0 of two structures in a0 and a1 after adding 208 to each, then selects an index into a jump table based on that distance and whether the value at offset 10 of the second structure equals 80.
- `process_collision_between_structures`: Handles collision logic between two structures in a0 and a1 when a type code in d2 is 64 or 56, comparing their position words at offset 0 (with a bias of 208), checking the field at offset 12, and examining the type at offset 8.
- `frag_beq_bsr_move_sub_bpl_rts`: Short code fragment that branches if the last result was zero, then calls another routine, then copies 112 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 88 to d3, then returns.
- `frag_beq_bsr_move_sub_bpl_rts_2`: Short code fragment that branches if the last result was zero, then calls another routine, then copies 88 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 112 to d3, then returns.
- `frag_beq_bsr_move_rts`: Short code fragment that branches if the last result was zero, then calls another routine, then copies 128 to d3, then returns.
- `process_collision_between_structures_2`: Handles collision logic between two structures in a0 and a1 when a type code in d2 is 64, 56, or 72, comparing their position words at offset 8 (in bytes) to check proximity within 4 units.
- `frag_beq_tst_bne_move_bpl_neg_cmp_bgt_r`: Short code fragment that branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at a0 to d4, then branches if the last result was not negative, then negates d4, then compares d4 with 100, then branches if the comparison was greater, then copies 120 to d3, then returns.
- `compare_object_properties_for_match`: If the zero flag is not set, checks that word offset 16 of the structure in a0 is zero, then takes the absolute value of the word at offset 0 and compares it against thresholds 88 and 100 to select result constants; otherwise if word offset 12 of a0 equals word offset 12 of a1 and the difference of words at offset 8 is negative, selects one of two alternative result constants in d3.
- `frag_beq_move_sub_bpl_rts`: Short code fragment that branches if the last result was zero, then copies 144 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 136 to d3, then returns.
- `frag_beq_move_sub_bpl_rts_moveq`: Short code fragment that branches if the last result was zero, then copies 144 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 136 to d3, then returns, then loads 0 into d2, then returns.
- `check_proximity_and_bounds_overlap`: Computes the absolute difference between word offset 8 of two structures in a0 and a1; if less than 5, it indexes into a global table using word offset 104 shifted left by 3 from each structure, computes bounding coordinates by adding offset 208 plus word offset 124 plus table entries for both objects, then checks whether the two ranges overlap in both dimensions and returns minus one if they do.
- `check_object_proximity_collision`: Checks if the object in a1 is within five units of the object in a0 on one axis and overlapping on others using a lookup table, then updates health at offset 50 of a1, sets collision flags, increments counters based on a secondary table indexed by type, and branches to a handler with specific return values.
- `validate_object_field_ranges`: Reads the word at offset 8 of the structure in a0 and checks that it is greater than 16 and less than 70; then reads the word at offset 0, takes its absolute value, and checks that it is less than 169; if both conditions pass it returns minus one in d1, otherwise it returns zero.
- `swap_and_call_with_type_check`: Checks whether the word at offset 10 of the structure in a1 equals 80; if so it swaps the pointers in a0 and a1, then checks again after the swap.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `update_entity_state_machine`: Updates an entity's state machine by decrementing timers at offset 23, dispatching behavior via a jump table indexed by the state byte at offset 37, and checking proximity to a target entity pointer at offset 88.
- `set_condition_bits_from_offset_difference`: Subtracts the word at offset 8 of the structure in a1 from the word at offset 8 of the structure in a0; if the result is negative and greater than or equal to -3, it sets bit 0 of d0, otherwise if the result is positive and greater than 3, it sets bit 1 of d0.
- `frag_move_sub_bpl_cmp_bge_bset_bra`: Short code fragment that copies the memory at an offset from a0 to d1, then subtracts the memory at an offset from a1 from d1, then branches if the last result was not negative, then compares d1 with 65531, then branches if the comparison was greater or equal, then sets bit 0 of d0, then jumps to another point in the code.
- `frag_cmp_ble_bset_rts`: Short code fragment that compares d1 with 5, then branches if the comparison was less or equal, then sets bit 1 of d0, then returns.
- `process_entity_pair_interactions`: Processes interactions between two entity structures (pointed to by a0 and a1) based on their type fields at offset 10, comparing lane positions at offset 8 and row indices at offset 12.
- `advance_random_bit_generator_and_set`: Advances a 32-bit linear feedback shift register stored at offset 26 of the global structure in a6 by two iterations using bit masks and XOR, then uses the low bits to compute directional flags based on position differences between structures in a0 and a1.
- `compare_positions_and_set_direction_flags`: Checks that a word at offset 16 of the structure in a0 is zero and that a word at offset 10 of the structure in a1 equals 56 or 64, then compares halved values at offsets 0 versus 40 and 8 versus 42 of the first structure to set bits 3, 2, 1, or 0 in d0.
- `compare_distance_and_set_result`: Subtracts the value at a1 from the word at a0, shifts right by one, and branches on the sign: if zero it clears the byte at offset 37 of the structure in a0 and returns 128; if negative it returns 8; otherwise it returns 4.
- `compute_direction_bitfield`: Checks a flag at offset 44 of the structure in a0; if clear, sets it, calls a timer routine with value 80, and returns zero.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `select_random_direction_bitfield`: Stores 4 into byte 37 and clears byte 44 of the structure in a0, then calls another routine twice to obtain random values masked with 7 and 3.
- `decrement_timer_and_set_bit`: Checks a countdown byte at offset 44 of the structure in a0; if zero it initializes it to 20 and calls another routine with argument 80.
- `frag_cmpi_beq_clr_rts`: Short code fragment that compares the memory at an offset from a1 with 160, then branches if the last result was zero, then compares the memory at an offset from a1 with 168, then branches if the last result was zero, then compares the memory at an offset from a1 with 176, then branches if the last result was zero, then clears the memory at an offset from a0, then returns.
- `frag_cmpi_beq_clr_rts_2`: Short code fragment that compares the memory at an offset from a1 with 80, then branches if the last result was zero, then compares the memory at an offset from a1 with 48, then branches if the last result was zero, then clears the memory at an offset from a0, then returns.
- `frag_clr_rts_4`: Short code fragment that clears the memory at an offset from a0, then returns.
- `evaluate_proximity_and_return_constant`: Checks a countdown byte at offset 44 of the structure in a0 and if nonzero decrements it, clearing offset 37 when it reaches zero.
- `return_constant`: Returns the constant 8 in d0 to the caller without any other effect.
- `return_constant_2`: Returns the constant 128 in d0 to the caller without any other effect.
- `frag_addq_cmpi_beq_moveq_rts`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 2, then branches if the last result was zero, then loads 0 into d0, then returns.
- `frag_clr_rts_5`: Short code fragment that clears the memory at an offset from a0, then returns.
- `evaluate_distance_thresholds_and_flags`: Computes the difference between words at a0 and a1, negates if negative, and exits if the absolute value exceeds 68; otherwise it checks whether a word at offset 10 of a1 equals 160, 168, or 176, and on match stores 4 into byte 37 of a0, clears byte 44, pops the stack, and branches to another routine.
- `frag_clr_rts_6`: Short code fragment that clears the memory at an offset from a0, then returns.
- `check_type_and_distance_for_flag`: Checks whether the word at offset 10 of the structure in a1 equals 80 or 48, calling another routine if neither matches.
- `test_distance_sign_and_magnitude`: Subtracts the word at a1 from the word at a0; if the result is negative and its absolute value is less than 68 it re-reads the difference and returns 4 when that difference is non-negative, otherwise it falls through to return other constants.
- `return_constant_3`: Returns the constant 8 in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant 128 in d0 to the caller without any other effect.
- `increment_counter_and_check_limits`: Increments a byte at offset 44 of the structure in a0; if the result is less than or equal to 40 it returns the byte at offset 45, otherwise if equal to 45 it clears the byte at offset 37 before returning.
- `compare_coordinates_and_set_bits`: Checks whether a word at offset 10 of a0 is at most 40, then compares halved values from offsets 0 and 40 of a0 to set bit 3 in d0 on mismatch; it also compares words at offsets 8 and 42 to conditionally set bits 1 or 0, and increments a byte at offset 22 with a modulo-4 wrap that clears the state byte at offset 37 when it reaches zero.
- `update_object_direction_flags`: Reads fields at offsets 0, 8, 16, 42 and 44 of the structure in a0, computes direction bit flags by comparing offset 8 against thresholds at offsets 42 and 40, stores the resulting byte to offset 14 (or 15), and updates the state byte at offset 44 through a multi-phase transition.
- `handle_disk_change_interrupt`: On CIA-A disk change interrupt, sets timer interval to 2 ticks, enables timer start, calls a routine at offset a fixed address, waits for the interrupt flag to clear, then disables timer auto-load and stores the returned byte into a global variable while toggling bit 0 of a byte in a table indexed by the lower 7 bits of that value.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `handle_vblank_interrupt_and_poll_inputs`: Saves all registers, clears the custom interrupt request for vertical blank, increments two byte counters at offsets 80 and 81 of a global structure, then adjusts a volume ramp word at offset 18 using a direction flag at offset 20, clamping between 64 and 255.
- `start_audio_dma_playback_channel`: Waits until a word at offset 252 of the global structure in a6 is zero, then computes a chip memory address by shifting d0 left by 4 and adding to a base at work-RAM offset 368, storing it at offset 258.
- `cia_timer_irq_handler`: Copies ten bytes from a source buffer to a destination buffer using two pointers stored in a global structure, advances the source pointer by ten, writes a saved value to DMACON, reads CIAB interrupt control register and acknowledges the timer interrupt via INTREQ bit 13, sets CIAB timer A high byte to 2, stores its own address as the vector handler in a global variable, and returns from exception.
- `copy_cia_values_and_ack_interrupt`: Saves registers, reads CIAB interrupt control register, acknowledges interrupt request bit 13 in the custom chip, then copies a long word and a word from a source pointer at offset 102 of a local table to a destination pointer at offset 254, clears a word at offset 252 of that table, restores registers, and returns from exception.
- `init_custom_interrupts_vectors`: Disables all custom interrupts by writing 32767 to INTENA, DMACON, and INTREQ, configures CIA-A and CIA-B data direction and interrupt control registers, fills a table of 46 entries at chip RAM address 8 with a handler pointer, installs two exception vectors at offsets 104 and 108, clears two global words, then re-enables DMA and specific interrupts with DMACON set to 34784 and INTENA set to 49192.
- `init_custom_and_copy_tables`: Copies two tables into chip RAM, raises the interrupt priority level, installs an exception vector at offset 108 in a global variable, programs Amiga custom registers (display position, bitplane control, coprocessor jump), configures CIA-A for keyboard input and enables interrupts, then copies a third table.
- `scale_color_palette_entries`: Reads a signed step counter at offset 230 in a6, adjusts it toward or away from zero to produce a scale factor, then loops 32 times scaling each of three nibble fields (bits 8-11, 4-7, 0-3) of source words from the pointer at offset 38 and writing results as longwords through the pointer at offset 42.
- `copy_four_bitplane_pairs_to_screen`: Loads four pairs of source and destination addresses into registers a0 and a4, then calls another routine four times in sequence to copy bitplane data from each source address to the corresponding destination address.
- `or_combine_four_planes`: Loops 20 times, ORing together 10 bytes from four source buffers spaced 21120 bytes apart in a0 and writing the result as two longwords and one word to the destination pointed to by a4.
- `configure_blt_single_line`: Sets BLTCON0 to all-ones, BLFCON to a fixed address, clears BLTCDAT, sets BLTAPTH to a fixed chip address, and loads BLTDPTH from a global pointer at offset 82 of the structure in a6 plus an offset of 37232.
- `update_rider_sprite_selectors`: Decrements two countdown timers at offsets 263 and 262 of the structure in a6, cycling each back to 9 or 100 respectively when it reaches zero.
- `setup_blt_multi_line_copy`: Computes bitplane and modulo values from a word at offset 98 of the structure in a6, configures BLTCON0, BLFCON, BPLCON1, BLTSIZE, and sets source, destination, and modulo registers for a blit.
- `update_scroll_timer_state`: If the direction byte at offset 100 of the structure in a6 is nonzero, adds it as a signed word to the scroll position at offset 98 and decrements the countdown at offset 101, clearing the direction when it reaches zero.
- `fill_blt_data_block_swap_ptrs`: Writes a 16-bit value from a lookup table indexed by the low nibble of the word at offset 98 into chip memory at address 138, then stores four pairs of high and low words representing addresses derived from a pointer at offset 82 plus offsets 0, 52, 104, and 156 into consecutive chip locations.
- `convert_bitmask_to_value`: Masks d0 with 771, then uses a sequence of shifts, XORs, rotate-through-extend, and add-with-extend operations to convert the two-bit fields into a computed result in d0.
- `generate_bitmask_table_entries`: Loops 79 times writing a 10-byte entry (two longwords and one word) to a global table, then shifts three registers right through the carry bit using roxr to prepare the next pattern.
- `copy_table_entry_to_buffers`: Multiplies d0 by 10 to index into a global table, then copies a 10-byte entry (two longwords and one word) to two separate destinations: sequentially through a0 and through a pointer stored at offset 10 of the structure in a0.
- `pack_bit_flags_from_words`: Adds d1 to d2, shifts left by 8 to test bit 8 and sets bit 1 if set; shifts d1 left by 8 to test its bit 8 and sets bit 2 if set; shifts d0 right by 1 to test bit 0 and sets bit 0 if set.
- `cycle_diwstart_position`: If the counter at offset 74 of the structure in a6 is nonzero, reads an index from offset 75, uses it to look up a longword from a table and writes that value to the DIWSTRT hardware register.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `read_floppy_disk_track_data`: Configures CIAA_PRA for disk motor and side selection, sets ADKCON and DSKSYNC registers in the custom chips, then polls bit 4 of CIAB_PRA to wait for track-zero signal.
- `count_down_and_cycle_entries`: Increments a 16-bit counter in d6 and compares it to 12, looping back until equal.
- `frag_dbra_move_bmi_ori_andi_rts`: Short code fragment that loops back while counting down d7, then copies the top of the stack to d0, then branches if the last result was negative, then merges 136 into the memory at an offset from a4, then masks the memory at an offset from a4 with 247, then returns.
- `frag_andi_nop_ori_move_2`: Short code fragment that masks the memory at an offset from a4 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a4, then copies 2404 to d0.
- `frag_move_lsr_btst_beq_rts_2`: Short code fragment that copies d0 to the memory at an offset from a3, then shifts d0 right by 8, then copies d0 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then returns.
- `wait_bit_and_store_value`: Stores a1 into offset 32 of the structure in a5, writes constant 39708 twice to offset 36, then polls bit 1 of the word at offset 30 until set.
- `deinterleave_bitplane_data`: Checks for a magic word 17545 at a1, then indexes into a data block using d0 multiplied by 1028.
- `copy_block_and_reset_chipset`: Calls through a vector loaded from absolute address 4 plus offset an address, then copies 413 bytes from a local table to chip memory at address an address using a byte loop.
- `sort_sprite_table_and_compute_positions`: Loads a table of four sprite descriptors from a global structure, bubble-sorts them by priority key at offset 6 using a repeated pass loop, then iterates over three entries computing screen positions via division by 442 and multiplication with offsets from the descriptor data before calling two sub-routines for each.
- `initialize_sprite_from_parameters`: Reads two words from a parameter block in a2, computes dimensions and offsets using masks and shifts on d0 and d1, and stores derived values at offsets 128 through 150 of the structure in a0.
- `render_sprite_with_dma_setup`: Reads width, height, and other parameters from offsets 128-136 of the structure in a0, computes source addresses by dereferencing a pointer chain at offset 108 with added offsets.
- `render_sprite_tiles_in_loop`: Reads dimensions from offsets 132-136 of the structure in a0, computes tile source addresses via pointer chains at offset 108 and 138.
- `draw_sprite_list_from_table`: Waits until bit 14 of byte 2 in the structure pointed by a5 is clear, then initializes fields at offsets 64-102 with control value an address and clears offset 100.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `setup_display_and_run_level_loop`: Initializes the copper list and display registers, copies the copper table, then runs the level loop that waits on flags, calls the setup and copper routines and advances the level index.
- `poll_inputs_and_update_joystick_state`: Reads joystick and fire button state, merges direction flags, updates previous-state byte, calls two input helpers and dispatches through a table based on the global input word.
- `write_ciaa_pra_and_wait_clear`: Writes the value 240 to CIAA port A register at offset 230 from a6, then spins until that same byte reads back as zero before returning.
- `compute_sprite_pointer_from_index`: Scales d0 by eight, adds a table entry at pc-relative offset to a0, stores the resulting pointer at offset 38 from a6 and branches away.
- `blit_five_band_tiles_to_bitplanes`: Computes a tile source offset from d1 and d0, then programs the blitter five times to copy 40-pixel rows from a2 to a1 with d4 stride, waiting on DMACONR bit 14 before each write.
- `fetch_next_script_byte_and_dispatch`: Checks the active flag at offset 236 of a6, decrements the delay counter, reads the next byte from the pointer at 232, stores it back, and jumps through a 32-entry offset table indexed by that byte.
- `blit_character_glyph_to_five_bitplanes`: Uses d2 and d1 to index a 40-byte glyph in the font table, then copies its 40 bytes into five interleaved bitplane buffers at a2 with 8000-byte spacing and increments the counter at 238 of a6.
- `blit_data_table_fragment`: The bytes decode as meaningless immediate operands (ori and clr on registers and memory), indicating a data table fragment rather than executable code.
- `setup_blitter_and_call_copper`: Waits for the blitter to finish, programs blitter control, modulo and pointer registers with a source buffer, then calls a copper routine.
- `store_byte_and_advance_pointer`: Reads one byte from the address in a0, stores it at offset 237 of a6, saves the incremented a0 at offset 232 and returns.
- `dispatch_byte_to_jump_table`: Reads a byte from the address in a0, advances a0, tests bit zero, and if clear stores a flag and the new pointer in the a6 structure before jumping through a word offset table to a handler with preset d0-d4 values.
- `clear_byte_flag_at_a6_offset`: Clears the byte at offset 245 from a6 to zero and returns immediately to the caller.
- `set_byte_flag_at_a6_offset`: Sets the byte at offset 245 from a6 to all ones and returns immediately to the caller.
- `copy_a6_offset_f6_to_e8`: Copies the longword stored at offset 246 from register a6 into offset 232 of the same a6 base, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_8`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `init_level_and_audio_reset`: Scans up to 128 bytes at offset 952 of the structure in a0 for the first value greater than zero, computes a level data pointer from that index multiplied by 1024 plus an offset of 1084, then zeroes 30 display entry slots of four bytes each and stores their pointers into a global table.
- `process_audio_scroll_commands`: Processes four audio channel command descriptors by calling a display object entry processor for each, then reads a command index from a global byte, computes an offset into a lookup table scaled by 1024, clears a global word flag, and calls a scroll command dispatcher for each of the four channels before branching to a continuation routine.
- `frag_lea_move_cmp_bne_clr_bra`: Short code fragment that loads the address of a location in the code into a6, then copies an indexed entry from a0 to the memory at a6, then copies the memory at an offset from a6 to d0, then compares d0 with 15, then branches if the last result was not zero, then copies the memory at an offset from a6 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `process_display_object_entry`: Processes a display object entry by allocating or initializing it from a descriptor table indexed by a command type derived from the high nibbles of two bytes, computing its screen position and dimensions, then dispatching sub-commands based on the low nibble of a flags word to handle scrolling, DMA-driven blitting via DMACON, and palette lookups through a 37-entry threshold table before returning.
- `frag_move_ori_rte`: Short code fragment that copies d0 to the stack, then copies an address to a fixed memory address, then copies a fixed memory address to d0, then copies 2 to a fixed memory address, then copies a location in the code to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then copies 8192 to a fixed memory address, then returns from the exception.
- `frag_movem_move_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine, then restores saved registers from the stack, then copies 8192 to a fixed memory address, then returns from the exception.
- `update_audio_channels_and_music`: Copies four sets of audio sample pointer and length values from a data table into the AUD0 through AUD3 low-channel and length registers in custom.
- `dispatch_scroll_command_nibble`: Calls a helper routine, reads the low nibble of the word at offset 2 of the structure in a6 as a command selector, and branches to one of several handlers (values 0 through 7, 10, and 14).
- `process_scroll_display_command`: Dispatches on a command selector derived from a table value divided by three, then either extracts the high or low nibble of the byte at offset 3 of the structure in a6 as a scroll delta, or searches a 36-entry word table indexed by the byte at offset 18 to find a matching threshold and writes the result to offset 6 of the structure in a5.
- `lookup_scroll_target_threshold`: Searches a 37-entry word table indexed by the byte at offset 18 of the structure in a6 for the first entry greater than the masked position word at offset 0, stores the found threshold into offset 24, and sets a direction flag at offset 22 by comparing it against the current scroll position at offset 16.
- `update_scroll_position_with_clamping`: Adds or subtracts a signed byte from offset 23 of the structure in a6 to the position word at offset 16, clamps the result against the limit stored at offset 24 and clears that limit when reached, then searches a table indexed by the byte at offset 18 with entries of 72 bytes each for the first threshold exceeding the current position, storing the found value into offset 6 of the structure in a5.
- `process_input_command_byte`: Reads the command byte at offset 3 of the structure in a6 and dispatches through multiple sub-paths: it updates scroll or camera position fields at offsets 26-29, adjusts a counter at offset 19 with clamping to 64, modifies a speed value at offset 8 combined with offset 4 for acceleration, writes values to global variables at fixed addresses, and calls another routine when the command byte is zero.
- `dispatch_display_command_byte`: Calls another routine, then reads the low nibble of offset 2 of the structure in a6 as a command selector and branches to one of several handlers; the default path falls through to a shared handler.
- `dispatch_input_command_byte`: Reads the command byte at offset 3 of the structure in a6, masks it to four bits, and dispatches through multiple sub-paths including storing values into structure fields, updating global state variables, manipulating DMA control via bit 15 writes, and calling an input processing routine.
- `advance_sprite_frame_pointer`: Reads the upper nibble from a byte at offset 31 of the structure in a6; if nonzero, it uses that nibble as an index into a local table and adds the result to a byte at offset 35.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bchg.b, btst.l) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_2`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_3`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_4`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_5`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_6`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_7`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_8`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_9`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_10`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_11`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_12`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_13`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_14`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_15`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `nop_padding_16`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_17`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_18`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_19`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_20`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_21`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_22`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_23`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_24`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `nop_padding_25`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.

### Disk.1:chunks 1884-1950 (bytes 482304-499456)#unpacked (raw code file, load address unknown)

- `update_joystick_input`: Reads joystick input from a hardware register, processes the data using bit manipulation and a lookup table, updates global variables based on the input, and configures custom hardware registers for bitmap transfer operations.
- `update_joystick_input_2`: Updates joystick input state by reading from hardware registers, performing bit manipulation on input flags, and calling sprite data processing routines.
- `process_pixel_data`: Reads a byte from a global variable, performs conditional arithmetic operations based on its value, and writes modified 16-bit pixel data to a memory location pointed to by a register.
- `process_pixel_data_2`: Processes pixel data by performing bitwise operations on color components, scaling them according to a multiplier value, and storing the results in a destination buffer.
- `process_sprite_data`: Processes sprite pattern data using bit manipulation and table lookups, then configures custom hardware registers for bitmap transfer operations.
- `execute_blitter_operations`: Executes multiple blitter operations sequentially by setting up source and destination pointers, configuring size parameters, and waiting for DMA completion before proceeding to next operation.
- `render_sprite_pattern_2`: Sets up blitter parameters for sprite rendering, performs multiple blitter operations with different offsets, and calls another routine to handle the actual pattern rendering process.
- `render_sprite_pattern`: Processes sprite pattern data using bit manipulation and table lookups, then configures custom hardware registers for bitmap transfer operations.
- `extract_flag_bit_from_table_3`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `frag_and_sub_bge_bsr_lsr_rts_3`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream_4`: Adds a value from a register into another, shifts a longword right by the second value, swaps the longword, advances a pointer by four bytes, loads two bytes backward from the pointer with byte swapping, and resets the second value to sixteen minus the first.
- `frag_moveq_lsl_move_dbra_rts_3`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `initialize_render_data`: Initializes rendering data by setting up bit patterns and offsets based on input parameters, then configures hardware registers for display and input handling.
- `frag_andi_nop_ori_move`: Short code fragment that masks the memory at an offset from a4 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a4, then copies 2404 to d0.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a3, then shifts d0 right by 8, then copies d0 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then returns.
- `update_status_flag`: Reads a 16-bit value from a global variable, checks if bit 1 is set, and if so, stores that value to another global variable.
- `unpack_and_transform_data`: Reads 128 words from a table with offset calculated from input, transforms each word by extracting specific bits and shifting, then stores the results in another table.
