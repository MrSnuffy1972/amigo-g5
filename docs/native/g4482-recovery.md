# Game 4482 (murder (1990)(u. s. gold)[cr john]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04482). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (918272 top-level bytes in 9 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 219 of 219 named (0 author symbols), 219 of 219 described (98 by rule, 101 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 688 of 688 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3947 of 3947 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1790 |
| code | 15516 |
| data | 3370 |
| padding | 60 |
| unused | 897536 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Murder (1990)(U. S. Gold)[cr John].adf:bootblock | 1 | 84 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3242 | 177 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 587 | 35 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |

## Cases handled

- runtime segment an address (play-rs-m1500-unpk00): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 354 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 254 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 static segment(s), 104 bytes: code static descent found outside every recovered unit (RECOV_STATIC)
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 328 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_system` (bootblock): Initializes system registers by setting specific bits, sets up the stack pointer, copies data from program memory to another location in chunks, and jumps to a final address. Kind: disk hardware check. Pass path: ADKCON register setup and disk drive initialization continues normally.

## Functions


### Murder (1990)(U. S. Gold)[cr John].adf:bootblock

- `initialize_boot_system`: Initializes the boot system by allocating memory, setting up I/O requests, copying data between memory regions, and configuring system registers before jumping to a setup routine.
- `initialize_system`: Initializes system registers by setting specific bits, sets up the stack pointer, copies data from program memory to another location in chunks, and jumps to a final address.
- `copy_and_wait`: Copies data from one memory location to another in chunks of four bytes, then waits for a specific hardware register to reach a certain state before returning.
- `setup_io_request`: Initializes an I/O request structure with specific command, data pointers, and status fields before calling the operating system's DoIO function.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `install_trap_vectors_and_enable`: Writes the same handler address to seven consecutive trap base vectors at offsets 100 through 124 in the supervisor stack, then sets INTENA to enable interrupts and DMACON with bit 15 set to enable DMA channels, masks off bits 8-11 of the status register, and returns.
- `handle_disk_interrupt_request`: Reads INTENAR and checks whether bit 14 is enabled.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_bsr_andi_move_rts`: Short code fragment that calls another routine, then masks d0 with 1, then copies d0 to the memory at an offset from a0, then returns.
- `frag_tst_bne_bsr_andi_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then masks d0 with 7, then copies d0 to the memory at an offset from a0, then returns.
- `frag_bsr_andi_move_addq_rts`: Short code fragment that calls another routine, then masks d0 with 3, then copies d0 to the memory at an offset from a0, then adds 8 to the memory at an offset from a0, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies 2 to the memory at an offset from a0, then returns.
- `frag_bsr_andi_addi_move_rts`: Short code fragment that calls another routine, then masks d0 with 1, then adds 9 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_bsr_andi_move_tst_beq_addi_rts`: Short code fragment that calls another routine, then masks d0 with 31, then copies d0 to the memory at an offset from a0, then tests the memory at an offset from a0, then branches if the last result was zero, then adds 32 to the memory at an offset from a0, then returns.
- `frag_bsr_andi_move_rts_2`: Short code fragment that calls another routine, then masks d0 with 31, then copies d0 to the memory at an offset from a0, then returns.
- `initialize_sprite_animation_frames`: Calls a random-number routine eight times, storing each result masked with 7 into bytes at offsets 128 through 352 of the structure in a0, optionally OR-ing in 8 as a high-bit flag.
- `frag_bsr_andi_tst_bne_move_cmpi_bgt_bra`: Short code fragment that calls another routine, then masks d0 with 3, then tests d0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then compares d0 with 1, then branches if the comparison was greater, then copies 8 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_addq_bsr_rts`: Short code fragment that copies 9 to the memory at an offset from a0, then copies the memory at an offset from a0 to the memory at an offset from a0, then adds 1 to a0, then copies 1 to the memory at an offset from a0, then calls another routine (2 times in a row), then returns.
- `frag_move_bsr_andi_cmp_blt_subq_bra`: Short code fragment that copies d1 to the stack, then calls another routine, then masks d0 with 31, then copies a fixed memory address to d1, then compares d0 with d1, then branches if the comparison was less, then subtracts 5 from d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `merge_matching_table_entries`: Loops over two indices derived from a global counter, comparing bytes at offsets 96, 32, and 64 of a fixed table for equality between the two indexed entries.
- `frag_dbra_rts`: Short code fragment that loops back while counting down d1, then loops back while counting down d0, then returns.
- `copy_chip_memory_to_fast_memory`: Calls a copy subroutine four times, each time transferring 64 bytes from successive Chip memory regions starting at addresses a fixed address through a fixed address (spaced 512 apart) into corresponding Fast memory destinations starting at a fixed address through a fixed address, using two global pointer variables loaded into a1 and a3 as destination trackers.
- `frag_bsr_andi_mulu_adda_move_dbra_rts`: Short code fragment that calls another routine, then masks d0 with 7, then multiplies d0 by 64 (unsigned), then adds d0 to a0, then adds d0 to a2, then copies 63 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then copies the memory at a2 (advancing a2) to the memory at a3 (advancing a3), then loops back while counting down d7, then returns.
- `tiny_add_rts`: Small routine of 2 instructions that adds d2 to -(a6), then returns.
- `display_digit_from_table`: Reads a byte from a global index variable, uses it to look up a character in a table at a fixed address, adds 48 to convert it to an ASCII digit, stores the result into a global byte, copies the same index to another global location, then calls a string-rendering routine with a buffer address.
- `frag_movea_moveq_bra`: Short code fragment that copies an address to a3, then loads 12 into d2, then loads 84 into d3, then loads 1 into d4, then jumps to another point in the code.
- `frag_movea_moveq_bra_2`: Short code fragment that copies an address to a3, then loads 12 into d2, then loads 84 into d3, then loads 255 into d4, then jumps to another point in the code.
- `or_merge_bitplane_source_rows`: Nested loop that ORs bytes from source planes pointed to by a2 into destination planes pointed to by a3 at offsets 0, 3536, and 7072 (three bitplanes), advancing the source by 2 bytes and the destination by 26 bytes per iteration.
- `blit_sprites_from_descriptor_table`: Reads a byte at offset 2 of the frame structure, rotates it right by 4 and masks to extract a nibble as an index.
- `wait_blit_dma_idle_configure`: Waits until bit 6 of the custom DMA control register is clear, then saves all registers and configures a blitter transfer via another routine with width 13, height 104, source from a0, destination computed from a1 plus an offset derived from d0 shifted right by 3 and masked to even, modulo 26 in d4, and zero external modulo in d5, then restores registers and returns.
- `or_merge_word_bitplane_data`: Nested loop that ORs 16-bit words from three offset positions (0, 2696, and 5392) of the source structure in a0 into corresponding offsets of the destination structure in a1, iterating 12 times per row and repeating for 104 rows.
- `frag_lea_move_mulu_adda_rts`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a1 to d0, then multiplies d0 by 64 (unsigned), then adds d0 to a0, then copies the memory at an offset from a1 to d0, then multiplies d0 by 4 (unsigned), then adds d0 to a0, then copies a0 to a fixed memory address, then returns.
- `blit_two_bitmaps_per_frame`: Loops twice, waiting for bit 6 of DMACONR to clear before each blit, then calls the single-channel blitter setup routine to copy a region from a source bitmap at chip address a fixed address to a destination at a fixed address with width 13 and height 108, and another region from a second source at a fixed address to a second destination at a fixed address with width 8, height 28, and A-modulo 10.
- `frag_movea_move_clr_dbra_rts`: Short code fragment that copies an address to a0, then copies 2652 to d7, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `clear_and_copy_sprite_bitmaps`: Clears a large region of chip memory starting at address an address by writing zeros across four interleaved planes in nested loops.
- `load_sprite_pattern_from_table`: Looks up an index byte from a table at a global address, multiplies it by 64 to form a Chip memory offset, and copies 16 longs (64 bytes) into the structure in a2 at 40-byte strides.
- `read_and_dispatch_display_entry`: Calls a helper to resolve a pointer, reads the first byte from that pointer and stores it into a global variable at offset 35714.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `resolve_display_pointer_from_index`: Checks a flag byte at offset 3 of a global structure and returns early if zero.
- `initialize_display_buffer_planes`: Calls an initialization routine, then loops 64 times copying data from Chip memory at a fixed address into a destination tracked by a global pointer.
- `frag_clr_move_bne_bra`: Short code fragment that clears d0, then copies the memory at an offset from a2 to d0, then branches if the last result was not zero, then jumps to another point in the code.
- `configure_display_settings_from_table`: Writes a constant to a global variable and sets a flag byte, then looks up an entry in a pointer table indexed by d0.
- `tiny_move_rts`: Small routine of 2 instructions that copies 0 to (a3), then returns.
- `configure_display_list_entry`: Indexes into a table at a fixed address using an input value multiplied by 18, reads dimension and coordinate bytes from offsets 8 through 12 of the entry, shifts one value left by 3, and stores several results into global variables.
- `emit_display_list_instruction`: Writes a byte combining bit 7 of a global flag with d1 into the output buffer pointed to by a3.
- `configure_blitter_display_entries_2`: Tests four bits in the flags byte at offset 1 of the structure in a2 and, for each set bit, writes blitter control values to custom chip display registers and calls a helper routine to configure a display list entry, then stores a fill value into the display list via a global pointer.
- `frag_move_moveq_bsr_movea_bra`: Short code fragment that copies 0 to a fixed memory address, then copies 4 to a fixed memory address, then loads 55 into d1, then copies 64 to a fixed memory address, then calls another routine, then copies a fixed memory address to a5, then copies 0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_moveq_bsr_movea_bra_2`: Short code fragment that copies 0 to a fixed memory address, then copies 9 to a fixed memory address, then loads 56 into d1, then copies 64 to a fixed memory address, then calls another routine, then copies a fixed memory address to a5, then copies 0 to the memory at an offset from a5, then jumps to another point in the code.
- `configure_blitter_display_entries`: Writes values to three consecutive custom chip display registers via a global pointer, then calls another routine to configure a display list entry and clears a byte at offset minus one from a pointer loaded from a global address.
- `configure_blitter_from_flags`: Tests bit 4 of a byte at offset 1 from a2; if set, writes values 6, 0, and 192 to three consecutive custom chip registers starting at BPLCON3, loads 54 into d1, calls another routine, then clears a byte before the pointer in a5.
- `frag_movem_lea_movea_tst_bne_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a3, then copies a fixed memory address to a5, then loads the address of the memory at an offset from a3 into a4, then loads the address of the memory at an offset from a5 into a6, then tests the memory at a6, then branches if the last result was not zero, then jumps to another point in the code.
- `sort_entries_by_priority_key`: Compares a byte key at a3 with a byte key at a4; when the a4 key is greater, it swaps 4-byte entries between two linked lists (tracked by a5 and a6) and swaps the keys themselves.
- `fill_sprite_pattern_buffer`: Iterates over a table of 4-byte entries from a global pointer, computing row and column counts from the referenced structure at offsets 10 and 11, then fills a grid of 13-byte rows with a byte value derived from offset 13 of that structure masked with bit 3.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `swap_paired_global_bytes`: Swaps the contents of two adjacent global bytes at consecutive addresses, then conditionally swaps another pair of adjacent global bytes and toggles bit 7 of a third global byte if bit 0 of that byte is clear.
- `scan_grid_and_clear_region`: Reads coordinate bytes from hardware registers at 57216 through 57220 to compute a rectangular region size, then scans each row of a 13-byte-stride grid for any non-zero byte; if a non-zero byte is found it sets a global flag to 1 and returns early.
- `clear_or_fill_grid_region`: Scans a rectangular grid area for any non-zero byte; if found, sets a global flag to 1 and returns early.
- `frag_move_movem_rts`: Short code fragment that copies d6 to d1, then copies 1 to a fixed memory address, then restores saved registers from the stack, then returns.
- `blit_from_entry_table_dual`: Looks up an entry in a table at 56172 indexed by d0 multiplied by 18, reads source and destination pointers plus two dimension bytes from offsets 8 and 9 of that entry.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 2703 to d7, then loads the address of a fixed memory address into a0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then copies 1023 to d7, then loads the address of a fixed memory address into a0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_moveq_lea_add_move_dbra_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a1, then loads 56 into d7, then adds the memory at an offset from a1 to d0, then copies d0 to the memory at an offset from a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then returns.
- `combine_chip_planes_into_buffer`: Loops over entries in a structure at a fixed address, reading width and height bytes, then combines 16-bit words from three source regions by bitwise OR into a destination buffer.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `frag_lea_move_clr_andi_btst_bne_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1 to a fixed memory address, then clears the memory at an offset from a0, then masks the memory at an offset from a0 with 247, then tests bit 4 of the memory at an offset from a0, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_lea_addq_cmpi_bne_rts`: Short code fragment that calls another routine, then loads the address of the memory at an offset from a0 into a0, then adds 1 to a fixed memory address, then compares a fixed memory address with 37, then branches if the last result was not zero, then returns.
- `select_and_validate_grid_entry`: Calls a random-number routine twice to obtain two indices masked to 2 bits and 4 bits respectively, stores them at offsets 10 and 9 of the structure in a0 and into global variables.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_set_flag_byte`: Reads a byte from the pointer in a1, checks it is non-zero and bit 6 is clear, then looks up an entry in a table indexed by the lower 6 bits multiplied by 18.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `find_matching_tile_slot`: Calls another routine to get a value, then loops up to that many times calling the routine again and masking with 31 to index into two tables.
- `frag_dbra_bra`: Short code fragment that loops back while counting down d7, then jumps to another point in the code.
- `iterate_and_match_sprite_entries`: Initializes a global counter to 1 and iterates over 37 entries of a 14-byte-stride table starting at 57266.
- `blit_sprite_to_bitmap_planes`: Reads a global index, multiplies by 14 to locate an entry, then resolves a source address from a pointer table using three coordinate bytes.
- `pack_and_store_display_words`: Reads two words from global addresses, adds constants 128 and 44 respectively, then calls a bit-packing routine four times with pointers loaded from consecutive global address slots.
- `pack_bits_into_word_pair_2`: Loads two words from global addresses 47578 and 47580, adds constants 128 and 44 respectively, then calls a bit-packing routine with those values and a count of 25 using the pointer at 59324.
- `frag_move_bsr_rts`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `frag_move_adda_bsr_rts`: Short code fragment that copies a1 to a fixed memory address, then adds 108 to a1, then copies a1 to a fixed memory address, then adds 108 to a1, then copies a1 to a fixed memory address, then adds 108 to a1, then copies a1 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_3`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `frag_move_adda_bsr_rts_2`: Short code fragment that copies a1 to a fixed memory address, then adds 108 to a1, then copies a1 to a fixed memory address, then adds 108 to a1, then copies a1 to a fixed memory address, then adds 108 to a1, then copies a1 to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_4`: Short code fragment that copies an address to a fixed memory address, then copies an address to a fixed memory address, then calls another routine, then returns.
- `frag_move_bsr_rts_5`: Short code fragment that copies 59884 to a fixed memory address (2 times in a row), then calls another routine, then returns.
- `copy_word_array_to_struct`: Copies twelve consecutive 16-bit words from a global table starting at a fixed address into offsets 2 through 46 of the structure pointed to by a6, spaced 4 bytes apart, then returns.
- `pack_bits_into_word_pair`: Preserves bit 7 at the first word pointed to by a0, then distributes bits from d0 and d1 across two consecutive words using shifts, masks, and OR operations to pack them into specific bit positions, then restores saved registers and returns.
- `blit_and_update_display_masks`: Loops three times, waiting for bit 6 of DMACONR to clear before each iteration, calling a single-channel blitter setup routine to copy from chip address a fixed address to a fixed address with width 2, height 24, and A-modulo 0, advancing the source by 96 bytes and destination by 8000 bytes per pass.
- `update_display_enable_masks`: If a global flag byte is zero, divides another global byte by 12 and masks with 15 to get a threshold.
- `blit_and_copy_sprite_tiles`: Blits three groups of four sprite tiles each from chip memory to fast memory using the blitter via a shared subroutine, waiting for the DMA request bit to clear before each transfer.
- `blit_three_sprite_groups_to_chip`: Copies three groups of four sprites each from fixed chip memory addresses into the display buffer using a single-channel blit.
- `copy_blocks_to_display_buffer`: Copies four 24-byte source blocks from a fixed address into a destination buffer, writing each block as six longwords and advancing the destination by 40 bytes per block.
- `blit_four_sprite_groups_to_chip`: Copies four groups of sprites from fixed chip memory addresses into the display buffer using single-channel blits.
- `frag_bsr_rts`: Short code fragment that calls another routine (4 times in a row), then returns.
- `blit_sprite_strip_to_display`: Copies four sprites from chip memory into the display buffer using single-channel blits with dimensions of 8 pixels wide by 23 pixels tall.
- `blit_narrow_sprite_strip_to_display`: Copies four sprites from chip memory into the display buffer using single-channel blits with dimensions of 5 pixels wide by 23 pixels tall.
- `scatter_data_to_planar_bitmaps`: Copies a 26-byte record from a fixed source address into a destination buffer, then scatters six longwords plus a word to four separate offsets spaced 8000 bytes apart within the destination.
- `copy_sprite_strips_to_bitmap`: Calls a helper, then loops over 5 iterations testing bits in a global flag.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `blit_wide_sprite_strip_to_display`: Copies four sprites from chip memory into the display buffer using single-channel blits with dimensions of 13 pixels wide by 47 pixels tall.
- `blit_sprite_rows_from_table_indices`: First copies twelve groups of three sprites each (1-wide by 98-tall) from a fixed source into the display buffer.
- `blit_four_bitmaps_dual_channel`: Checks a global flag to decide whether the source starts at offset 0 or 4 from chip memory, then performs four dual-channel blits of 3-wide by 47-tall with a modulo of 40.
- `decode_nibbles_to_bitmap_words`: Reads 24 two-byte entries from a source table and decodes each word into four 4-bit nibbles, looking up each nibble in a 16-entry table at a fixed address.
- `frag_move_bra`: Short code fragment that copies a1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies a1 to a fixed memory address, then jumps to another point in the code.
- `blit_and_configure_display_planes`: Loads a base address from a global pointer, sets up a blit transfer across two interleaved bitmap planes in a loop of 3 iterations, waiting for bit 6 of the DMA control register to clear before each transfer.
- `blit_descriptor_sprites_dual_channel`: Reads a signed byte from a table indexed by a register, and if non-negative multiplies it by 10, adds a global base address to form a descriptor pointer, then calls another routine.
- `combine_three_bitmaps_by_or`: Computes a byte offset from dimensions in the descriptor pointed to by a1, then ORs together 16-bit words from three source planes at that offset and base.
- `blit_and_finalize_display_config`: Stores a constant long into a global pointer, then performs the same dual-plane blit loop as a similar routine: waits for bit 6 of the DMA control register to clear, saves registers, sets up and executes a blit transfer across two bitmap planes over 3 iterations.
- `apply_font_mask_to_character`: Saves all registers, checks a global flag and validates d0 as a lowercase letter before converting it to uppercase.
- `frag_moveq_move_add_asl_lea_movea_rts`: Short code fragment that loads 0 into d1, then copies a fixed memory address to d1, then adds d1 to d1, then copies d1 to d2, then shifts d2 left by 1, then loads the address of a fixed memory address into a1, then copies an indexed entry from a1 to a1, then returns.
- `interpret_caret_escape_sequences`: Reads bytes from a string in a0, copying each to an output buffer pointed to by a6 until a null terminator or a caret character is found.
- `render_caret_escape_string`: Saves registers, calls another routine to process a string at a fixed buffer address, then null-terminates that buffer.
- `compute_word_width_and_advance`: Checks that d0 is a space and the next character in a0 is neither null nor a caret, then sums per-character widths from a font table by iterating over non-space, non-caret characters.
- `fill_bitplanes_with_color_byte`: Reads a digit from a0, subtracts 48, and uses it to index into a table at a fixed address, storing the resulting longword as a four-byte color value.
- `frag_move_asl_lea_addq_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 left by 1, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies an indexed entry from a3 to an indexed entry from a1, then adds 8 to an indexed entry from a2, then adds 1 to a0, then returns.
- `frag_moveq_move_subi_mulu_addi_rts`: Short code fragment that loads 0 into d1, then copies the memory at a0 (advancing a0) to d1, then subtracts 48 from d1, then multiplies d1 by 1080 (unsigned), then adds an address to d1, then copies d1 to a fixed memory address, then returns.
- `frag_move_asl_lea_clr_addq_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 left by 1, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a3, then copies an indexed entry from a3 to an indexed entry from a1, then clears an indexed entry from a2, then adds 1 to a0, then returns.
- `frag_move_asl_lea_subi_ext_rts`: Short code fragment that copies a fixed memory address to d1, then shifts d1 left by 1, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to d2, then subtracts 48 from d2, then sign-extends d2, then copies d2 to an indexed entry from a1, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_subi_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then subtracts 48 from d1, then copies d1 to a fixed memory address, then returns.
- `frag_move_subi_ext_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then subtracts 48 from d0, then sign-extends d0, then copies d0 to a fixed memory address, then returns.
- `store_two_font_indices`: Reads a word index from a global variable, doubles it, then reads two ASCII digit bytes from a0.
- `frag_moveq_bra`: Short code fragment that loads 0 into d1, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d1, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 2 into d1, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 3 into d1, then jumps to another point in the code.
- `check_byte_and_call_handler`: Reads a byte from a global variable, masks it to 8 bits, adds an offset to form an indirect address into a data structure, then reads a byte through that pointer.
- `call_routine_with_table_entry`: Reads a byte from a global variable to compute an address into a table, then reads another byte from that computed location to form a second address.
- `dispatch_byte_via_offset_table`: Reads a byte from an absolute address, masks it to 8 bits, adds a constant offset to form a pointer into a second table, loads a data byte at offset 64 of that entry into d1, sets a1 to a fixed address, and calls a shared handler routine.
- `dispatch_byte_via_offset_table_variant`: Reads a byte from an absolute address, masks it to 8 bits, adds a constant offset to form a pointer into a second table, loads a data byte at offset 96 of that entry into d1, sets a1 to a different fixed address, and calls the same shared handler routine.
- `dispatch_byte_via_offset_table_wide`: Reads a byte from an absolute address, masks it to 8 bits, adds a constant offset to form a pointer into a second table, loads a data byte at offset 416 of that entry into d1, sets a1 to yet another fixed address, and calls the shared handler routine.
- `frag_move_cmp_beq_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then compares d0 with a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then copies 51636 to a1, then copies d0 to d1, then calls another routine, then returns.
- `frag_move_movea_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then copies 51824 to a1, then copies d0 to d1, then calls another routine, then returns.
- `frag_move_movea_jsr_rts_2`: Short code fragment that copies a fixed memory address to d0, then copies 52016 to a1, then copies d0 to d1, then calls another routine, then returns.
- `conditionally_render_escape_string`: Saves a0 on the stack, then reads a byte from a global variable to compute an indirect address into a data structure.
- `frag_movea_bsr_rts`: Short code fragment that copies 60331 to a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_move_movea_jsr_rts_3`: Short code fragment that copies a fixed memory address to d0, then copies 55330 to a1, then copies d0 to d1, then calls another routine, then returns.
- `frag_move_movea_jsr_rts_4`: Short code fragment that copies a fixed memory address to d0, then copies 57784 to a1, then copies d0 to d1, then calls another routine, then returns.
- `split_nibbles_and_dispatch_twice`: Reads a global byte, shifts it right by 4 to extract the high nibble, places it in d1 with a1 set to one table address, and calls a handler; then re-reads the same global byte, masks the low nibble, places it in d1 with a different table address in a1, and calls the handler again.
- `frag_move_addq_rts`: Short code fragment that copies 32 to a fixed memory address, then adds 1 to a0, then returns.
- `frag_move_addq_rts_2`: Short code fragment that copies 0 to a fixed memory address, then adds 1 to a0, then returns.
- `format_seconds_as_ascii_digits`: Writes the character '1' to the output buffer pointed to by a6, reads a global byte representing a count of seconds, divides it by 60 to get minutes (converted to ASCII), writes a colon separator, then extracts and writes the tens and units digits of the remainder as ASCII characters.
- `frag_movem_move_subq_bpl_rts`: Short code fragment that saves registers on the stack, then copies the memory at a1 (advancing a1) to d0, then subtracts 1 from d1, then branches if the last result was not negative, then restores saved registers from the stack, then returns.
- `frag_move_bra_3`: Short code fragment that copies d0 to the memory at a6 (advancing a6), then jumps to another point in the code.
- `frag_movem_andi_beq_clr_move_adda_subq`: Short code fragment that saves registers on the stack, then masks d1 with 255, then branches if the last result was zero, then clears d0, then copies the memory at a1 (advancing a1) to d0, then adds d0 to a1, then subtracts 1 from d1, then jumps to another point in the code.
- `frag_move_bsr_movem_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_mulu_adda_andi_move_asr_rts`: Short code fragment that multiplies d3 by 40 (unsigned), then adds d3 to a1, then masks d2 with 65535, then copies d2 to d4, then masks d4 with 15, then shifts d2 right by 3, then masks d2 with 254, then adds d2 to a1, then returns.
- `initialize_display_and_parse_strings`: Sets COLOR01 to white, enables DMA via DMACON, programs COP1LCH, triggers COPJMP1, then re-enables DMA with bit 15 set.
- `frag_dbra_bsr_move_bra_lea_rts`: Short code fragment that loops back while counting down d6, then calls another routine, then copies 3840 to a fixed memory address, then jumps to another point in the code, then loads the address of the memory at an offset from a1 into a1, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1999 to d0, then clears the memory at a0, then clears the memory at an offset from a0 (3 times in a row), then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d0, then returns.
- `frag_move_andi_asl_add_addi_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then copies a fixed memory address to d0, then masks d0 with 31, then copies a fixed memory address to d1, then shifts d1 left by 4, then adds d1 to d0, then adds 40 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_addq_cmpi_blt_moveq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with 4, then branches if the comparison was less, then loads 0 into d0, then adds 1 to a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to a fixed memory address, then returns.
- `frag_subq_bpl_move_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was not negative, then copies 49 to a fixed memory address, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then copies 59 to a fixed memory address, then subtracts 1 from a fixed memory address, then returns.
- `frag_move_lea_moveq_clr_dbra_rts`: Short code fragment that copies 0 to a fixed memory address (3 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 51 into d0, then clears the memory at a0 (advancing a0), then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `load_entry_from_indexed_table`: Reads a byte index from a global variable, multiplies it by 8, and adds the result to a base address at a fixed memory location.
- `tick_countdown_timers_and_toggle`: Decrements two independent countdown bytes in global variables; when either reaches zero it reloads from a companion variable, toggles a flag byte between 0 and 1 if its value is at most 1, and calls an external routine with the flag as argument.
- `check_matching_word_pairs`: Compares a global byte against 3 and branches to another routine if greater.
- `check_mode_and_call_handler`: Compares a global byte at offset d5a9 against 14 and branches if equal, then compares it against 24; if not equal it exits.
- `frag_movem_lea_moveq_move_addx_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 3 into d2, then copies 41 to d0, then copies the memory at a0 to d1, then adds d1 and the extend flag to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d2, then restores saved registers from the stack, then returns.
- `increment_four_bytes_with_carry`: Loops 4 times over consecutive bytes starting at a global address, adding the value 41 (with carry propagation via addx) to each byte in sequence, then returns after restoring saved registers.
- `compare_and_copy_color_registers`: Saves all registers, clears a 32-byte table at a fixed address in a loop of 8 iterations writing longwords.
- `copy_blitter_registers_to_hardware`: Saves all data and address registers, then loops 16 times copying words from a global memory area into the custom chip register block: each iteration writes one word to offset 32 of the destination and copies another word through incrementing pointers.
- `decrement_and_copy_color_registers`: Saves all registers, then copies 8 longwords from the address in a0 into a table at a fixed memory location.
- `copy_blitter_registers_to_hardware_2`: Saves all data and address registers, then loops 16 times copying words from a global memory area into the custom chip register block: each iteration writes one word to offset 32 of the destination and copies another word through incrementing pointers.
- `frag_move_cmp_beq_clr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then returns.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `frag_move_rts_3`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 38330 to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 16384 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 49152 to a fixed memory address, then returns.
- `handle_ciaa_timer_interrupt`: Clears the CIA-A interrupt request bit 3, reads the CIA-A interrupt control register, and if bit 4 is clear and bit 3 is set, initiates a serial transfer by writing to the shift data register, configuring Timer A for output, then polls until the transfer completes.
- `read_joystick_ports_to_bitmask`: Reads the CIA-A peripheral port register (joystick data), tests individual bits for two joystick directions, computes a parity check on the shifted value to detect another direction, checks bit 7 of the CIA-B port register for a fire button, and accumulates the results as individual bits in a bitmask stored to a global word.
- `update_position_from_mouse_input`: Copies two 16-bit global values into adjacent globals as previous positions.
- `clamp_values_against_thresholds`: Compares d0 against a global word at offset f274; if d0 is greater, stores that global word into offset f260.
- `poll_joystick_fire_buttons`: Compares a global word in d0 against a threshold and conditionally copies two global words.
- `frag_move_cmp_bne_clr_bra`: Short code fragment that copies d0 to a fixed memory address (2 times in a row), then compares d1 with a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `frag_move_rts_5`: Short code fragment that copies d1 to a fixed memory address (2 times in a row), then returns.
- `configure_blitter_single_channel`: Sets up a single-channel blit by writing source pointer from d0 to BLTAPTH, destination pointer from d1 to BLTDPTH, computing BLTDMOD as d4 minus twice d2, setting BLTCON0 to 2544 and BLTCON1 to zero, packing width and height into BLTSIZE, then enabling DMA with 33792.
- `configure_blitter_dual_channel`: Sets up a two-channel blit by writing d0 to both BLTCPTH and BLTDPTH, d1 to BLTAPTH, and d2 to BLTBPTH. Sets BLTAMOD and BLTBMOD to 65534, computes BLTDMOD and BLTCMOD from d6 minus twice d3, derives BLTCON0 and BLTCON1 from d5 shifted left by 12 with control bits 4042, sets the mask to a fixed address, packs size into BLTSIZE, and enables DMA.
- `configure_blitter_with_external_modulo`: Similar to a single-channel blit setup but takes the A-modulo value from d5 instead of hardcoding zero.
- `configure_blitter_destination_only`: Sets up a minimal blit using only the destination channel.
- `decompress_track_data`: Validates input parameters against a maximum size from a header structure, checks for a specific four-character identifier and version string at offset 3552 of a global data block, then traverses a linked list of word-sized entries using signed offsets to decompress run-length-encoded track data into a 512-byte buffer.
- `frag_movem_movea_lea_bsr_tst_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `compare_strings_up_to_fifteen_bytes`: Compares two null-terminated strings byte by byte starting at a global pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_blitter_cell_copy`: Saves registers and sets up a frame on the stack.
- `initialize_disk_read_loop`: Clears three word-sized fields in the frame pointed to by a6, then calls another routine with d2 loaded from offset -18 of the frame.
- `retry_disk_read_with_drive_motor`: Loops up to 4 times attempting a disk operation.
- `validate_disk_track_and_sector`: Loops up to 10 times reading disk data and checking results.
- `process_object_slot_loop`: Loops up to 11 times, each iteration computing a pointer into an object table by multiplying a counter at offset -8 of the frame structure by 1088 and adding it to a base pointer.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `wait_for_disk_ready_signal`: Loops up to 85 times checking CIAA_PRA bit 4 for the disk-ready signal while calling a subroutine each iteration.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr_movea_rts`: Short code fragment that calls another routine, then copies the top of the stack to a0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movea_jsr_move_rts`: Short code fragment that copies 46224 to a0, then calls another routine, then copies the top of the stack to a0, then copies 255 to a fixed memory address, then returns.
