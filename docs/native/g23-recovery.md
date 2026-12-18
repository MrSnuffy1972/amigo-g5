# Game 23 (WWFEuropeanRampageTour v1.0 1298): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00023). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4384029 top-level bytes in 47 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 31 of 31 units identical (bytes and relocations), 156 raw-word lines |
| Functions named and described | pass, 360 of 360 named (0 author symbols), 360 of 360 described (131 by rule, 149 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 5901 of 5901 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 18303 bytes, 17 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9626 of 9627 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 217843 |
| code | 30242 |
| data | 4132438 |
| padding | 2 |
| unused | 3504 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| game.slave | 1 | 242 | 31 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.2 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 1332 | 29 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 0 | 0 |
| logged disk load from Disk.1 | 1 | 6 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 838 | 18 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 793 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 447 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 163 | 8 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 196 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 49 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 123 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 178 | 10 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 125 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 7 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2949 | 129 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 524 | 14 |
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
- runtime segment an address (play-lgpc05): 199 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 70 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 129 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 51 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 146 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 73 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 2302 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc05): 499 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc02): 326 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying code at an address (46 bytes change between runtime segment an address and runtime segment an address (play-lgpc05)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address (play-lgpc05) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (60 bytes change between runtime segment an address and runtime segment an address (play-lgpc05)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (63 bytes change between runtime segment an address (play-lgpc05) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-lgpc05)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (42 bytes change between runtime segment an address (play-lgpc05) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (55 bytes change between runtime segment an address and runtime segment an address (play-lgpc05)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address (play-lgpc05) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (61 bytes change between runtime segment an address and runtime segment an address (play-lgpc05)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address (play-lgpc05) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (64 bytes change between runtime segment an address and runtime segment an address (play-lgpc05)): both forms recovered; writer: not identified statically (indirect store)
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
- `frag_bsr_not_ror_move_cmp_beq_rts`: Short code fragment that calls library_base_stub_ori_pea_branch, then inverts d0, then rotates d0 right by 1, then copies d0 to d1, then compares d0 with a location in the code, then branches if the last result was zero, then returns.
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
- `consume_bits_and_set_bit_flag`: Loops back to itself while a masked word from the buffer in a0 does not match the next word.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `shift_and_advance_bit_buffer`: Adds d1 to the bit counter in d7, shifts d6 right by that amount, then reads two bytes from a stack-based buffer via a3 (advancing it by 4) into d6 with rol and swap operations.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `encode_bit_stream_from_stack_data`: Calls a helper routine to obtain a value, then loops over rows reading bytes from a stack buffer into local storage and writes encoded word values through a0.
- `jump_vector_entry_3`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_entity_and_game_state`: Stores five 16-bit values from registers D1 through D5 into offsets 2, 4, 6, 8, and 22 of the entity structure in a6, zeroes two fields at offsets 14 and 16 (setting offset 16 to 2), captures the vertical beam position twice into offsets 26 and 28, then calls several subroutines including one via an absolute vector.
- `update_entity_state_timer`: Decrements a 16-bit timer at offset 76 of the entity structure in a6; when it reaches zero, sets a status byte to 240 and busy-waits until it clears, then conditionally increments an animation counter at offset 14 based on flags at offsets 50 and 24, zeroes a 38-word region starting at offset 46, calls several sub-routines to reset state fields, and reinitializes linked-list pointers in global variables.
- `frag_move_add_lea_adda_jsr_bra`: Short code fragment that copies the memory at a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then adds an indexed entry from a0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `frag_movea_move_add_clr_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a6 to d0, then adds d0 to d0, then copies an indexed entry from a6 to the memory at an offset from a0, then copies the memory at an offset from a0 to a0, then clears the memory at an offset from a0, then returns.
- `copy_two_words_to_globals`: Loads a word from offset 2 of the structure in a6, doubles it to form an index into a table at offset 30, and stores the fetched word into a global variable.
- `propagate_values_to_linked_structs`: Reads two pointer fields from offsets 46 and 50 of the structure in a6, writes a table-looked-up word (indexed by words at offsets 2 and 4) into offset 14 of each pointed-to struct, then clears offset 14 of the sub-structure found at offset 92 within each.
- `test_type_and_range_flags`: Tests the sign of a word at offset 0 of the structure in a0 and branches accordingly: for negative values it checks whether the value exceeds -240, returning -1 or 0; for non-negative values it checks against 150 and also validates that the word at offset 8 lies between 17 and 69 inclusive before returning -1 or 0.
- `check_type_and_range_alt`: Reads a signed word from offset 0 of the structure in a0; if negative it checks that the value is at least -150 and that the word at offset 8 is between 17 and 69, returning -1 on success or 0 otherwise; if non-negative it returns 0 unless the value is at least 240.
- `frag_move_bmi_cmp_blt_moveq_rts`: Short code fragment that copies the memory at a0 to d0, then branches if the last result was negative, then compares d0 with 123, then branches if the comparison was less, then loads 255 into d0, then returns.
- `validate_type_with_magnitude_check`: Checks the word at offset 8 of the structure in a0 against 88 and the signed word at offset 0; for negative type values it takes the absolute value and requires it to be below 148, then validates that offset 8 is between 16 and 69, returning -1 on match or 0 otherwise.
- `test_flag_and_type_range`: Tests whether the word at offset 16 of the structure in a0 is zero; if so it checks offset 8 against 21.
- `initialize_four_element_array`: Clears a 600-byte buffer starting at a global address, then loops four times copying fixed-size records from a template table into consecutive slots of that buffer, filling fields from the structure in a6 and a secondary lookup table.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_buffer`: Processes input buffer data by reading bytes and updating internal state variables based on conditional checks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `unavailable_routine`: A routine of 25 instructions whose decompilation timed out; no further behavioral details can be determined from the available information.
- `frag_clr_rts_5`: Short code fragment that clears the memory at an offset from a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_4`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `validate_and_adjust_input`: Checks if a value at offset 8 in a structure equals 16, then processes a value from the structure's base address by taking its absolute value if negative, and returns the processed value or calls another routine based on conditions involving counters and thresholds.
- `update_animation_and_check_transition`: Reads the absolute value of a 16-bit field at offset 0 of the entity in a0, then branches on whether the type word at offset 8 equals 70 or 21.
- `store_param_and_update_counter`: Stores the value from a1 into offset 100 of the structure in a0, clears a word at offset 106, then checks that the type word at offset 8 is between 22 and 62.
- `reset_entity_on_boundary_facing`: Reads a signed value from the structure in a0 shifted right by 4 and checks it against -8 or 7.
- `check_entity_facing_and_reposition`: Tests a byte at offset 37 of the structure in a0 against 8; if it matches, returns immediately.
- `frag_move_cmp_bge_exg_clr_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then compares d0 with the memory at an offset from a1, then branches if the comparison was greater or equal, then exchanges a1 and a0, then clears the memory at an offset from a6, then copies 704 to d0, then copies 712 to d1, then jumps to another point in the code.
- `frag_tst_beq_subq_bne_addq_cmpi_bge_bra`: Short code fragment that tests d0, then branches if the last result was zero, then subtracts 1 from d0, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 3, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `test_decrement_and_branch`: A short routine of 22 instructions that performs a test-and-branch sequence involving a subtraction, comparison, and conditional or unconditional branch.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_adda_lea_jmp`: Short code fragment that copies a1 to the memory at an offset from a6, then adds an indexed entry from a0 to a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `swap_entity_fields_and_update_pointer`: Compares a byte at offset 31 of the structure in a1 against 2.
- `update_rider_position_counter`: Decrements a 16-bit countdown at offset 44 of the structure in a6; when it reaches zero or a rider's timer at offset 30 equals 7, it adjusts a position byte at offset 43 toward zero (for the rider in a0) or toward 2 (for the rider in a1), increments a sub-position counter at offset 31 of the corresponding rider, and sets a flag word at offset 20 to 1.
- `transfer_entity_between_linked_lists`: Checks type and state fields of the entity in a0, then unlinks it from its current list (via the pointer at offset 46) and reinserts it into a different list tracked by a global structure in a6, updating the entity's position field with an offset of 22 or -22 depending on direction.
- `frag_tst_beq_lea_move_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a0, then returns.
- `compute_scaled_value_from_parameters`: Stores a default maximum of 32767 at offset 30 of the structure in a0, then if the value at offset 50 is nonzero, reads a parameter from offset 54 of the structure in a1, multiplies it by 10 and by a count (using 1 as fallback if the count at offset 50 of a1 is zero), divides the result by the value at offset 50 of a0, and stores the quotient back at offset 30.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_6`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `setup_blitter_parameters`: Configures blitter registers with calculated parameters including source and destination addresses, size values, and modifies DMA control register settings before initiating blitter operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_entity_input_state`: Reads an input bitmask and dispatches movement or action processing for an entity structure, adjusting a signed 16-bit counter at offset 8 of the entity based on directional bits, decrementing a byte at offset 31 when a threshold is reached, and writing status bytes at offsets 42, 43, and 46 of a parent object in a6.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `check_timer_and_joystick_direction`: Checks a 16-bit field at offset 34 of the structure in a0 for zero, then increments a byte counter at offset 30 and clears a 32-bit value at offset 84 if that counter exceeds 4.
- `process_entity_update_logic`: A 37-instruction routine whose pseudo-code was unavailable due to decompiler timeout; no calls, register usage, or data access patterns can be confirmed from the available information.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jmp`: Short code fragment that copies a2 to the memory at an offset from a0 (2 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_position_and_adjust_counter`: Calls another routine when the zero flag is clear, then decrements a value at the pointer in a0 by 3 if the zero flag is set after that call.
- `handle_movement_with_joystick_input`: Reads the absolute value of a short at offset 0 of the structure in a0, checks range conditions against words at offsets 8 and 4, then tests joystick bits 7, 0, and 2 from d0.
- `frag_tst_beq_btst_bne_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests bit 3 of d0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `frag_tst_beq_btst_bne_clr_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then tests bit 2 of d0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `increment_timer_and_check_joystick`: Increments a 16-bit counter at offset 32 of the structure in a0, then selects between joystick input bits 2 and 4 based on whether the word at offset 12 is zero.
- `increment_counter_check_input_bits`: Increments a 16-bit counter at offset 32 in the structure pointed to by a0, then checks if it is below 300.
- `initialize_state_machine_phase_one`: Checks if a byte at offset 66 in the structure pointed to by a6 is zero and if a word at offset 70 is non-negative.
- `initialize_state_machine_phase_two`: Checks if a byte at offset 66 in the structure pointed to by a6 is zero and if a word at offset 70 is non-negative.
- `frag_cmpi_beq_tst_rts_btst_bne_clr`: Short code fragment that compares the memory at an offset from a1 with 80, then branches if the last result was zero, then tests the memory at an offset from a1, then branches if the last result was zero, then returns, then tests bit 7 of the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `reset_entity_state_from_table`: When joystick bit 7 is set and a byte at offset 72 of the structure in a6 is below 4, it subtracts a word at offset 52 from a word at offset 30 in the structure pointed by a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry_9`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_character_state`: Updates a character's vertical position and state flags based on input conditions, then sets new coordinates and animation data pointers.
- `handle_input_action`: Processes input actions for a game object, modifying its state and animation parameters based on current conditions and input values.
- `process_game_input`: Handles game input processing for an object, updating its state and animation frame while managing specific conditional behaviors.
- `manage_counter_flags`: Manages a counter and flag state based on input bits, incrementing a counter and setting or clearing specific flags in a structure.
- `update_character_state_2`: Updates character state based on input conditions and sets specific offsets in a structure, including position and status flags.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_lea_jsr_move_add_dbra_rts`: Short code fragment that copies the top of the stack to a0, then loads the address of a location in the code into a1, then calls another routine, then copies the memory at a1 (advancing a1) to d2, then adds d0 to an indexed entry from a0, then loops back while counting down d1, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_entity_properties`: Sets entity properties based on input values and a lookup table, updates multiple fields in a structure including position and flags, and performs calculations using offsets and pointers to update various data members.
- `select_directional_animation_and_resolve`: Selects an animation frame index based on bit 3 of d1, the sign of a word at offset 0, and whether a word at offset 16 is zero.
- `frag_cmpi_bne_bgt_clr_rts_subq`: Short code fragment that compares the memory at an offset from a0 with 47, then branches if the last result was not zero, then compares the memory at a0 with 65412, then branches if the comparison was greater, then clears the memory at an offset from a0, then returns, then subtracts 4 from the memory at a0, then returns.
- `frag_cmpi_bne_blt_clr_rts`: Short code fragment that compares the memory at an offset from a0 with 37, then branches if the last result was not zero, then compares the memory at a0 with 124, then branches if the comparison was less, then clears the memory at an offset from a0, then returns.
- `tiny_addq_rts`: Small routine of 2 instructions that adds 4 to (a0), then returns.
- `frag_subq_bpl_move_cmpi_beq_addq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then copies the memory at an offset from a0 to the memory at an offset from a0, then compares the memory at an offset from a0 with 78, then branches if the last result was zero, then adds 1 to the memory at an offset from a0, then returns.
- `decrement_timer_and_switch_animation`: Decrements a word counter at offset 60 of the entity in a0 and returns if it was nonzero.
- `decrement_timer_flip_direction_and_switch`: Decrements a word counter at offset 60 of the entity in a0 and returns if it was nonzero.
- `frag_tst_bpl_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not negative, then clears the memory at an offset from a0, then returns.
- `frag_tst_beq_cmpi_bne_btst_clr_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then compares the memory at an offset from a1 with 80, then branches if the last result was not zero, then tests bit 7 of d0, then branches if the last result was not zero, then clears the memory at an offset from a0, then returns.
- `compute_remaining_time_from_offset`: When the byte at offset 31 of a0 is nonzero, the byte at offset 19 is zero, and the word at offset 60 is zero, computes 150 minus the word at offset 50 and stores the result into offset 60, then sets the byte at offset 19 to one.
- `initialize_entity_from_table`: If the function pointer at offset 84 of the entity structure in a0 is non-null, it jumps to that pointer; otherwise it clears offset 20, calls another routine to resolve an entity pointer from a table, then looks up a word value from one of two global tables indexed by the low nibble of the result multiplied by 2 and stores it at offset 16.
- `resolve_entity_pointer_from_table`: Stores d0 into offset 10 of a0, computes an index from the word at offset 12 (shifted left twice) plus d0, looks up a word entry in a global table to resolve pointers stored at offsets 96, 100, and optionally 84 of a0, then clears fields at offsets 30, 106, and 20; if the secondary pointer is zero it recursively calls itself with the parent entity from offset 88.
- `advance_scripted_event_sequence`: Decrements a word counter at offset 106 of a0; when it goes negative, reads a signed word from a1 and if negative dispatches through a jump table via jsr, otherwise stores the value into offset 104, loads the next counter from offset 108 of a1 into offset 106, copies a long from offset 124 of a1 into offset 124 of a0, and advances a1 past the entry.
- `apply_bitmask_and_accumulate_offset`: Reads a bitmask value from offset 290 of a0, XORs it into bytes at offsets 0 of two structures and a global variable using bit positions derived from the low three bits, then ORs additional bits into those locations using the full five-bit shift, adds the word at offset 125 of a0 to the word at offset 1, and clears several fields at offsets 85 through 88 and 125 through 126.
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
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies the memory at an offset from a0 to a3, then copies the memory at a3 to the memory at a0, then returns.
- `frag_move_st_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then sets an indexed entry from a0 to all ones, then returns.
- `frag_move_sf_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then clears an indexed entry from a0, then returns.
- `frag_movea_move_eor_bne_add_rts`: Short code fragment that copies the memory at an offset from a0 to a3, then copies the memory at a1 (advancing a1) to d0, then copies the memory at an offset from a0 to d1, then copies the memory at an offset from a3 to d2, then exclusive-ors d1 into d2, then branches if the last result was not zero, then adds the memory at an offset from a3 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_move_cmp_bgt_ext_adda_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies the memory at a1 (advancing a1) to d1, then compares d0 with the memory at an offset from a0, then branches if the comparison was greater, then sign-extends d1, then adds d1 to a1, then returns.
- `frag_btst_bne_addq_rts`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was not zero, then adds 4 to a7, then returns.
- `frag_move_rts_4`: Short code fragment that copies a1 to the memory at an offset from a0, then returns.
- `frag_move_movea_sub_bpl_clr_rts`: Short code fragment that copies 1 to the memory at an offset from a6, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a3 to d0, then subtracts d0 from the memory at an offset from a0, then branches if the last result was not negative, then clears the memory at an offset from a0, then returns.
- `set_flag_and_reduce_resource_counter`: Sets the word at offset 20 of a6 to one, then if the byte at offset 19 of a0 is zero and the word at offset 60 is zero, computes 150 minus the word at offset 50 into offset 60 and sets offset 19 to one; finally subtracts the word at offset 54 from the word at offset 50, clamping the result to zero if negative.
- `frag_move_add_tst_bne_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to the memory at a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then adds 2 to a1, then copies the memory at a1 (advancing a1) to d0, then jumps to another point in the code.
- `frag_move_moveq_bsr_movea_rts`: Short code fragment that copies 65280 to the memory at an offset from a6, then copies a0 to the stack, then loads 1 into d0, then copies the memory at an offset from a0 to d1, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_move_bsr_movea_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies a0 to the stack, then copies the memory at an offset from a0 to d1, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_move_rts_5`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then returns.
- `compute_distance_and_dispatch_handler`: Computes the absolute difference between words at offset 0 of structures in a0 and a1 (each biased by 208), then selects a handler index based on that distance and whether a word at offset 10 of a1 equals 80.
- `check_entity_proximity_and_trigger`: Compares a type value in d2 against 64 and 56, then checks proximity by comparing words at offset 0 of structures in a0 and a1 (biased by 208).
- `frag_beq_bsr_move_sub_bpl_rts`: Short code fragment that branches if the last result was zero, then calls another routine, then copies 112 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 88 to d3, then returns.
- `frag_beq_bsr_move_sub_bpl_rts_2`: Short code fragment that branches if the last result was zero, then calls another routine, then copies 88 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 112 to d3, then returns.
- `frag_beq_bsr_move_rts`: Short code fragment that branches if the last result was zero, then calls another routine, then copies 128 to d3, then returns.
- `process_entity_interaction_states`: Processes entity interaction logic based on a type code in d2, checking proximity (within 4 units) between two entities pointed to by a0 and a1.
- `frag_beq_tst_bne_move_bpl_neg_cmp_bgt_r`: Short code fragment that branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at a0 to d4, then branches if the last result was not negative, then negates d4, then compares d4 with 100, then branches if the comparison was greater, then copies 120 to d3, then returns.
- `compare_entity_pair_assign_priority`: Compares two entity structures in a0 and a1: if the word at offset 16 of a0 is zero it checks whether the absolute value of the word at offset 0 falls between 88 and 100 to assign 120 to d3, otherwise if the words at offset 12 match it assigns 144 or 136 to d3 depending on whether the difference of offsets 8 is negative; the default assignment is 104.
- `frag_beq_move_sub_bpl_rts`: Short code fragment that branches if the last result was zero, then copies 144 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 136 to d3, then returns.
- `frag_beq_move_sub_bpl_rts_moveq`: Short code fragment that branches if the last result was zero, then copies 144 to d3, then copies the memory at an offset from a0 to d4, then subtracts the memory at an offset from a1 from d4, then branches if the last result was not negative, then copies 136 to d3, then returns, then loads 0 into d2, then returns.
- `check_entity_proximity_and_overlap`: Computes the absolute difference between words at offset 8 of two entity structures in a0 and a1, returning early if it exceeds 4; otherwise resolves per-entity data from a global table indexed by the word at offset 104 (shifted left three), sums base coordinates with offsets 0, 124, and table entries to build bounding ranges, and returns minus one in d2 if the two ranges overlap.
- `process_entity_collision_response`: Checks whether two entity structures (in a0 and via pointer at offset 88 of a0) are within 5 units on one axis, then performs an AABB overlap test using bounding-box offsets indexed by a type field at offset 104 of the second entity.
- `validate_entity_field_ranges`: Reads the word at offset 8 of a0 and checks it is strictly greater than 16 and strictly less than 70, then reads the word at offset 0 and checks its absolute value is at most 168; returns minus one in d1 if both conditions hold, otherwise returns zero.
- `check_type_and_resolve_entity`: Compares the word at offset 10 of a1 against 80 and branches away if not equal.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then calls another routine, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `update_entity_behavior_state`: Updates an entity's behavior state by decrementing a timer at offset 23, checking proximity to a target entity via type ID and Y-distance comparisons, and dispatching to specific sub-handlers based on the entity type ID at offset 10 (handling types like 56, 64, 584, 592, 432, 424, and 456).
- `compare_two_struct_fields`: Subtracts the word at offset 8 of the structure in a1 from the word at offset 8 of the structure in a0, then sets bit 0 or bit 1 of d0 depending on whether the difference is between -3 and -1 or greater than 3.
- `frag_move_sub_bpl_cmp_bge_bset_bra`: Short code fragment that copies the memory at an offset from a0 to d1, then subtracts the memory at an offset from a1 from d1, then branches if the last result was not negative, then compares d1 with 65531, then branches if the comparison was greater or equal, then sets bit 0 of d0, then jumps to another point in the code.
- `frag_cmp_ble_bset_rts`: Short code fragment that compares d1 with 5, then branches if the comparison was less or equal, then sets bit 1 of d0, then returns.
- `handle_entity_pair_proximity`: Compares entity type IDs at offset 10 of two entities in a0 and a1, checks Y-distance proximity via offset 8, and uses the LFSR at offset 26 of the global structure in a6 to select an action state written to byte offset 37.
- `advance_lfsr_pseudo_random_generator`: Advances a 31-bit linear-feedback shift register stored at offset 26 of the structure in a6 by extracting bits masked with a fixed address and 4096, XORing shifted results together over two rounds, and storing the new value back.
- `compute_direction_flags_from_positions`: Compares two position pairs (offset 0 vs offset 40, and offset 8 vs offset 42) from a structure in a0 by halving each value and checking which is greater, setting bits 3, 2, 1, or 0 of a result word accordingly.
- `classify_halved_field_difference`: Computes the difference between the words at offsets 0 of a0 and a1, halves it arithmetically, and returns 128 if zero (clearing byte 37 of a0), 8 if negative, or 4 if positive.
- `check_proximity_and_update_state`: Tests a byte flag at offset 44 of the object in a0; if clear, sets it and calls another routine with d0 equal to 80 then returns zero.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `update_object_state_machine`: Updates a state machine for an object pointed to by a0, decrementing a countdown timer at offset 22, selecting a sub-state based on distance to a target in a1 and a random value from the LFSR generator, and setting action flags at offsets 37, 44, and 45 accordingly.
- `run_countdown_timer_on_entity`: Checks a byte at offset 44 of a0; if zero it initializes that byte to 20 and calls another routine with d0 set to 80, then sets bit (word at offset 12 plus 2) in d0.
- `frag_cmpi_beq_clr_rts`: Short code fragment that compares the memory at an offset from a1 with 160, then branches if the last result was zero, then compares the memory at an offset from a1 with 168, then branches if the last result was zero, then compares the memory at an offset from a1 with 176, then branches if the last result was zero, then clears the memory at an offset from a0, then returns.
- `update_effect_timer_state`: Checks whether the type word at offset 10 of the structure in a1 equals 80 or 48; if not, clears the byte at offset 37 of the structure in a0 and returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a0, then returns.
- `evaluate_proximity_and_return_direction`: Checks a byte at offset 44 of a0 for nonzero; if zero it compares the word at offset 10 of a1 against 80 and 48, calls another routine if neither matches, then computes the absolute difference between words at offsets 0 of a0 and a1.
- `return_constant`: Returns the constant 8 in d0 to the caller without any other effect.
- `return_constant_2`: Returns the constant 128 in d0 to the caller without any other effect.
- `frag_addq_cmpi_beq_moveq_rts`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 2, then branches if the last result was zero, then loads 0 into d0, then returns.
- `frag_clr_rts_3`: Short code fragment that clears the memory at an offset from a0, then returns.
- `check_proximity_and_set_state`: Computes the difference between words at offsets 0 of a0 and a1, takes the absolute value, and if it is at most 68 and the word at offset 10 of a1 equals 160, 168, or 176, stores 4 into byte 37 of a0, clears byte 44 of a0, pops 4 bytes from the stack, and branches to another routine.
- `frag_clr_rts_4`: Short code fragment that clears the memory at an offset from a0, then returns.
- `check_entity_type_and_set_flag`: Compares the word at offset 10 of a1 against 80 and 48, branching to an exit if either matches.
- `return_direction_flag_by_distance`: Computes the difference between words at offsets 0 of a0 and a1; if the absolute value exceeds 68 it returns immediately, otherwise it rechecks the sign and returns 4 when the difference is non-negative or branches to return constant 128 when negative.
- `return_constant_3`: Returns the constant 8 in d0 to the caller without any other effect.
- `return_constant_4`: Returns the constant 128 in d0 to the caller without any other effect.
- `increment_counter_and_check_limits`: Increments the byte at offset 44 of a0 by 1, returns the byte at offset 45 if the counter is below 40, and clears byte 37 of a0 if the counter equals 45.
- `compare_fields_and_update_timer`: If the word at offset 10 of a0 is at most 40, compares halved words at offsets 0 and 40 to set bits 2 or 3 of d0, compares words at offsets 8 and 42 to set bits 0 or 1, and when both comparisons match increments byte 44 masked to 2 bits, returning 128 and clearing byte 37 on wrap.
- `update_pursuit_state_machine`: Checks the word at offset 16 of a0; if nonzero and byte 44 is zero it initializes target values at offsets 42 and 40 based on fields at offsets 8 and 0, then compares current versus target values to set direction bits in d0, stores the result into byte 14 of a0, or handles a secondary state path using byte 31 and a lookup table indexed by a word from a6.
- `handle_disk_interrupt_via_cia`: Saves registers, acknowledges interrupt request bit 3 via the custom chip, reads CIAA data at offset 3072, reprograms CIAA timer low to 2 and high to 0 with start enabled, calls a trap routine, waits for the disk-change bit to clear, then stores the read byte into a global table and toggles a flag in a parallel array before restoring registers and returning from exception.
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `process_input_update_audio_volume`: Increments two byte counters at offsets 80 and 81 of a PC-relative structure, then adjusts a signed velocity word at offset 18 by adding 4 or subtracting 1 depending on the sign of a direction flag at offset 20, clamping at 255 or resetting below 64; writes the velocity shifted right by 2 to two Custom audio volume registers.
- `setup_dma_audio_playback_slot`: Waits until the word at offset 252 of the structure in a6 is zero, then computes a source address by shifting d0 left by four and adding it to a table base at offset 376 in chip RAM, storing the result at offset 258.
- `handle_cia_timer_interrupt_dma`: Saves registers, copies 10 bytes from a source pointer at offset 258 of a global structure to a destination at offset 254, updates the source pointer, writes the value at offset 252 to DMACON, reads CIAB interrupt control register, clears INTREQ bit 13, sets a timer high value of 2 in CIAB, installs an exception vector handler, and returns from exception.
- `copy_disk_data_from_cia_b`: Saves registers, acknowledges interrupt request bit 13 via the custom chip, copies a long word and a word from a source pointer at offset 102 of a global table to a destination pointer at offset 254, clears the word at offset 252 of that table, restores registers, and returns from exception.
- `initialize_custom_and_cia`: Disables all interrupts, masks all DMA and interrupt requests, configures CIAA and CIAB data direction and interrupt control registers, fills a table at address 8 with 46 identical longword entries, installs two exception vectors, clears two global variables, then enables specific DMA channels and interrupt sources.
- `initialize_display_and_copy_data`: Copies a table of 58 longs from chip RAM to address 136, then raises the interrupt mask to level 3 and configures Amiga custom registers including BPLCON0, BPLCON2, DIWSTRT, DDFSTRT, COP1LCH, and INTENA.
- `scale_word_table_by_counter`: Reads a signed byte at offset 230 of a6 as a scale factor, adjusts it toward zero each call, then loops 32 times multiplying each 16-bit entry from the source table at offset 38 by the scale factor using nibble-wise shifts and stores the results into the destination table at offset 42 advancing by 4 bytes per iteration.
- `copy_bitplane_data_to_display_buffer`: Loads four pairs of source and destination addresses into a0 and a4, calling another routine once per pair via bsr to copy bitplane data.
- `or_combine_four_planes`: Loops 20 times, reading four source rows spaced 21120 bytes apart and bitwise-ORing them together (two longs and one word per iteration), writing the combined result to a destination buffer in a4.
- `configure_blt_single_line`: Sets the Amiga blitter first-word mask to all-ones, configures BLTCON0 and clears BLTCON1 for a single-line transfer, sets the source pointer from a global base plus offset 37232, then jumps to another routine to start the blit.
- `update_timers_and_configure_blitter`: Decrements countdown bytes at offsets 263 and 262 of the structure in a6, calling another routine when the inner counter expires.
- `blit_multiple_lines_with_mask`: Configures the Amiga blitter for a multi-line block transfer using mask data from a table at offset 20324 of the input structure, computing line count and modulo values from a global variable.
- `update_scroll_position_two_joysticks`: Reads two joystick values from pointers at offsets 46 and 50 of the state structure, classifies each into a range index (0 through 3) based on sign and thresholds, looks up a target position from a table, and compares it to the current scroll value at offset 98.
- `build_blt_address_list_swap_buffers`: Writes a word from a lookup table indexed by the low nibble of the scroll value into chip RAM at offset 138, then stores four pairs of computed source addresses (base plus offsets 0, 52, 104, and 156) as big-endian longs into consecutive chip RAM locations.
- `convert_bitmask_to_packed_value`: Masks the input word to bits 0, 1, 8, and 9, then performs a sequence of shifts, XORs, rotate-through-extend, and add-with-extend operations to compress those four bit positions into a packed result in d0.
- `generate_pseudo_random_table`: Fills a table of 79 entries (each 10 bytes: two longs and one word) with values generated by repeatedly right-shifting three registers through the extend bit, producing a deterministic pseudo-random sequence stored sequentially in memory.
- `copy_table_entry_to_buffer`: Multiplies an index in d0 by 10 to locate an entry in a global table, then copies that 10-byte entry (two longs and one word) into the buffer pointed to by a0 and also into a second location 10 bytes further along.
- `pack_flags_and_shift_values`: Adds d1 to d2, shifts left by 8 setting bit 1 of d2 on carry, shifts d1 left by 8 setting bit 2 on carry, tests bit 0 of d0 to set bit 0 of d2, then combines the shifted values and returns the flag byte in the low word of d0.
- `cycle_diwstart_position`: If a counter at offset 74 is nonzero, reads an index from offset 75, writes the corresponding long from a table to the DIWSTRT register, increments the index by 4, and resets the counter when it reaches 40, cycling through ten display window start positions.
- `jump_vector_entry_5`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `extract_bitfield_with_shifts`: Loops reading 16-bit words from a0, masking with d6 and subtracting subsequent words until zero, then reads shift amounts from offsets 60 and 61 of the structure in a0.
- `frag_and_sub_bge_bsr_lsr_rts_2`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `shift_and_advance_bit_buffer_copy`: Adds d1 to the bit counter in d7, shifts d6 right by that amount, then reads two bytes from a stack-based buffer via a3 (advancing it by 4) into d6 with rol and swap operations.
- `frag_moveq_lsl_move_dbra_rts_2`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `encode_bitmask_table_entries`: Calls a helper routine twice to obtain a count and an index, then allocates 16 bytes on the stack and fills them by calling the helper repeatedly with parameters 15 and 4, storing each result byte.
- `jump_vector_entry_7`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `read_disk_sector_data`: Initializes the floppy disk controller by configuring ADKCON, DMACON, DSKSYNC, and CIA registers, then reads four bytes from a buffer pointed to by a2 to compute a sector start address and track count using multiplication by 12.
- `iterate_columns_and_call_handler`: Increments a word counter in d6 and compares it against 12; if not equal it branches back, otherwise it decrements d7 and loops back if still non-negative.
- `frag_dbra_move_bmi_ori_andi_rts`: Short code fragment that loops back while counting down d7, then copies the top of the stack to d0, then branches if the last result was negative, then merges 136 into the memory at an offset from a4, then masks the memory at an offset from a4 with 247, then returns.
- `frag_andi_nop_ori_move_2`: Short code fragment that masks the memory at an offset from a4 with 254, then pauses for one no-operation step (2 times in a row), then merges 1 into the memory at an offset from a4, then copies 2404 to d0.
- `frag_move_lsr_btst_beq_rts_2`: Short code fragment that copies d0 to the memory at an offset from a3, then shifts d0 right by 8, then copies d0 to the memory at an offset from a3, then tests bit 1 of the memory at an offset from a3, then branches if the last result was zero, then returns.
- `wait_bit_set_write_register`: Stores a1 into offset 32 of the structure in a5, writes constant 38940 to offset 36 twice, then polls bit 1 of the word at offset 30 until it is set.
- `deinterleave_bitfield_data`: Checks for magic value 17545 at the pointer in a1, then indexes into a data block using d0 multiplied by 1028.
- `copy_data_and_jump_to_reset`: Calls through a vector loaded from offset 4 of an absolute address, then copies 413 bytes from a local table to chip memory at address a fixed address using a byte loop.
- `sort_and_render_display_entities`: Builds a table of four entity descriptors from a global structure, then bubble-sorts them by priority word at offset 6 using a nested loop over adjacent pairs.
- `initialize_display_entity_parameters`: Reads two 16-bit values from a2 and computes display parameters stored at offsets 128 through 150 of the structure in a0, including horizontal position, vertical size, scroll offset, and a pointer resolved via a lookup table and a base address at offset 82 of a6.
- `render_display_entity_with_blitter`: Reads display parameters from offsets 128 through 142 of the structure in a0, computes source and destination addresses for blitting, and stores control values at offsets 64 through 102 of the structure in a5.
- `render_display_entity_tiled`: Reads display parameters from offsets 132 through 146 of the structure in a0, computes blit control values stored at offsets 64 through 102 of the structure in a5, and sets up source and destination pointers.
- `blit_sprite_list_via_blitter`: Waits until bit 14 of the word at offset 2 of a5 is clear, then sets blitter control values at offsets 64 and 68 of a5.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_scene`: Initializes Amiga display registers, copies a 58-long table to copper list at address 136, loads COP jump, calls input poll and blitter routines, then enters main loop polling flags in the structure pointed by a6 at offsets 118 and 125 while calling sub-routines.
- `poll_input_and_update_buttons`: Clears the vertical blank interrupt request bit, increments a global frame counter, and calls a blitter routine.
- `frag_move_tst_bne_rts`: Short code fragment that copies 240 to the memory at an offset from a6, then tests the memory at an offset from a6, then branches if the last result was not zero, then returns.
- `frag_lea_asl_movea_adda_move_bra`: Short code fragment that loads the address of a location in the code into a0, then shifts d0 left by 3, then copies a0 to a1, then adds an indexed entry from a0 to a1, then copies a1 to the memory at an offset from a6, then adds an indexed entry from a0 to a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `blit_background_tiles_to_display`: Computes a source address by indexing into a table from a PC-relative base and adding an offset derived from d0, then sets up blitter control values at offsets 64 through 102 of the structure in a0 (which points to hardware registers at a fixed address).
- `dispatch_tile_command_byte`: Tests a global flag at offset 236 of the structure in a6; if set, decrements a countdown byte at offset 237 and returns when it goes negative or is reloaded to 2.
- `scatter_tile_bytes_to_planes`: Computes a source offset by subtracting 32 from a row index, multiplying by 40, and indexing into a tile data table, then computes a destination in chip memory at a fixed address by combining a column value times 40 with a plane offset.
- `frag_clr_addq_rts`: Short code fragment that clears the memory at an offset from a6, then adds 8 to the memory at an offset from a6, then returns.
- `reset_blt_and_clear_coppper`: Checks bit 14 of the custom DMACONR register; if clear, sets DMA control registers (offsets 64 and 68 from the custom base) to disable blitter DMA and clears BLTADAT and BLTDMOD. Then repeatedly waits for bit 6 of DMACONR to clear before writing successive chip-memory addresses into BLTDPTH with a fixed BLTSIZE of 1556, advancing through five consecutive memory regions each 32640 bytes apart.
- `frag_move_rts_6`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at an offset from a6, then copies a0 to the memory at an offset from a6, then returns.
- `load_background_tile_blit_parameters`: Reads a command byte from the stream in a0 and advances the pointer; if bit 0 is clear it sets a global flag at offset 250 of the structure in a6 and stores the updated pointer into offset 232, then doubles the byte value to index a PC-relative jump table loaded from a fixed base address.
- `frag_sf_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a6 to all ones, then returns.
- `frag_move_rts_7`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a6, then returns.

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
