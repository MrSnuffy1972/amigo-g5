# Game 716 (soccer kid (1994)(krisalis software)[cr flt]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00716). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3629460 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 20 of 20 units identical (bytes and relocations), 64 raw-word lines |
| Functions named and described | pass, 307 of 307 named (0 author symbols), 307 of 307 described (118 by rule, 125 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1355 of 1356 (99.93%) |
| Recovered without load address (counted in proof 1, flagged) | 8704 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5002 of 5018 instructions identical in start and length, 2 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3283 |
| code | 17988 |
| data | 3607662 |
| padding | 15 |
| unused | 512 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf:bootblock | 1 | 176 | 13 |
| logged disk load from Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf boot-block load | 1 | 116 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1181 | 50 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 56 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 241 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2200 | 173 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 32 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 851 | 26 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf bytes 511488-520192 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- soccer kid (1994)(krisalis software)[cr flt](disk 1 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf: custom-format (non-DOS) disk, 1757 non-empty blocks: matched against track-loaded segments
- soccer kid (1994)(krisalis software)[cr flt](disk 2 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 2 of 4).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- soccer kid (1994)(krisalis software)[cr flt](disk 3 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 3 of 4).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- soccer kid (1994)(krisalis software)[cr flt](disk 4 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 4 of 4).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- soccer kid (1994)(krisalis software)[cr flt](disk 1 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf: the boot block reads 3584 bytes from disk offset 618496 to an address (found statically); recovered as a unit
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 693 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 15 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 80 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 338 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-recap-rs-m1500): 173 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- soccer kid (1994)(krisalis software)[cr flt](disk 1 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf: bytes 511488-520192 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying code at an address (35 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (10 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (49 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (14 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (50 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (34 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (48 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (51 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (41 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (52 bytes change between runtime segment an address (play-rs-recap-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (52 bytes change between runtime segment an address and runtime segment an address (play-rs-recap-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- soccer kid (1994)(krisalis software)[cr flt](disk 1 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf: 2 logged loads cover 12288 bytes of the image
- soccer kid (1994)(krisalis software)[cr flt](disk 1 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- soccer kid (1994)(krisalis software)[cr flt](disk 1 of 4)/Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf: blocks 1017-1207 (bytes 520704-618496) outside the filesystem hold data, not code (opcode density 0.000, entropy 5.95)
- 1 never-loaded region(s), 8704 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 5 packed track region(s), 3488768 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf:bootblock

- `setup_interrupts_and_dma`: Configures interrupt and DMA settings by enabling specific bits in hardware control registers, sets up an I/O request structure with command code 2, and executes a library call to perform the I/O operation.
- `install_vectors_copy_block`: Writes three routine addresses into a fixed low memory vector slot, clears a shared word, and copies a block of twenty-seven words from a routine to a fixed memory location.
- `copy_word_block`: Calls a routine that copies words from a source pointer to a destination pointer, advancing both by one word per step until a counter in the data register runs out.
- `copy_word_block_forward`: Copies words from a source pointer to a destination pointer, advancing both by one word per step until a counter in the data register runs out.
- `write_text_marker_by_flag`: Writes the four-character text marker FAT0 to a destination pointer, or FAT1 when a bit of a shared state word is set.
- `detect_refresh_rate_hz`: Resets the CIA port and timer registers, then reads a counter from two bytes and compares it with a fixed threshold.
- `wait_until_status_byte_clear`: Repeatedly checks a status byte at a fixed offset from a base register and returns minus one once its top bit is clear.
- `clear_buffer_and_fill_tags`: Clears a fixed-size buffer, writes two four-character text tags into it, then calls two other routines.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (movea.l, movea.l) and then falls through into the code that follows, with no return of its own.
- `walk_list_from_given_node`: Walks the same kind of linked list starting from the pointer already held in a register, stopping at the first node with the selected bit set or at the end.
- `store_control_word_or_halt`: If a shared flag is clear, it stores a computed control word into a structure and returns.
- `copy_longword_and_tag`: Copies one longword from a source pointer to a destination pointer, then stores a tagged word that combines the data register D0 with a fixed two-letter tag into a structure field.
- `setup_io_request`: Configures an I/O request structure with command code 2, sets up several memory fields, and then executes a library call to perform the I/O operation.

### logged disk load from Soccer Kid (1994)(Krisalis Software)[cr FLT](Disk 1 of 4).adf boot-block load

- `select_half_or_input_word`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `lookup_and_mask`: Performs a lookup in a table using a calculated index and applies a bitwise AND operation with a value from another register before returning the result.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_bne_movem_rts`: Short code fragment that merges 128 into d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_tst_beq_movea_bra`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies the memory at a1 to a1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `render_match_scene_with_blits`: Advances a PRNG seeded with the vertical beam position until a counter reaches 25, clears a 32-entry word table and initializes four longword entries spaced 40 bytes apart from a base pointer.
- `blit_sprite_rows_from_command_stream`: Reads bytes from a command buffer in a0; for each byte that is nonzero, not 229, and at least 38, it computes a source address by multiplying the byte minus 38 by 130 and adding to a table base.
- `repack_nibble_packed_pixel_data`: Reads 32 source words from a buffer pointed to by a0, extracts four-bit nibbles at bit positions 8-11, 4-7, and 0-3, accumulates them across 16 iterations into three partial sums, then packs the accumulated values back into a single word stored to the destination buffer pointed to by a1.
- `frag_movea_moveq_bra`: Short code fragment that copies a location in the code to a0, then loads 2 into d0, then jumps to another point in the code.
- `copy_words_between_buffers`: Loops 16 times, each iteration clearing a global word then testing it in a tight spin loop until nonzero, then copies 32 words from a source pointer (advancing by 32 bytes per outer iteration) to a destination at offset 110 of another global base, with the destination advancing by 4 bytes per word.
- `blit_fixed_block_with_wait`: Loads two chip-memory addresses from global variables (one offset by 25622), configures the blitter with BLTCON0 set to 9F0, full first-word masks, A modulo of 32, D modulo of 0, sets the A pointer and D pointer, writes a size of 4100 into BLTSIZE, then polls DMACONR bit 6 until the blitter is idle before returning.
- `configure_blitter_transfer`: Sets the Amiga custom blitter control registers, first-word and last-word masks to all-ones, modulo values, source pointer from a global plus offset 25622 decimal, destination pointer from another global, and size to 4100 decimal, then polls bit 6 of the DMA control register until it clears before returning.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `poll_flag_in_loop`: Repeatedly calls a subroutine that tests a global variable and returns a status byte, spinning in an inner loop until the returned value is at least 1, then repeating the outer call indefinitely.
- `frag_ori_bsr_move_clr_rts`: Short code fragment that merges 124 into d4, then merges 0 into d0, then merges 66 into d0, then merges 60 into d4, then merges 16 into d0, then calls another routine, then copies a0 to a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `copy_block_from_source`: If the negative flag is clear, stores a global variable into offset 2 of the parameter block in a1, reads a source pointer from offset 6 and a size field from offset 10, divides the size by 512 to get a word count, then copies that many longwords from the source buffer pointed to by a0 into the destination buffer pointed to by a6 using an unrolled loop of 128 longword moves per iteration.
- `frag_subq_moveq_movem_rts`: Short code fragment that subtracts 1 from a fixed memory address, then loads 255 into d1, then restores saved registers from the stack, then returns.
- `frag_move_subq_bmi_movea_cmp_beq_adda_d`: Short code fragment that copies a fixed memory address to d7, then subtracts 1 from d7, then branches if the last result was negative, then copies a fixed memory address to a1, then compares d5 with the memory at a1, then branches if the last result was zero, then adds 14 to a1, then loops back while counting down d7, then loads 255 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_subq_mulu_adda_rts`: Short code fragment that copies a fixed memory address to a2, then copies a fixed memory address to d7, then subtracts 1 from d7, then multiplies d7 by 14 (unsigned), then adds d7 to a2, then returns.
- `find_smallest_entry_and_free_it`: Scans a table of 14-byte entries starting from a global pointer, tracking the minimum value found at offset 2 of each entry across all active slots.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `allocate_memory_block`: Aligns the requested size in d0 up to an eight-byte boundary, then walks a linked list of free blocks starting from a global head pointer at a fixed address.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `free_memory_block`: Takes a pointer to an allocated block's data area in a0, adjusts back by eight bytes to reach its header, and walks the free-list from a global head to find the correct insertion point.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_moveq_tst_beq_lea_move_movea`: Short code fragment that saves registers on the stack, then loads 0 into d0, then tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d2, then branches if the last result was zero, then copies d2 to a0, then adds the memory at an offset from a0 to d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `check_flag_and_process_frame`: Tests a global variable and returns immediately with -8 if it is zero.
- `validate_index_and_call_handler`: Subtracts three from the value in d3 and checks whether the result is between zero and three inclusive.
- `advance_frame_counter_loop`: Checks a state byte at offset 46 of the structure in a6, returning early with different values if it is negative or nonzero.
- `frag_lea_move_andi_divu_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a4, then loads the address of a fixed memory address into a6, then copies an address to d4, then masks d2 with 65535, then divides d2 by 11 (unsigned), then returns.
- `frag_move_swap_rts`: Short code fragment that copies d0 to the memory at an offset from a6, then copies d1 to the memory at an offset from a6, then copies d2 to the memory at an offset from a6, then swaps the halves of d2, then copies d2 to the memory at a6, then returns.
- `reset_structure_and_advance_counter`: Saves three fields from the structure in a6 onto the stack, copies the long at offset 50 into offset 2, sets the long at offset 32 to 5632 decimal, clears the byte at offset 0, then calls subroutines that check conditions.
- `validate_player_slot_index`: If d3 is non-negative, compares it against four long values at offsets 54, 58, 62, and 66 of the structure in a6 to assign a slot number (3 through 6) in d7, then returns.
- `initialize_device_registers_and_command`: Copies a pointer from offset 36 to offset 40 of the structure in a6, sets a word at offset 44 to 2, calls a setup routine, then raises the interrupt mask and writes several hardware register values (17545, 25088, 38144, 16384, 39425, 2) through pointers derived from a6 and a4.
- `poll_interrupt_timeout_wait`: Loops up to nineteen times, calling another routine with a value of negative thirty-two thousand each iteration and then checking bit one of the disk interrupt-request register; if that bit is set it stores two at offset one hundred fifty-six and sixteen thousand three hundred eighty-four at offset thirty-six of the structure in a4 and returns zero.
- `modify_device_register_byte`: Calls another routine to obtain a byte value, then reads the byte at offset 256 of the structure pointed to by a1.
- `copy_buffer_chunk_forward`: Sets a byte at offset one of the structure in a6 to negative one, loads a source pointer from offset two and a remaining count from offset thirty-two.
- `frag_move_subq_bne_moveq_bra`: Short code fragment that copies the memory at a5 (advancing a5) to the memory at a0 (advancing a0), then subtracts 1 from d5, then branches if the last result was not zero, then loads 0 into d5, then jumps to another point in the code.
- `scan_chunk_table_and_copy_bytes`: Scans a table of 16-bit entries starting at offset 36 of the structure in a6, searching for a sentinel value of 17545 and skipping past it, then calls another routine to obtain a key byte which is compared against the byte at offset 0 of the structure.
- `combine_masked_word_pairs`: Reads a long from the address in a0 and another long from the address in a3, masks each with the value in d4, doubles the first masked result by shifting left one bit, then ORs the second masked value into it and returns the combined result in d0.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies 12888 to d0, then calls another routine, then returns.
- `toggle_register_bit_and_call`: Reads a byte from offset 256 of the structure in a1, clears its least significant bit by masking with two fifty-four, stores it back, then increments the value by one and stores it again to the same offset.
- `frag_sf_move_lsr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_andi_addq_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 224, then adds 8 to d0, then copies d0 to the memory at an offset from a1, then copies 130 to the memory at an offset from a1, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then calls another routine, then returns.
- `frag_move_bsr_sf_lsr_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then clears a fixed memory address, then copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then returns.
- `iterate_entries_test_bit`: Checks whether a 16-bit field at offset 30 of the structure in a6 is zero; if not, iterates over entries by repeatedly calling two helper routines to get an index and read entry data, entering a loop that calls a third routine when bit 0 of the entry value matches or does not match a condition determined earlier.
- `frag_move_andi_ori_bclr_nop_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 253, then merges 122 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `frag_move_andi_ori_bclr_nop_rts_2`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 253, then merges 120 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `frag_move_tst_bne_bsr_st_bclr_ori`: Short code fragment that copies d0 to the stack, then tests an indexed entry from a6, then branches if the last result was not zero, then calls another routine, then sets an indexed entry from a6 to all ones, then copies the memory at an offset from a1 to d0, then clears bit 7 of d0, then copies d0 to the memory at an offset from a1, then merges 122 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: Consists entirely of fifteen ori.b instructions with immediate value zero targeting d0, which are no-ops that change nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bclr_move_nop_rts`: Short code fragment that clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then returns.
- `send_command_with_retry`: Checks a per-index flag at offset 23 of the table in a6, calling another routine and setting it if clear.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code_2`: Consists entirely of thirteen ori.b instructions with immediate value zero targeting d0, which are no-ops that change nothing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_bit_and_poll_status`: Clears the bit indexed by d7 in the byte at offset 256 from a1, calls another routine, then enters a retry loop up to 20 times calling a subroutine and checking whether bit 5 of the byte pointed to by a2 is set, returning when it is.
- `reset_and_toggle_bit`: Resets a byte in a table indexed by d7 relative to a6 to zero, then performs a sequence of bitwise operations on the byte at offset 256 from a1 to clear and then set a specific bit indexed by d7, followed by a call to another routine.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_register_with_bit_set`: Writes d0 to offset 256 from a1 after setting bit 7, then writes a modified value with bits forced on and off, clears the bit indexed by d7, writes again, sets that bit, writes once more, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_custom_bit_in_register`: Reads the byte at offset 256 of the structure pointed to by a1, modifies bits using the value in d0 and a bit position from d7 (masked to 0-31), writing intermediate values back to the same offset.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `write_register_with_bit_set`: Writes d0 to offset 256 from a1 after setting bit 7, then writes a modified value with bits forced on and off, clears the bit indexed by d7, writes again, sets that bit, writes once more, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_bclr_bset_bsr_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then sets bit d7 of d0, then copies d0 to the memory at an offset from a1, then copies 15036 to d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_moveq_rol_cmpi_beq_cmp_bne_dbra_rt`: Short code fragment that loads 3 into d2, then rotates d0 left by 8, then rotates d1 left by 8, then compares d1 with 42, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then loops back while counting down d2, then loads 251 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_lea_moveq_bsr_addq_cmpi_ble_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a3, then loads the address of the memory at an offset from a6 into a5, then loads 3 into d7, then calls another routine, then adds 1 to a3, then adds 4 to a5, then adds 1 to d7, then compares d7 with 6, then branches if the comparison was less or equal, then returns.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `clear_and_set_hardware_bit`: Clears the bit selected by d7 (masked to 0-31) from a byte at offset 256 of the pointer in a1, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_data_word_table`: Contains thirteen consecutive data-register words, each decoded as a no-op OR-immediate-zero instruction, forming a table of zero-valued 16-bit entries rather than executable code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_set_and_restore_bit`: Clears the bit selected by d7 (masked to 0-31) from a byte at offset 256 of the pointer in a1, then calls another routine.
- `handle_joystick_port_state_machine`: Calls helper routines to read hardware state.
- `frag_move_subq_add_clr_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then clears an indexed entry from a6, then returns.
- `frag_move_subq_add_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then copies an indexed entry from a6 to d0, then returns.
- `frag_move_subq_add_rts_2`: Short code fragment that copies d1 to the stack, then copies d7 to d1, then subtracts 3 from d1, then adds d1 to d1, then copies d0 to an indexed entry from a6, then copies the top of the stack to d1, then returns.
- `frag_move_subq_add_addq_rts`: Short code fragment that copies d0 to the stack, then copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then adds 1 to an indexed entry from a6, then copies the top of the stack to d0, then returns.
- `frag_move_subq_add_cmp_rts`: Short code fragment that copies d7 to d0, then subtracts 3 from d0, then adds d0 to d0, then compares d6 with an indexed entry from a6, then returns.
- `verify_paired_routine_results`: Calls two unnamed routines and compares their results; when they match it calls both again and compares once more.
- `frag_lsr_subq_moveq_move_eor_dbra_and_r`: Short code fragment that shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d4, then returns.
- `poll_joystick_ports_and_update_state`: Checks a global flag at offset 49 of the structure in a6; if clear, it loops from index 3 to 6 calling helper routines that read hardware state, writing zero or 255 to paired bytes at offsets 71 and 75 based on whether bits 2 and 5 of a status byte are both set.
- `frag_lsr_move_subq_eor_dbra_and_rts`: Short code fragment that shifts d1 right by 2, then copies the memory at a0 (advancing a0) to d0, then subtracts 2 from d1, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with d4, then returns.
- `merge_shifted_mask_long`: Combines two longs with a mask-based shifted merge, clears the top bit when the preceding byte's bit zero is set, and stores the result at the target address.
- `configure_dma_parameters`: Raises the interrupt priority to 7, initializes several fields of a structure pointed to by a4 (offsets 68, 98, 100, 102, 112), then sets DMA control values at offsets 64, 66 and 88 using d0 as a size parameter.
- `frag_move_ori_bclr_nop_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a1 to d0, then merges 120 into d0, then clears bit d7 of d0, then copies d0 to the memory at an offset from a1, then pauses for one no-operation step, then copies the top of the stack to d0, then returns.
- `frag_move_ori_rts`: Short code fragment that copies d0 to the stack, then copies the memory at an offset from a1 to d0, then merges 120 into d0, then copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `frag_st_rts`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `zero_filled_data_block`: Contains fourteen sixteen-bit words all equal to zero, forming a block of null data referenced by address rather than executed as instructions.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then copies the top of the stack to d0, then returns.
- `frag_st_rts_2`: Short code fragment that sets a fixed memory address to all ones, then returns.
- `frag_sf_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_lea_movea_move_cmpi_bcc_moveq_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a0 into a3, then copies the memory at an offset from a6 to a5, then copies the memory at an offset from a6 to d5, then compares d5 with 512, then branches if the carry flag is clear, then loads 0 into d0, then returns.
- `frag_subi_beq_rts`: Short code fragment that subtracts 512 from the memory at an offset from a6, then branches if the last result was zero, then returns.
- `install_cop1_jump_list`: Saves d0 and a0 on the stack, then checks two global flags.
- `read_mouse_and_accumulate_delta`: Reads the JOY0DAT register into a global variable, compares it against a previously stored value, and if different computes the byte-wise difference to accumulate into two separate 16-bit accumulator globals.
- `handle_cia_interrupt_and_timer`: Reads the CIAA interrupt control register, writes 8 to INTREQ to clear the timer interrupt, and merges the value into a global flag byte.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_movem_lea_move_andi_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a fixed memory address to d3, then masks d3 with 64, then copies a fixed memory address to d1, then jumps to another point in the code.
- `update_button_state`: Reads bits from a table and updates a global variable using bitwise OR operations based on those bits, while also checking bits in the CIAA and custom status registers.
- `process_event_queue_entry`: Tests bit 0 of a global flag and branches if clear; otherwise clears bit 1 of another global, conditionally sets bit 7 in d0, clears bit 2 of the first global, then loads a pointer from a global address into a0, stores d0 as a byte at that pointer, clears the following byte, and saves the pointer to a global variable.
- `frag_movea_cmp_bne_cmpi_beq_addq_bra`: Short code fragment that copies a fixed memory address to a0, then compares d0 with the memory at a0, then branches if the last result was not zero, then compares the memory at an offset from a0 with 255, then branches if the last result was zero, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `advance_event_queue_pointer`: Advances a0 by 2, stores d0 as a byte at the new position, clears the following byte, and saves the pointer to a global variable.
- `handle_cia_b_interrupts`: Reads the interrupt request flags from CIA-B, acknowledges the custom chip's vertical blank interrupt by writing 8192 to the interrupt request register, and merges the CIA-B flags into a global variable.
- `handle_vertical_blank_interrupt`: Reads and acknowledges interrupt request bits for bits 0 and 2; on bit 2 it increments a frame counter, and on bit 0 it decrements a BCD-encoded timer with borrow propagation across three byte fields, resetting to zero when the value wraps below zero, then calls subroutines to update button state, decrement another timer, and perform a blit.
- `ack_intreq_set_constants`: Reads the interrupt request register, writes back only bit 4 to acknowledge it, then stores four 16-bit constants (154, 32767, 150, 32767) into consecutive words in a table and clears a byte in a global variable before returning via RTE.
- `reset_cia_timers_and_interrupts`: Writes to CIA chip B registers: sets the control register to 128 decimal, clears three time-of-day registers (high, middle, low) twice each, sets the interrupt control register to 132 decimal, and clears a global word variable.
- `frag_tst_beq_subq_bpl_move_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then branches if the last result was not negative, then copies 5 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `toggle_cia_register_and_load_table_values`: Reads the CIA Parallel Register A at offset 3840 of the hardware base, clears bit 7 and optionally sets it back depending on a global flag.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `assign_register_to_global`: If a global variable is zero, it assigns a value from a register to that global variable.
- `initialize_level_data_and_audio`: Checks a global flag and returns if already set; otherwise raises interrupt priority, calls two subroutines to load data, fills an array of 31 pointers with stride 30, scans 128 bytes at offset 952 to find the largest value, computes a row address, then loops 30 times storing cleared longs and advancing through a global pointer table.
- `update_audio_volumes_in_loop`: Loops up to 64 times, each iteration reading byte at offset 19 from four separate data structures, subtracting a global word counter, and writing the result (or zero if negative) to Custom chip volume registers at offsets 168, 184, 200, and conditionally 216.
- `reset_audio_volumes_and_dma_control`: Clears a global word, then zeroes the volume registers for audio channels 0, 1, and 2 by writing 0 to offsets 168, 184, and 200 of the Custom chip base.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_addq_move_cmp_bcs_clr_tst_beq_bsr`: Short code fragment that adds 1 to a fixed memory address, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the carry flag is set, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `dispatch_and_clear_audio_channels`: Calls three sub-routines in sequence, touching audio channel length registers AUD0LCH through AUD3LCH. After the third call it tests a global variable and conditionally calls one more routine if that variable is nonzero before returning.
- `load_sprite_definitions_to_audio`: Computes an audio chip address by reading a byte index from a global variable, using it to look up a value in a table at offset 952 of a base structure, multiplying that value by 4 and shifting left by 8, then adding a word offset.
- `init_sprite_from_type_table`: Loads a sprite entry by extracting a type index from the high nibble of byte 0 and low nibble of byte 1 of the structure in a6, then looks up animation data from two tables at a fixed address and a fixed address.
- `update_sprite_state_and_dma`: Updates sprite position fields at offsets 10 and 36 of the structure in a6 by adding a delta from d3, stores a word from a3 into offset 14, computes a clamped timer value from byte offset 19 against a global variable and writes it to a5.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `resolve_sprite_entry_and_apply_dma`: Looks up the low 12 bits of the structure at a6 in a table of 37 word entries, then uses byte offset 18 of that structure as an index into a record array with stride 72 to overwrite word offset 16.
- `frag_bclr_bne_rts`: Short code fragment that clears bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_ori_rts_2`: Short code fragment that copies a fixed memory address to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_bclr_bne_rts_2`: Short code fragment that clears bit 1 of a fixed memory address, then branches if the last result was not zero, then returns.
- `update_audio_channels_and_scroll`: Copies four pairs of audio sample length and data pointer from global structures into the AUD0 through AUD3 length and location registers at custom base plus 0, then manages a word counter by adding 16 or subtracting 16 with wraparound checks against 1024.
- `dispatch_fragment_action_type`: Calls another routine, reads a 16-bit value at offset 2 of the structure in a6 masked to 12 bits, and branches if zero; otherwise extracts the low nibble of that word and dispatches via a jump table to one of several handlers (types 0 through 7, plus types 10 and 14), with type 0 further consulting a global variable divided by three to select a direction.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a6 to the memory at an offset from a5, then returns.
- `select_direction_from_global_and_nibble`: Reads a byte from a global variable, divides it by three as a signed operation, and branches based on the high word of the quotient being zero or two.
- `frag_moveq_move_andi_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a6 to d2, then jumps to another point in the code.
- `search_table_for_matching_entry`: Doubles d0, indexes into a table at a PC-relative base using the byte at offset 18 of a6 multiplied by 72 as an offset, then loops up to 36 times comparing successive word entries against the word at offset 16 of a6.
- `frag_move_rts_3`: Short code fragment that copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `frag_move_rts_4`: Short code fragment that copies d2 to the memory at an offset from a5, then returns.
- `decrement_position_with_lower_wrap`: Checks that a global flag is zero, then masks the low nibble of the byte at offset 3 of a6 against a global mask, subtracts that value from the word at offset 16 of a6, and if the lower 12 bits fall below 113 it wraps them to 113 while preserving the upper four bits.
- `increment_position_with_upper_wrap`: Checks that a global flag is zero, then masks the low nibble of the byte at offset 3 of a6 against a global mask, adds that value to the word at offset 16 of a6, and if the lower 12 bits exceed 856 it wraps them down to 856 while preserving the upper four bits.
- `search_table_and_set_direction`: Reads a 12-bit index from offset 0 of the structure in a6, then searches a table of 36 word entries (each entry spaced by 74 bytes based on a byte at offset 18) for the largest value not exceeding that index.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a6, then returns.
- `frag_move_beq_clr`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to the memory at an offset from a6, then clears the memory at an offset from a6.
- `advance_position_and_clamp_target`: Checks whether a word at offset 24 of the structure in a6 is nonzero and returns if zero.
- `search_and_update_value`: Subtracts a value from a structure member, potentially resetting a secondary member to zero, and then searches through a table of values to find a new value that satisfies a condition.
- `merge_nibbles_and_compute_scroll_offset`: Merges the low and high nibbles of the byte at offset 3 into the byte at offset 26 of a6 by selectively combining them, then computes a scroll offset from the byte at offset 27 shifted right by two and masked with 31.
- `compute_shifted_index_from_structure`: Reads the byte at offset 27 of a6, shifts it right by 2 and masks with 31 to form an index in d0.
- `frag_tst_bpl_move_sub_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `frag_move_andi_mulu_lsr_tst_bmi_add_bra`: Short code fragment that copies an indexed entry from a4 to d2, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then multiplies d2 by d0 (unsigned), then shifts d2 right by 7, then copies the memory at an offset from a6 to d0, then tests the memory at an offset from a6, then branches if the last result was negative, then adds d2 to d0, then jumps to another point in the code.
- `subtract_and_advance_phase`: Subtracts d2 from d0 and stores the result in offset 6 of a structure in a5, then advances a phase byte in the structure by an amount taken from the high nibble of a neighbouring byte.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls another routine, then jumps to another point in the code.
- `compute_scroll_offset_from_table`: Reads a byte at offset 3 of the structure in a6, conditionally merges its low and high nibbles into the byte at offset 28, then reads bytes at offsets 29 and 30 to compute an index into a table via a pointer loaded from a PC-relative address.
- `frag_tst_bpl_move_sub_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies 255 to d2, then subtracts d0 from d2, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies d0 to d2, then jumps to another point in the code.
- `compute_scaled_scroll_from_table_byte`: Reads a byte from memory indexed by d0 through a4, multiplies it by the low nibble of the byte at offset 28 of a6, shifts the product right by six bits to scale it into d2.
- `clamp_scroll_value_and_advance_position`: Subtracts d2 from d0, clamps the result to the range 0 through 64, subtracts a global variable and clamps again to zero or above, then stores the final word at offset 8 of a5.
- `adjust_scroll_from_speed_byte`: Reads the byte at offset 3 of a6; if nonzero, stores it into offset 32 of a6, then shifts that value left by 7 and compares against the word at offset 8 of a6.
- `frag_move_rts_5`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `adjust_scroll_by_upper_nibble_speed`: Reads the upper nibble of the byte at offset 3 of a6 and if nonzero adds it to the byte at offset 19, clamping that byte to a maximum of 64.
- `decrement_position_by_speed_nibble`: Reads the low nibble of the byte at offset 3 of a6, subtracts it from the byte at offset 19, and clears offset 19 to zero if the result is negative.
- `frag_move_subq_clr_st_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then subtracts 1 from d0, then copies d0 to a fixed memory address, then clears a fixed memory address, then sets a fixed memory address to all ones, then returns.
- `set_position_capped_at_sixty_four`: Reads the byte at offset 3 of a6, caps it at 64 if larger, and stores it into the byte at offset 19.
- `compute_combined_nibble_scroll_value`: Reads the byte at offset 3 of a6 into d0, copies it to d2, shifts d0 right by 4 and multiplies by 10, then adds the low nibble of d2.
- `frag_move_beq_clr_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then branches if the last result was zero, then clears a fixed memory address, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_move_andi_add_jmp`: Short code fragment that calls another routine, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_move_andi_lsr_jmp`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 240, then shifts d0 right by 2, then jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `update_global_from_ciaa_pra`: Masks bit zero of the byte at offset 3 of the structure in a6, shifts it left by one, and ORs the result into a global variable after clearing bit one of that variable.
- `mask_and_merge_byte`: Masks the low nibble of a byte at offset 31 from a pointer in a6 and then merges the low nibble of a byte at offset 3 from the same pointer into it.
- `frag_move_andi_or_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then masks d0 with 15, then masks the memory at an offset from a6 with 240, then merges d0 into the memory at an offset from a6, then returns.
- `store_masked_byte`: The routine reads a byte from an offset in a structure pointed to by a register, masks it with a constant, and stores the result into a different offset in the same structure.
- `test_global_flag_and_store_byte`: Tests a global byte and branches away if nonzero.
- `frag_move_bra_4`: Short code fragment that copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `store_high_nibble_from_global`: The routine shifts a global variable right by four bits and stores the resulting byte at an offset from a pointer.
- `mask_and_merge_nibble`: Masks the low nibble of a byte at offset 30 from a pointer in a6 and merges the high nibble from a byte at offset 3 of the same pointer, storing the result back at offset 30.
- `configure_dma_transfer`: Checks a nibble from offset 3 of a pointer in a6 and, if non-zero, performs several conditional checks involving a global variable and a division; if conditions are met, it updates DMA registers and copies data between several memory locations using a pointer from a5.
- `frag_tst_bne_moveq_move_andi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_bra_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then jumps to another point in the code.
- `frag_moveq_move_andi_cmp_bne_clr_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then clears the memory at an offset from a6, then copies 0 to the memory at an offset from a5, then returns.
- `frag_moveq_move_andi_cmp_bne_beq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then compares d0 with a fixed memory address, then branches if the last result was not zero, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d1 to the stack, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_andi_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_tst_bne_move_andi_lsl_or_beq`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then masks d0 with 15, then shifts d0 left by 4, then masks the memory at an offset from a6 with 15, then merges d0 into the memory at an offset from a6, then tests d0, then branches if the last result was zero.
- `update_pointer_based_on_flag`: The routine checks a high bit in a structure field; if set, it clears the field, adjusts a pointer based on a table lookup and offset, and negates the byte at the new pointer location.
- `compare_and_update_limit`: Saves all registers, checks two global flag bytes and exits early if either is nonzero.
- `frag_lea_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 3 into d1, then jumps to another point in the code.
- `initialize_audio_dma_state`: Loads the custom chip base into a5, uses d1 masked to 2 bits to index a table of pointers via a jump-table offset calculation.
- `initialize_audio_dma_state_b`: Nearly identical to the previous routine but ORs the additional value into INTENA at custom offset 280 instead of 282.
- `decrement_timer_and_trigger_audio_dma`: Decrements a global byte counter and clears it to negative one when it drops below zero.
- `acknowledge_interrupts_clear_flags`: Reads the interrupt request register, masks bits 7 through 10, and writes the result back to acknowledge those interrupts.
- `allocate_chip_memory_blocks`: Attempts to allocate memory blocks by calling an allocator routine with fourcc tags for RAMC, RAMP, RAMF, and RAMD, checking each result against a size threshold of 512 KB.
- `allocate_aligned_memory_block`: Calls two subroutines, then aligns the pointer in a1 upward by adding 15 and masking off the low three bits.
- `load_four_words_and_test`: Zeroes d2, loads a pointer to a data block, sets d7 to 63, then compares the first longword at that address with d0 and branches if not equal.
- `frag_addq_dbra_moveq_rts_move_bra`: Short code fragment that adds 2 to a0, then loops back while counting down d7, then loads 0 into d0, then returns, then copies 0 to a fixed memory address, then copies the memory at a4 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_movea_bra_2`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies the memory at a1 to a1, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_wrap_chip_address`: Computes an address by adding an address to a1 and checks whether it falls within a fixed range; if out of range it branches away.
- `frag_move_bra_5`: Short code fragment that copies 4095 to a fixed memory address, then copies 3855 to a fixed memory address, then jumps to another point in the code, then copies 20992 to a fixed memory address, then jumps to another point in the code.
- `insert_into_sorted_list`: Traverses a linked list to find an insertion point based on a value, then updates pointers to insert a new node.
- `free_memory_block_from_heap`: Saves d1 and address registers a1 and a2, then selects one of two heap list head pointers at global addresses a fixed address or a fixed address depending on whether the input pointer in a0 is below 512 KB.
- `frag_movem_lea_moveq_move_beq_movea_add`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then loads 0 into d1, then copies the memory at a0 to d2, then branches if the last result was zero, then copies d2 to a0, then adds the memory at an offset from a0 to d1, then jumps to another point in the code.
- `frag_lea_moveq_move_beq_movea_add_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 0 into d0, then copies the memory at a0 to d2, then branches if the last result was zero, then copies d2 to a0, then adds the memory at an offset from a0 to d0, then jumps to another point in the code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movea_adda_bra`: Short code fragment that copies the memory at a6 (advancing a6) to a0, then adds the memory at a6 (advancing a6) to a0, then adds a5 to a0, then jumps to another point in the code.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `decompress_rle_bitstream_data`: Reads a longword from a1 and adds it to a1 to compute a source pointer, then reads two longwords below that pointer into d5 and d0 and XORs them together.
- `frag_move_eor_roxr_bset_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then rotates d0 right through the extend flag by 1, then sets bit 31 of d0, then returns.
- `count_set_bits_in_bitstream`: Loops d1 times, shifting d0 right by one each iteration and adding the extracted bit into a 32-bit accumulator in d2 via addx.
- `decrement_global_counter`: Saves four registers to the stack, calls a routine to set up parameters, and then executes two loops that decrement values from a global variable and call another routine.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a2, then loads 14 into d7, then copies the memory at a0 to the memory at a1, then copies the memory at a0 (advancing a0) to the memory at a2, then adds 4 to a1, then adds 4 to a2, then loops back while counting down d7, then returns.
- `configure_blt_fill_and_poll`: Sets BLTAMOD and BLTDMOD to zero, BLTCON0 to 2304, BLTCON1 to zero, BLTDPTH to a fixed chip address, and BLTSIZE to 6676.
- `update_bcd_value`: Performs a series of additions and BCD adjustments on a global variable and potentially resets it to a fixed value.
- `clear_status_bits_and_dispatch`: Tests and clears bit 7 of two consecutive global bytes at fixed addresses, calling a sub-routine for each if the bit was set, then tests and clears bit 0 of two more consecutive global bytes with the same pattern.
- `render_two_digit_sprite_columns`: Clears eight word entries spaced 160 bytes apart in a buffer at a fixed address, then reads a byte from a global variable and divides it by 10 to obtain a tens digit.
- `expand_nibble_sprite_columns`: Reads a longword from a global variable, byte-swaps it, then rotates through nibbles to extract four 4-bit indices.
- `expand_high_nibble_columns`: Reads a longword from a global variable, byte-swaps it, then rotates through nibbles extracting the high 4 bits each time.
- `initialize_blt_hardware`: Resets a global variable and prepares hardware bitplane transfer parameters.
- `reset_global_state_variables`: Reads a word from offset 308 of a0 into d2, performs two bit tests against d4, sets bit 0 of d2, then zeroes two consecutive global words and stores 255 as a byte in a third global variable before returning.
- `advance_animation_frame_counter`: Reads a global word at a fixed address and branches if it equals 12.
- `increment_counter_and_fill_table`: Adds 5 to d2, calls another routine with d1 set to 4, clears a global word, increments a counter at a fixed address, and increments a byte.
- `iterate_and_update_counter_table`: Tests bit 0 of a global word and exits if set.
- `frag_move_sub_moveq_bsr_addi_addq_dbra`: Short code fragment that copies 4 to d2, then subtracts d1 from d2, then loads 4 into d1, then calls another routine, then adds 16 to d0, then adds 1 to d3, then adds 2 to a3, then loops back while counting down d7, then returns.
- `advance_entry_counter_and_call_handler`: Checks that a global flag is nonzero, then computes an offset by shifting a global word left by four and adding 104.
- `frag_movem_lea_lsl_move_bra`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then shifts d2 left by 7, then copies 4098 to d3, then jumps to another point in the code.
- `configure_blt_copy_sprite_and_poll`: Saves registers d0 through d3, computes source and destination addresses from d0 and d1, sets BLTCON0 and BLTCON1 with a control word derived from d0, configures modulo registers for vertical decrement, assigns chip memory paths for all four blitter pointers, and sets BLTSIZE to 2562.
- `split_integer_values`: Divides a value by one hundred and returns the quotient and remainder combined into a single 32-bit word.
- `modify_global_value`: Multiplies a global variable by two and conditionally applies a bitwise XOR if the carry flag is not set.
- `initialize_display_tables`: Calls another routine with a computed address and a destination pointer, then copies 15 words from a source table into a destination buffer at 4-byte stride using a dbra loop.
- `frag_sf_move_bsr_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then copies an address to d0, then calls another routine, then returns.
- `blit_four_rows_with_blt`: Computes chip-memory source and destination addresses from two index arguments, configures the blitter with modulo values of 14 and 154, then issues four consecutive blits each separated by a wait-for-DMA-idle poll on DMACONR bit 6.
- `configure_blt_and_set_flags`: Calls two subroutines in sequence, then stores the value 52112 into a global word at offset 3f30a and writes 3 into a global word at offset 3f30e.
- `frag_lea_move_beq_movea_clr_bsr_addq_db`: Short code fragment that loads the address of a fixed memory address into a6, then copies 140 to d7, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d0 to a0, then clears the memory at a6, then calls another routine, then adds 4 to a6, then loops back while counting down d7, then returns.
- `free_table_entries_loop`: Iterates over 10 entries in a table starting at a fixed address, with each entry spaced 10 bytes apart.
- `frag_lea_moveq_move_beq_movea_clr_bsr_a`: Short code fragment that loads the address of a fixed memory address into a6, then loads 3 into d7, then copies the memory at a6 to d0, then branches if the last result was zero, then copies d0 to a0, then clears the memory at a6, then calls another routine, then adds 12 to a6, then loops back while counting down d7, then returns.
- `load_masked_value_from_table`: Saves d1 and a0, loads a global base address, adds an offset of 2048 plus d1 multiplied by 4 to it, reads a longword from that computed address into d6, adds 511 to d6, then masks off the low 9 bits with an AND of a fixed address before restoring registers and returning.
- `allocate_two_memory_blocks`: Saves all data and address registers, then calls another routine twice to allocate memory blocks of sizes 14000 and 5632 bytes respectively.
- `frag_movea_bsr_rts`: Short code fragment that copies a fixed memory address to a0, then calls another routine, then copies a fixed memory address to a0, then calls another routine, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_flags_and_store_coordinates`: Tests bit 0 of byte 22 in four consecutive structures spaced 24 bytes apart, clearing each bit and conditionally calling a subroutine when it was set.
- `store_paired_coordinates_in_node`: Reads a 32-bit value from offset 4 of the structure in a0, adds 200 to it, then writes both the original and incremented values as four 16-bit halves into offsets 2 through 13 of the substructure pointed to by offset 16 of a0 plus 2.
- `frag_movea_addq_move`: Short code fragment that copies the memory at an offset from a0 to a1, then adds 2 to a1, then copies the memory at an offset from a0 to d0, then copies d0 to d1.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_clr_tst_beq_bsr_rts`: Short code fragment that saves registers on the stack, then clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns.
- `advance_frame_counter_and_load_sprite`: Tests a global flag byte; if nonzero it increments a frame counter and when that counter reaches 11 it resets to zero, clears the flag, and decrements another countdown variable.
- `initialize_parallel_word_arrays`: Loops over rows controlled by d7, writing 16-bit values from registers d0-d5 into five separate arrays pointed to by a0-a4 and clearing the last three entries of each group.
- `decode_and_fill_bitplane_data`: Reads bytes from a source buffer pointed to by a0, subtracting 32 from each to index into a lookup table at a fixed address.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `reorganize_nibbles_in_table`: Iterates through a table and rearranges the nibbles within each word based on a bit-shifting pattern.
- `frag_lea_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 2 into d0, then jumps to another point in the code.
- `copy_word_grid_to_screen_buffer`: Calls another routine 16 times to obtain source row pointers spaced by minus 2 bytes, then for each row copies 32 consecutive 16-bit words from the source (advancing by 32 bytes per word) into a screen buffer starting at a fixed address, advancing the destination by 4 bytes per word.
- `initialize_level_display_buffers`: Saves all registers, then copies 16 words from a source table into a destination area at a fixed address, advancing by 4 bytes each time.
- `refresh_display_and_check_flag`: Saves registers d1-d7 and a0-a6, copies 15 words from a source table into a destination buffer at 4-byte stride, then writes three paired word entries with stride 8.
- `frag_move_jsr_moveq_movem_rts`: Short code fragment that copies an address to d0, then calls another routine, then loads 255 into d0, then restores saved registers from the stack, then returns.
- `blit_single_block_with_wait`: Clears a global variable and tests it; if zero it returns immediately, otherwise it configures the blitter with BLTCON0 set to 9F0, full first-word masks, A modulo of 0, D modulo of 0, sets the A pointer from a0 and D pointer from a1, writes the size from d0 into BLTSIZE, then polls DMACONR bit 6 until the blitter is idle before returning.
- `apply_mask_or_pairs_to_bitplane`: Computes a chip-memory destination address from two index arguments, then reads bytes sequentially from a command buffer pointed to by a0.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `advance_match_timer_and_refresh_display`: Subtracts 30 from the low byte of d0, masks it to 8 bits, stores the result at a global word offset a fixed address, calls two routines, then increments a global counter at offset a fixed address and conditionally branches if the counter is between 4 and 47.
- `frag_move_jsr_bpl_bra`: Short code fragment that copies an address to d0, then copies 253 to d1, then calls another routine, then branches if the last result was not negative, then calls another routine, then jumps to another point in the code.
- `initialize_play_scene`: Allocates four chunk buffers from a table of sizes at a fixed address, copies attribute bytes into each, then initializes chip memory layout by clearing 32 words starting at a fixed address and writing display pointer entries for four bitplane regions.
- `initialize_and_checksum_tables`: Calls a setup routine, stores 200 into a global word and clears another global word to zero.
- `update_scroll_camera_position`: Reads a target coordinate pair from a table indexed by a global index, stores them as camera position globals, then computes the horizontal difference to a reference coordinate and calls a library function.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `set_four_bitplane_display_windows`: Reads two global coordinate values, subtracts fixed offsets (8 and 6 for the first pair, 10 and 25 for the second), then calls a window-setup routine four times with dimensions of 16 by 13 or 32 by 19, targeting either a fixed memory region at offset 570 from a base address or two pointer-based addresses loaded from globals.
- `set_two_bitplane_display_windows`: Reads two global coordinate values, subtracts fixed offsets (8 and 6 for the first call, 10 and 25 for the second), then calls a window-setup routine twice with dimensions of 16 by 13 and 32 by 19 respectively, both targeting a fixed memory region based on an address at offset 570 from a base pointer.
- `update_address_table`: Initializes a structure with bit-shifted values and several register-based parameters, then enters a loop that repeatedly updates specific memory offsets with incrementing address values while waiting for a bit in a global variable to clear.
- `set_primary_address_offsets`: Calls a geometry routine, then writes fixed values (2544, 0, 65535, 65535) and computed values into a structure pointed to by a6 at offsets 64 through 102.
- `set_alternate_address_offsets`: Calls a geometry routine, then writes fixed values (2544, 0, 65535, 65535) and computed values into a structure pointed to by a6 at offsets 64 through 102, with d6 stored at offset 102 instead of 100.
- `compute_bitplane_geometry_values`: Loads base addresses into a0 and a6, then computes several derived values from d2 and d3: shifts d2 right by 3 into d7, derives d6 as 40 minus d7 minus 2, computes d5 as half of d7 plus 1 plus d3 shifted left by 6, and computes d4 as d7 times 5 minus 2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr`: Short code fragment that calls another routine.
