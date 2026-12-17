# Game 1620 (rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/01620). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (928816 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 501 of 501 named (0 author symbols), 501 of 501 described (212 by rule, 165 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 632 of 632 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 20480 bytes, 254 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7432 of 7433 instructions identical in start and length, 1 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 22821 |
| code | 44384 |
| data | 416157 |
| padding | 14 |
| unused | 445440 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf:bootblock | 1 | 7 | 1 |
| logged disk load from Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf boot-block load | 1 | 99 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 778 | 46 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3341 | 195 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 182 | 3 |
| Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf bytes 11264-11776 (code never loaded by a reference run) | 1 | 33 | 2 |
| Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf bytes 219136-239104 (code never loaded by a reference run) | 1 | 2993 | 252 |

## Cases handled

- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: custom-format (non-DOS) disk, 888 non-empty blocks: matched against track-loaded segments
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: the boot block reads 3584 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- runtime segment an address: 303 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 213 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 116 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: bytes 11264-11776 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: bytes 219136-239104 look like code no run loaded: recovered position-independently (load address unknown)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: 3 logged loads cover 24064 bytes of the image
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: 54 track-loaded blocks found in recovered runtime segments and classified through them
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 18-18 (bytes 9216-9728) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.38)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 26-27 (bytes 13312-14336) outside the filesystem hold data, not code (opcode density 0.053, entropy 5.56)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 29-29 (bytes 14848-15360) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.89)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 31-31 (bytes 15872-16384) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.76)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.72)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 35-35 (bytes 17920-18432) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.99)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 424-424 (bytes 217088-217600) outside the filesystem hold data, not code (opcode density 0.023, entropy 7.00)
- rick dangerous ii (1990)(micro style)[cr magnum][t +3 magnum]/Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf: blocks 499-883 (bytes 255488-452608) outside the filesystem hold data, not code (opcode density 0.003, entropy 6.77)
- 3 packed track region(s), 201728 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf:bootblock

- `load_and_unpack_boot_block`: Issues a device read request through the exec library for a block of data, then copies a packed block into place.

### logged disk load from Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf boot-block load

- `emit_low_byte_and_shift`: Writes the low byte of a stored longword into an output location, then returns the same longword shifted right by one bit with its top bit set.
- `read_bits_with_refill`: Shifts a bit register right once per pass for a counted number of passes, calling a refill subroutine whenever the register empties.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_state_and_branch_on_variable`: Updates a global variable with a sequence of addresses and calls another routine, then enters a loop that checks a global flag and certain character values, potentially calling other routines or branching back to a global variable or a loop header based on the state of a global variable and other flags.
- `flip_bit_at_offset`: Calculates an address by adding an offset and a scaled index to a pointer, flips a bit at that location using a bitwise XOR with a shifted value, stores a longword into a global variable, and returns.
- `set_zero_and_load_address`: Clears register d0 and loads the address of a global variable into a0, then jumps to another routine.
- `nop_padding`: Padding: one no-op instructions followed by a return to the caller, so calling it has no effect on any register or memory.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (movep.l, bclr.b, bset.b) and then falls through into the code that follows, with no return of its own.
- `call_other_routine`: Calls another routine and returns the resulting registers.
- `update_tile_index_mapping`: Saves registers, loads two words from a table into d1 and d2, sets d3 to a constant, loads a pointer into a1, and calls another routine via a branch with link.
- `advance_blitter_cell_copy`: Divides a position value by eleven to find a cell index and offset, then loops copying runs of cells via blitter calls, advancing the position until the count is exhausted.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `validate_input_with_retry`: Repeatedly calls helper functions to check a flag and decrement a counter, returning early if the flag is clear or the counter expires.
- `iterate_and_validate_object_properties`: Iterates up to eleven times, calculating a memory offset from a base pointer and a multiplier to access a structure, then performs a series of conditional checks involving bit tests, comparisons of values at specific offsets, and calls to other routines to validate state.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `clear_table_entries`: It clears a table by writing zero to successive entries.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `interleave_word_bits`: It reads two consecutive words from a pointer and returns a value formed from their low bits.
- `chain_call_result`: Calls an unnamed routine and passes its 32-bit result as the argument to a second unnamed routine.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `compute_xor_checksum`: It iterates through a sequence of words pointed to by an input pointer, XORing each into an accumulator.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `reset_blitter_state`: Waits for the blitter, then writes constant masks and a control value into the blitter and DMA registers and clears a global variable.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `update_sign_bit_from_neighbour`: Adjusts bit seven of a byte using bit zero of the byte before it: when that bit is clear, it sets bit seven unless bit six is already set, and when it is set, it clears bit seven.
- `bitwise_mix_store_word`: The routine mixes the input word with a transformed mask derived from the low bits of the input, optionally clears the sign bit based on a flag byte before the output pointer, and stores the resulting word through the pointer.
- `set_audio_dma_control`: The routine writes to a global variable, another global variable, a custom chip register, a custom chip register, a global variable, and a global variable.
- `wait_disk_dma_and_check_status`: Loads the custom chip base into a1, calls two subroutines with a delay value, tests the disk status bit and returns 255 or 0 depending on the result.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `set_bit_in_global_flag`: It reads a 16-bit value from a table pointed to by a register, adds a constant, and uses the result to set a specific bit in a global variable.
- `set_flag_and_call_twice`: It stores a constant byte into a global variable, then calls another routine twice in sequence.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `poll_status_with_timeout`: Repeatedly polls a global status byte up to eighty-five times, clearing a word in a table indexed by a value from the caller's stack frame if a specific bit is set, and returns a fixed non-zero value if the loop completes without success.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `wait_until_routine_signals_one`: Calls a routine repeatedly, and between calls busy-waits while the low bit of a global flag remains set, returning zero once the called routine returns one.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then calls another routine, then returns.
- `compare_125a6_with_125a8_and_branch`: Loads the word at 125a6 into d0, compares it with the word at 125a8, and if equal calls the routine at 4674 before returning; otherwise falls through to set d0 to three and call 998c.
- `reset_sound_channels`: Calls several subroutines, stores the value from a global variable into another global variable, and returns.
- `store_constant_via_computed_pointer`: Computes a pointer by subtracting a large constant from the value in d1, adds another offset to it, and stores the 32-bit constant a fixed address at that address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `decompress_data_stream`: Copies bytes from a source buffer to a destination buffer by reading a count from a0, then iteratively reading a length and a value from a table to perform variable-length copies.
- `frag_move_tst_beq_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a fixed memory address, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `update_scroll_and_refresh_display`: Calls a setup routine, clears a global word at offset 562, then conditionally sets it to -1 based on bit 7 of a global flags byte; calls several sub-routines to adjust scroll counters and copy tile data from a table using computed offsets, then tests the flags byte again and updates another global word at offset 62 based on bits 2 and 3.
- `check_flags_adjust_scroll_counters`: Tests bit 3 of a global flag byte; if set it stores -1 into a global word and calls a setup routine, then clears another global word and loads a pointer before calling a tile decompression routine.
- `frag_btst_beq_addq_cmp_ble_subq_bra`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then adds 1 to d2, then adds 3 to d1, then compares d2 with a fixed memory address, then branches if the comparison was less or equal, then subtracts 1 from d2, then subtracts 3 from d1, then jumps to another point in the code.
- `frag_tst_bne_move_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies d2 to a fixed memory address, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_movem_moveq_lea_tst_beq_bsr_rts`: Short code fragment that saves registers on the stack, then loads 12 into d0, then loads 21 into d1, then loads the address of a fixed memory address into a0, then tests a fixed memory address, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `reset_state_and_run_delay_loop`: Loads a pointer to a global table, sets d0 to 15 and d1 to 12, then calls a tile decompression routine followed by two other subroutines.
- `iterate_counter_with_conditional_checks`: Saves registers d0, d1 and d7, then loops one hundred seventy-six times calling a comparison routine and a counter-reset routine each iteration.
- `frag_tst_bne_movem_ori_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then restores saved registers from the stack, then merges 1 into the condition codes, then returns.
- `frag_cmpi_bne_bsr_move_bra`: Short code fragment that compares a fixed memory address with 64, then branches if the last result was not zero, then calls another routine, then compares a fixed memory address with an address, then branches if the last result was not zero, then copies an address to a fixed memory address, then jumps to another point in the code.
- `frag_move_bsr_rts_2`: Short code fragment that copies an address to a fixed memory address, then calls another routine, then returns.
- `adjust_scroll_table_and_blit_tiles`: Saves registers, calls three subroutines to reset display state, then loops over eight rows of thirty bytes each decrementing every byte in a table at a fixed address.
- `compare_coordinates_against_table`: Loads a word from an absolute address into d0 and a long from the next address into d1, then compares them against two fields at offsets 2 and 4 of a structure pointed to by a1 (loaded from an absolute address), branching based on whether the loaded values are greater or less than the table entries.
- `frag_lea_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a1 into a1, then loops back while counting down d2, then returns.
- `process_input_and_update_grid`: Shifts a 30-byte record backward in a table by repeating a copy loop, stores two parameters into the structure pointed to by a1, then reads joystick or keyboard input from a global status byte to adjust column and row indices within bounds of five columns and four rows.
- `frag_move_cmp_beq_addi_bsr_btst_bne_bra`: Short code fragment that copies d5 to the memory at a2, then compares d7 with 9, then branches if the last result was zero, then adds 1 to d7, then calls another routine, then tests bit 7 of a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_btst_beq_cmp_subi_bra`: Short code fragment that copies d2 to d5, then copies d3 to d6, then tests bit 2 of d4, then branches if the last result was zero, then compares d2 with 0, then branches if the last result was zero, then subtracts 1 from d2, then jumps to another point in the code.
- `adjust_counters_from_bit_flags`: Tests bit 3 of d4 and exits if clear.
- `test_flag_shift_and_copy_tiles`: Tests bit 1 of d4 and compares d3 against 4, skipping both checks if either condition fails; otherwise increments d3, doubles d5 and d6 via left shift by 1, adds offsets 14 and 9 respectively, loads a base address into a0, calls another routine, and branches back to an earlier address.
- `validate_header_and_copy_encoded_bytes`: Checks that two consecutive longwords at a global buffer match specific magic values; if they do, sets a global word to 255, then copies 9 bytes from the buffer into the output structure at offset 18 of a1, substituting byte value 14 with space (32) and adding 1 to each byte.
- `redraw_cursor_and_name_buffer`: Converts the grid cursor position d2/d3 and the name-entry index d7 into screen coordinates and calls the draw routine three times to redraw the cursor, the name buffer and the current character.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_handler_from_index_table`: Uses d0 as an index into two chained word-offset tables to look up a handler address from a global jump table, calls that handler if the looked-up value is nonzero, and loops back while a global status word remains zero.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_ori_move_lea_rts`: Short code fragment that merges 124 into the memory at a6, then merges 26 into d0, then copies 0 to the memory at an offset from a2 (5 times in a row), then loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_move_bsr_lea_rts`: Short code fragment that copies the memory at an offset from a0 to d2, then calls another routine, then copies 0 to the memory at a2, then loads the address of the memory at an offset from a0 into a0, then returns.
- `init_object_velocity_and_advance_source`: Reads a word from offset two of a0 into d2, calls the shared setup routine, clears the long at offset twenty-two of a2, copies two words from a0 into a2 offsets ten and twelve, then advances a0 by eight.
- `set_object_pointer_from_offset_table`: Reads a word from offset two of a0 into d2, calls the shared setup routine, adds the word at offset four of a0 to the base at 55400, stores the result at offset thirty of a2, clears the word at offset thirty-four and advances a0 by six.
- `frag_tst_bne_move_lea_bsr_movea_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then loads the address of the memory at an offset from a0 into a0, then returns.
- `draw_tile_block_from_descriptor`: Computes a source tilemap offset by reading a word from a global base address and adding twice the value at offset 2 of the descriptor in a0, then sets up a0 and a1 pointers and calls another routine to perform the actual tile blit.
- `decompress_sprite_data_block`: Saves registers d0-d1 and a0 on the stack, reads two 16-bit values from offsets 2 and 4 of the structure in a0 into d0 and d1, advances a0 by 6 bytes past those header fields, and calls another routine to process the data.
- `frag_lea_move_btst_beq_addq_movea_rts`: Short code fragment that loads the address of the memory at an offset from a3 into a3, then copies a3 to d3, then tests bit 0 of d3, then branches if the last result was zero, then adds 1 to d3, then copies d3 to a0, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `call_bitmask_update`: Saves d0 and d1, loads a word from offset 2 of the structure in a0 into d0, calls another routine, restores d0 and d1, sets a0 to offset 4 of the structure in a0, and returns.
- `frag_move_bsr_lea_adda_rts`: Short code fragment that copies the memory at an offset from a0 to d2, then calls another routine, then loads the address of a fixed memory address into a3, then adds the memory at an offset from a0 to a3, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2 (2 times in a row), then loads the address of the memory at an offset from a0 into a0, then returns.
- `frag_lea_rts_2`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `update_global_pointer`: Adds 4 to a global variable, reads a word from the address in a0, and returns a new address in a0 calculated by adding that word to a constant.
- `frag_movea_rts`: Short code fragment that copies a fixed memory address to a0, then returns.
- `frag_lea_rts_3`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then returns.
- `index_58_byte_record_table`: Multiplies d2 by 88, loads the base address of a record table into a2, adds the product to a2 and returns with a2 pointing at the selected record.
- `initialize_global_values`: Stores two specific longword values into two consecutive global variables.
- `update_global_values`: Swaps two 32-bit values from global variables, performs a bitwise rotation and subtraction on one, and stores the results back into the original global variables.
- `blit_two_screen_regions_with_offset`: Reads a global scroll counter, adds 192 and masks to 8 bits; if the result is not greater than the original counter, it computes two source and destination addresses offset by the counter value and calls another routine twice to copy two screen regions.
- `frag_lea_move_lsl_adda_movea_bsr_movem`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to d1, then shifts d1 left by 5, then adds d1 to a0, then copies a fixed memory address to a1, then loads the address of the memory at an offset from a1 into a1, then copies 192 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_tst_bne_rts_2`: Short code fragment that tests d0, then branches if the last result was not zero, then returns.
- `blit_four_bplcon_height_panels`: Configures the blitter for a word-width transfer with bit 4 set in BLTCON0, then performs four sequential blits of d0-sized chunks, each time waiting for the blitter to finish by polling DMACONR bit 6 and advancing both source and destination pointers by 8192 bytes.
- `deinterleave_tile_bitplanes`: Reads tile indices from an index table at chip RAM address 65400, looks up each tile's five-byte source data in a tile graphics table at chip RAM address 57D00, and deinterleaves the bytes into two destination buffers starting at chip RAM addresses 68144 and 65804 with plane strides of 8192 bytes.
- `copy_tile_data_planes`: Copies tile data from a source table at chip RAM address 57d00 into two destination buffers, writing each of eight bytes per tile to four planar offsets spaced 8192 apart in the first buffer and one byte to the second buffer, with a stride of 40 between rows.
- `draw_two_shifted_sprite_frames`: Saves a0-a2, loads two pointers from globals, offsets each by 324 bytes, calls two drawing routines with a2 advanced by two, then restores registers and returns.
- `blit_four_wide_blocks`: Sets both blit modulo registers to 10, then four times waits for blitter idle and starts a 12303-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_narrow_blocks`: Sets both blit modulo registers to 38, then four times waits for blitter idle and starts a 12289-sized blit advancing source and destination by 8192 bytes each.
- `blit_four_8k_planes_to_screen`: Saves a0/a2, sets blitter control and modulo registers, then four times waits for blitter idle and copies 8192 bytes from chip memory to the screen bitmap, advancing both pointers.
- `draw_tile_block_from_tilemap`: Saves all registers, computes destination bitmap and source tilemap addresses from the descriptor in a0, then for each tile row and column copies 32 bytes of tile graphics into four bitplanes.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `deinterleave_sprite_planes_to_bitmaps`: Loops seven times over 14-byte sprite descriptors, advancing each descriptor by 14 bytes per iteration.
- `frag_lea_dbra_move_movem_rts`: Short code fragment that loads the address of a fixed memory address into a6, then loops back while counting down d0, then copies a6 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `disable_dma_interrupts_and_clear_buffer`: Writes all bits to DMACON and INTENA to disable DMA and interrupts, then zeroes a large block of memory starting at the buffer address before returning.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `initialize_display_registers`: Writes constant values to the bitplane modulo, control, data-fetch and display-window hardware registers to configure the display.
- `frag_move_rts_4`: Short code fragment that copies an address to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_movem_addi_bsr_jsr_move_rte`: Short code fragment that saves registers on the stack, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then restores saved registers from the stack, then copies 32 to a fixed memory address, then returns from the exception.
- `enable_dma_and_interrupts_set_supervisor`: Writes the DMA and interrupt enable masks to the custom chip registers, sets the supervisor bit in the status register and clears all interrupt requests before returning.
- `enable_bitplane_dma_clear_blitter_control`: Enables bitplane DMA via DMACON, sets both blitter first and last word masks to all ones and clears the blitter control registers before returning.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of a fixed memory address into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `copy_16_colors_shifted_to_color_registers`: Saves d0-d1/a1, stores a0 to a global pointer, then copies 16 words from (a0) into COLOR00 registers, each value shifted left by one, and restores registers.
- `fade_palette_up_by_bit_planes`: Copies 16 colors to a buffer, then over 8 passes raises each color's red, green and blue components when above thresholds and writes doubled values to COLOR00.
- `fade_palette_down_by_bit_planes`: Copies 16 colors to a buffer, then over 8 passes lowers each color's red, green and blue components when nonzero and writes doubled values to COLOR00.
- `reset_counter_if_at_end`: Saves d0-d1, loads two counters from absolute memory, and clears the first counter when the second minus one is not greater and the values match.
- `call_reset_when_counter_at_end`: Saves d0, loads the second counter minus one, compares it with the first counter, calls the reset routine when not greater, then restores d0 and returns.
- `toggle_six_playfield_bytes`: Flips bit 7 of six longword-addressed bytes in memory, toggling each byte's high bit, then returns to the caller.
- `frag_movem_movea_move_bmi_bsr_bra`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at a1 (advancing a1) to d0, then branches if the last result was negative, then copies the memory at a1 (advancing a1) to d1, then copies the memory at a1 (advancing a1) to a0, then calls another routine, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `decompress_tile_row_pair`: Computes a destination address in chip RAM at a fixed address from a tile column in d0 and a row index in d1, then reads 32-byte tiles from a compressed source table indexed by bytes fetched sequentially from the buffer pointed to by a0.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `decompress_sprite_planes_to_vram`: Reads a run-length encoded token from the source buffer in a0; if the token is 255 it branches to another routine, otherwise it computes an offset into a compressed data table and copies 32 bytes of pixel data into four bitplane regions of video memory at chip address a fixed address, each plane spaced 8192 bytes apart.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `clear_both_playfield_buffers`: Saves a0, loads the two playfield buffer pointers from fixed memory, calls the clear routine on each, then restores a0 and returns.
- `clear_playfield_buffer_32_rows`: Saves registers, then writes 32 rows of 32 zero bytes starting at a0 using a dbra loop over d7, restoring registers and returning.
- `blit_tile_column_to_two_bitplanes`: Copies a 24-row by 16-word tile from the tile data at offset d0 times 1536 into two destination buffers, writing each word to both the first and second bitplane areas 8192 bytes apart.
- `frag_move_tst_bmi_bra`: Short code fragment that copies a1 to the stack, then tests the memory at an offset from a6, then branches if the last result was negative, then jumps to another point in the code.
- `frag_move_btst_beq_bra`: Short code fragment that copies 0 to the memory at an offset from a6, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `blit_sprite_to_bitplane`: Validates sprite coordinates against bounds (-13 to 200 horizontally, 0 to 287 vertically), adjusts the source pointer and row count for sub-byte horizontal alignment, then blits a multi-planar sprite from the source buffer in a0 into the bitplane destination computed in a1, performing per-word mask-and-OR operations across four bitplanes with optional horizontal bit-shifting based on sub-pixel offset.
- `frag_cmp_ble_move_sub_bra`: Short code fragment that compares d1 with 179, then branches if the comparison was less or equal, then copies 200 to d7, then subtracts d1 from d7, then jumps to another point in the code.
- `compute_bitplane_offset_dispatch`: Computes a destination pointer in a1 by combining d1 scaled by 40 with d0 masked to the upper bits and shifted right by 3, then branches based on that shift value: greater than or equal to 4 goes to one handler, equal to 2 to another, equal to 0 to a third, otherwise falls through to a fourth path.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_bra`: Short code fragment that tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_move_bne_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was not zero, then tests d1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmp_ble_beq_bra`: Short code fragment that compares d0 with 30, then branches if the comparison was less or equal, then compares d0 with 32, then branches if the last result was zero, then compares d0 with 34, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests d1, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_move_bra_3`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_bra_2`: Short code fragment that tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_move_bra_4`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_bra_3`: Short code fragment that tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `or_combine_words_into_bitmaps`: Loops d7 times, ORing four consecutive 32-bit source words from a0 into d2 and, if the result is nonzero, ORing that combined value as a longword into four destination planes at offsets 0, 8192, 16384, and 24576 from a1.
- `mask_then_or_words_into_bitmaps`: Loops d7 times, loading four source words from a0 into d3-d6 and ORing them; if nonzero, computes the bitwise NOT of the combined value to form a clear mask, ANDs it with each of four destination planes (offsets 0, 8192, 16384, 24576), then ORs each individual source word into its corresponding plane.
- `or_low_words_into_bitmaps`: Loops d7 times, ORing four consecutive 32-bit source words from a0 into d2 and, if nonzero, ORing the low 16 bits of that result as a word into four destination planes at offsets 2, 8194, 16386, and 24578 from a1.
- `mask_then_or_low_words_bitmaps`: Loops d7 times, loading four source words into d3-d6 via movem and ORing their low 16 bits; if nonzero, computes the 16-bit NOT of the combined value as a clear mask, ANDs it with each of four destination planes (offsets 2, 8194, 16386, 24578), then ORs each source word's low half into its corresponding plane.
- `or_high_words_into_bitmaps`: Loops d7 times, ORing four consecutive 32-bit source words from a0 into d2 and, if nonzero, swaps d2 to extract the high 16 bits, then ORs that word value into four destination planes at offsets 0, 8192, 16384, and 24576 from a1.
- `mask_then_or_high_words_bitmaps`: Loops d7 times, loading four source words into d3-d6 via movem, swapping each to extract the high 16 bits, and ORing them; if nonzero, computes the 16-bit NOT of the combined value as a clear mask, ANDs it with each of four destination planes (offsets 0, 8194, 16384, 24578), then ORs each swapped source word into its corresponding plane.
- `split_shift_or_into_bitmaps`: Computes two shift amounts from d1: a right-shift count in d0 and a left-shift count as (d1 XOR 15) plus 1.
- `split_shift_mask_or_bitmaps`: Computes right and left shift amounts from d1 as in routine R7.
- `frag_lea_dbra_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then jumps to another point in the code.
- `shift_left_or_into_bitmaps`: Computes a left-shift amount as (d1 XOR 15) plus 1, then loops d7 times ORing four source words from a0; if nonzero, shifts the combined value left by that amount and ORs the result as a longword into four destination planes at offsets 2, 8194, 16386, and 24578 from a2.
- `shift_left_mask_or_bitmaps`: Computes a left-shift amount as (d1 XOR 15) plus 1, then loops d7 times loading four source words via movem and ORing them; if nonzero, shifts the combined value left to form a clear mask (NOT), then for each of four source words shifts left by the same amount, ANDs with the mask, and ORs the shifted word into destination planes at offsets 2, 8194, 16386, and 24578 from a2.
- `frag_lea_dbra_bra_2`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a2 into a2, then loops back while counting down d7, then jumps to another point in the code.
- `or_shifted_words_into_planes`: Loops over rows counted by a counter in d7, ORing four source longs from a0 into one word, skipping zero results.
- `mask_or_shifted_words_planes`: Loops over rows counted by d7, loading four source longs via movem into d3-d6 and ORing them.
- `frag_lea_dbra_bra_3`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d7, then jumps to another point in the code.
- `or_shifted_longs_into_planes`: Loops over rows counted by d7, ORing four source longs from a0 into d4 and skipping zero results.
- `mask_or_shifted_longs_planes`: Loops over rows counted by d7, loading four source longs via movem into d3-d6 and ORing them.
- `frag_lea_dbra_bra_4`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then jumps to another point in the code.
- `or_swapped_shifted_words_planes`: Loops over rows counted by d7, ORing four source longs from a0 into d3 and skipping zero results.
- `mask_or_swapped_shifted_words`: Loops over rows counted by d7, loading four source longs via movem into d3-d6 and ORing them.
- `frag_lea_dbra_bra_5`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_tst_bmi_bra_2`: Short code fragment that copies a1 to the stack, then tests the memory at an offset from a6, then branches if the last result was negative, then jumps to another point in the code.
- `frag_move_btst_beq_bra_2`: Short code fragment that copies 0 to the memory at an offset from a6, then tests bit 7 of a fixed memory address, then branches if the last result was zero, then jumps to another point in the code.
- `validate_and_compute_sprite_tile_blit`: Validates that the vertical position (d1, adjusted by a global offset masked to 0–7) falls within -13 to 200 and the horizontal position (d0) is in 0–287, then computes source and destination pointers for a sprite blit into a tilemap buffer at a fixed address.
- `frag_cmp_ble_move_sub_bra_2`: Short code fragment that compares d1 with 179, then branches if the comparison was less or equal, then copies 200 to d7, then subtracts d1 from d7, then jumps to another point in the code.
- `compute_tile_bitmask_coordinates`: Computes a bitmask value by combining an offset with a base, stores it as a byte into a global variable, then derives source and destination pointer offsets by scaling two input values (multiplying by 40 via shifts) and adding them to registers a1 and a5 respectively.
- `frag_tst_beq_move_bra_5`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_bra_4`: Short code fragment that tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_move_bne_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was not zero, then tests d1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_cmp_ble_beq_bra_2`: Short code fragment that compares d0 with 30, then branches if the comparison was less or equal, then compares d0 with 32, then branches if the last result was zero, then compares d0 with 34, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_move_bra_6`: Short code fragment that tests d1, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_move_bra_7`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_bra_5`: Short code fragment that tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_move_bra_8`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 0 to the memory at an offset from a6, then tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `frag_tst_beq_bra_6`: Short code fragment that tests d1, then branches if the last result was zero, then jumps to another point in the code.
- `or_masked_words_into_bitmaps`: Loops over d7 iterations, ORing four 32-bit source words from a0 into d2 and skipping if zero.
- `replace_masked_words_in_bitmaps`: Loops over d7 iterations, loading four 32-bit source words into d3-d6 from a0 and ANDing each with a 32-bit mask at a5.
- `or_masked_halfwords_into_bitmaps`: Advances a1 and a5 by 2 bytes, then loops over d7 iterations ORing four 32-bit source words from a0 into d2.
- `replace_masked_halfwords_in_bitmaps`: Advances a1 and a5 by 2 bytes, then loops over d7 iterations loading four 32-bit source words into d3-d6 from a0.
- `or_swapped_high_words_into_bitmaps`: Loops over d7 iterations ORing four 32-bit source words from a0 into d2, then swaps d2 to use the upper 16 bits.
- `replace_swapped_high_words_in_bitmaps`: Loops over d7 iterations loading four 32-bit source words into d3-d6 from a0, swapping each to extract the upper 16 bits.
- `or_split_shifted_words_into_bitmaps`: Computes two shift amounts from d1 (right shift in d0, left shift as complement plus one), then loops over d7 iterations ORing four source words from a0 into d2.
- `frag_lea_addi_bne_dbra_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a5, then adds 1 to a fixed memory address, then branches if the last result was not zero, then loads the address of the memory at an offset from a5 into a5, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then jumps to another point in the code.
- `advance_pointers_and_loop_rows`: Advances a0 by 16 bytes and a5 by 40 bytes, increments a global byte at a fixed address, wraps a5 back by subtracting 10240 when that byte overflows to zero, advances a1 by 40 bytes, then decrements d7 and loops back if not done.
- `apply_bitmask_to_bitplanes`: For each of d7 iterations, reads four 32-bit source words from a0 and ORs them; if all are zero it skips to the next iteration.
- `or_left_shifted_words_into_bitmaps`: Advances a1 and a5 by 2 bytes and computes a left shift amount from d1 (complement plus one), then loops over d7 iterations ORing four source words from a0 into d3.
- `blit_masked_longs_to_bitplanes`: Loops over rows counted by d7, reading four source longs from a0 and ORing them; if nonzero, shifts the combined value left by a computed amount in d1, ANDs with a mask word from a5 to produce an inverted mask, then AND-OR-blits each of four source longs into four bitplane destinations at offsets 0, 8192, 16384, and 24576 from a2; advances pointers by 40 bytes per row and wraps a5 when a global counter overflows.
- `advance_pointer_and_increment_counter`: Advances the pointer in a0 by 16 bytes and the pointer in a5 by 40 bytes, then increments a global byte at a fixed address.
- `or_shifted_halfwords_into_bitmaps`: Advances a1 and a5 by 4 bytes and computes a left shift amount from d1 (complement plus one), then loops over d7 iterations ORing four source words from a0 into d4.
- `apply_bitmask_to_sprite_planes`: Loops over sprite entries, reading four 32-bit words from a source table and OR-ing them to check for non-zero data.
- `advance_pointer_and_increment_counter_2`: Advances the pointer in a5 by 40 bytes, increments a global byte at a fixed address, and wraps the a5 pointer back by subtracting 10240 when that byte becomes zero.
- `or_right_shifted_words_into_bitmaps`: Loops over d7 iterations ORing four source words from a0 into d4, then right-shifts d4 by the count in d1.
- `blit_masked_longs_right_shift`: Loops over rows counted by d7, reading four source longs from a0 and ORing them; if nonzero, shifts the combined value right by an amount in d1, ANDs with a mask long from a5 to produce an inverted mask, then AND-OR-blits each of four source longs into four bitplane destinations at offsets 0, 8192, 16384, and 24576 from a1; advances pointers by 40 bytes per row and wraps a5 when a global counter overflows.
- `advance_pointers_and_decrement_loop`: Advances the pointer in a5 by 40 bytes and increments a global byte at a fixed address, wrapping a5 back by subtracting 10240 when that byte becomes zero.
- `merge_shifted_words_into_bitmaps`: Loops over the count in d7, OR-ing four 32-bit words from the table pointed to by a0 into d3 and testing if the result is zero.
- `apply_bitmask_to_planes`: For each of d7 iterations, reads four 32-bit words from a0 and ORs them; if nonzero, computes a mask from the word at a5 shifted by d1 bits, then ANDs and ORs that mask into four 16-bit plane buffers at offsets 0, 8192, 16384, and 24576 from a1.
- `advance_struct_pointers_loop`: Advances pointers in a5, a0, and a1 by 40 bytes each, increments a global counter at offset 25 in a global variable, restores the stack pointer when the counter reaches zero, then loops back using d7 as the iteration count.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `set_cia_interrupt_and_vector`: Stores the long immediate value at absolute address 104, then writes 127 and 137 to the CIA interrupt control register to acknowledge and enable interrupts, and returns.
- `handle_keyboard_interrupt`: Saves d0, reads the CIA keyboard serial register, and if bit 3 is set, rotates and inverts the byte before storing it in a keymap entry, then updates certain registers and returns from exception; otherwise it returns immediately.
- `process_input_state`: Clears a word in a global variable, reads a byte from a global variable, and evaluates bits within hardware input registers to calculate and store new values into a routine address and a global byte.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `select_and_register_sound_slot`: Saves all registers, indexes a table at 1c2f0 by d0, and either starts a pending sound via d1 or picks the least-used of four sound slots and records d0 there before calling the sound start routine.
- `update_sound_state_and_dispatch`: Saves all registers, calls a sound tick routine, then checks three global flags: if the first flag is zero it returns; if the second flag is nonzero it skips to cleanup; if the third flag is nonzero it loads a word from a global variable into d0, sets d1 to 1, and calls a sound-slot registration routine.
- `reset_sound_channels_and_counters`: Saves all registers, clears four channel bytes at offsets 22, 90, 158 and 226 from a base table, calls a sound reset routine, then zeroes several word counters and restores registers.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_clr_bra`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then jumps to another point in the code.
- `configure_audio_channel_from_descriptor`: Looks up an audio descriptor table entry using d0 and selects one of four channel configurations using d1 masked to two bits, then loads parameters from the descriptor including period, volume, and length values.
- `init_four_player_sprite_slots`: Saves d0, calls a setup routine, writes CIAA and custom chip registers, then fills four sprite slot structures with frame pointers, flags and zeroed fields before returning.
- `tick_sound_timer_and_dispatch_channels`: Calls the sound tick, decrements a countdown byte and reloads it with six, then checks four channel activity bytes and dispatches each active channel to the channel update routine.
- `process_music_channel_script`: Processes one frame of a music channel by first calling two helper subroutines, then dispatching script command bytes from the stream (setting tempo, writing global variables, patching table entries, or loading a new script pointer via a jump table).
- `process_sprite_command_data`: Reads a byte from a buffer and updates a structure at a4 by either setting a pointer from a table, setting a flag, or modifying specific byte fields based on the value.
- `frag_bne_move_bpl_andi_bclr_rts`: Short code fragment that branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then branches if the last result was not negative, then masks d0 with 63, then branches if the last result was not zero, then clears bit 7 of the memory at an offset from a4, then returns.
- `advance_sprite_frame_counter`: Tests bit 6 of a status byte at offset 64 in the structure pointed to by a4 and exits if set.
- `check_sprite_flag_and_set_timer`: Loads a table base address via PC-relative lea, reads byte at offset 64 of the structure in a4, shifts it left by 3 and masks to 8 bits to index into the table, then tests the byte at that indexed position.
- `clear_sprite_flags_and_advance_pointer`: The routine clears a bit in a byte at an offset from a pointer, writes two bytes derived from a byte register and a byte pointed to by a pointer, advances that pointer by one and stores it back, then returns twice the value of a signed byte at another offset from the pointer.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `start_sound_channel_playback`: When the counters at offsets 48 and 51 of a4 are active, decrements the reload counter at offset 50, then programs a custom chip audio channel via a6, sets the sample pointer, period, volume and DMA length from the sound descriptor at a0, and installs the playback interrupt routine.
- `reset_audio_and_dma_registers`: Writes constant values to several audio-related registers and clears several other memory-mapped registers and values in a table.
- `update_audio_channels_from_tables`: Calls another routine once, then loads the custom chip base address into a6.
- `update_sound_slot_playback`: Checks a sound slot's active flag, decrements its counter, calls a helper and a slot callback, then sets period and volume in the audio hardware or clears the slot.
- `frag_tst_bpl_cmpi_bgt_lea_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not negative, then compares the memory at an offset from a3 with 1, then branches if the comparison was greater, then loads the address of a location in the code into a0, then copies a0 to the memory at an offset from a3, then returns.
- `stop_audio_channel_playback`: Reads a word from the address in a3, ORs it with 32768, and writes the result to hardware register at offset 150 of the audio base in a6.
- `frag_move_add_rts`: Short code fragment that copies 32768 to the memory at an offset from a3, then copies the memory at an offset from a2 to d0, then adds d0 to the memory at an offset from a3, then returns.
- `check_audio_channel_state`: Tests the signed word at offset 6 from a3 and branches forward if non-negative; otherwise compares the word at offset 14 with 1 and branches forward if not equal.
- `frag_subq_beq_move_ori_rts`: Short code fragment that subtracts 1 from the memory at an offset from a3, then branches if the last result was zero, then copies the memory at a3 to d0, then merges 32768 into d0, then copies d0 to the memory at an offset from a6, then returns.
- `frag_not_move_ori_rts`: Short code fragment that inverts the memory at an offset from a3, then copies the memory at an offset from a3 to d0, then copies d0 to the memory at an offset from a6, then merges 32768 into d0, then copies d0 to the memory at an offset from a6, then returns.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_global_frame_counters`: Reads a word from an absolute address, and if nonzero decrements a second word at the next-higher address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_main_game_loop`: A high-level dispatcher that executes a sequence of subroutines and conditional checks, managing a state machine or game loop.
- `run_copper_input_loop`: Opens graphics.library, saves DMA and interrupt enable registers, disables all DMA and interrupts, installs a copper list at chip RAM address a fixed address after clearing it and mapping character data into the list via map_characters_to_table, then enters an infinite loop that waits for vertical blank on each frame.
- `map_characters_to_table`: Iterates through a source buffer, calculates a destination offset or index based on the value of the current byte, and copies a fixed number of bytes from a table to a destination buffer.

### Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf bytes 11264-11776 (code never loaded by a reference run)

- `modify_display_settings`: Modifies the display controller and interrupt enable registers twice.
- `modify_display_and_interrupt_settings`: This routine modifies the display controller and interrupt enable registers.

### Rick Dangerous II (1990)(Micro Style)[cr Magnum][t +3 Magnum].adf bytes 219136-239104 (code never loaded by a reference run)

- `frag_moveq_lea_rts`: Short code fragment that loads 0 into d0, then loads the address of a fixed memory address into a0, then returns.
- `reset_game_state_variables`: Clears many word variables in memory to zero, sets a few flags to one and one to 256, then zeroes four entries spaced 88 bytes apart in a table pointed to by a6.
- `copy_state_words_to_buffer`: Copies eight word values from game state variables into consecutive words starting at the buffer at 2FD0, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then copies a fixed memory address to d1, then copies a fixed memory address to d2, then copies a fixed memory address to d3, then copies a fixed memory address to d4, then copies a fixed memory address to d5, then copies a fixed memory address to d6, then copies a fixed memory address to d7, then returns.
- `reset_scroll_state_and_clamp_offset_2`: Clears seven consecutive 16-bit global words starting at a fixed address to zero, then reads a scroll position from a global word, adds 128, and clamps it to a maximum of 2048.
- `check_flags_and_adjust_scroll_offset`: Calls a subroutine, reads a global status byte, and branches if bit 5 is set or falls through if bit 6 is clear.
- `frag_bsr_move_btst_beq_bra`: Short code fragment that calls another routine, then copies a fixed memory address to d7, then tests bit 5 of d7, then branches if the last result was zero, then jumps to another point in the code.
- `frag_andi_beq_move_bra`: Short code fragment that masks d7 with 6, then branches if the last result was zero, then copies a fixed memory address to d7, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies a fixed memory address to d7, then copies 256 to d6, then jumps to another point in the code.
- `check_low_frame_and_set_flag_2`: Tests bit 2 of d7 (branching out if set), then bit 1 of d7 (jumping to a shared exit if clear), then checks the sign of a global word at offset a fixed address and whether a global word at offset a fixed address is nonzero.
- `check_low_frame_and_set_flag`: Tests bit 4 of d7, two global word flags at offsets 4022 and 4024, and bits 7 and 1 of d0 as guard conditions; if all pass and the low five bits of a global word at offset 2810 are less than 10, it sets bit 2 in the high byte of that word and stores 1 into the flag at offset 4024, then branches to another routine.
- `init_scroll_and_check_mode`: Clears two global flags, computes an aligned value into d1, stores zero to a global word, then sets d6 to 256 as a default.
- `frag_move_bra_2`: Short code fragment that copies 256 to a fixed memory address, then copies 64000 to d6, then jumps to another point in the code.
- `frag_move_btst_beq_cmpi_bne_bra`: Short code fragment that copies d6 to a fixed memory address, then copies 64000 to d6, then tests bit 0 of d7, then branches if the last result was zero, then compares a fixed memory address with 1, then branches if the last result was not zero, then copies 65024 to d6, then jumps to another point in the code.
- `frag_cmpi_bne_movem_moveq_jsr_move_bra`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was not zero, then saves registers on the stack, then loads 26 into d0, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then copies 63361 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `check_bit7_set_scroll_flag`: Tests bit 7 of d0 and branches if set, then tests bit 0 of d0 and branches if clear; otherwise stores d6 into a global word variable, tests bits 4 and 3 of d7, and if either is set writes the value one into another global word before branching onward.
- `frag_btst_beq_move_bra`: Short code fragment that tests bit 1 of d0, then branches if the last result was zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `process_input_bitmask`: Tests bits 0 through 2 of d0 as an input bitmask, branching to separate handlers for each set bit; if bit 2 is clear it branches to a local routine.
- `clear_scroll_state_and_call_handler`: Tests bit 3 of d0 and branches if clear; otherwise stores zero into one global word, ten into another global word, copies d0 as a byte into a third global byte, then calls another routine with arguments two and zero before branching to a later address.
- `process_input_and_scroll_direction`: Swaps and stores d1 into a global variable, then reads several global flags and input bits from d0 and d7 to set scroll-direction state variables.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `set_scroll_speed_from_direction`: Tests bit 3 of d0 and branches if clear.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_moveq_btst_bne_move_bra`: Short code fragment that loads 0 into d6, then tests bit 0 of d7, then branches if the last result was not zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_move_bra`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was zero, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `compute_scroll_offset_with_bounds`: Sets a global flag to 1, computes a scroll delta from two global variables (defaulting to 2 or -2 based on a third global), adds that delta to a horizontal position value, and clamps the result to zero if negative.
- `clamp_and_initialize_scroll_state`: Clamps d2 to a maximum of 232, then stores that value along with several sentinel values (2, 65535) into global scroll-related variables.
- `check_flags_align_scroll_position`: Calls another routine, reads a global flags byte into d7, branches away if bit 5 is set or falls through if bit 1 is clear.
- `frag_addi_andi_subi_move_bra`: Short code fragment that adds 3 to d2, then masks d2 with 248, then subtracts 4 from d2, then copies d2 to a fixed memory address, then jumps to another point in the code.
- `reset_timer_and_dispatch_event`: Stores the value of d2 into a global word at a fixed address.
- `check_direction_change_sprite`: Tests whether two global direction or facing variables have changed; if so, increments a modulo-4 counter and every fourth change calls another routine with arguments 49 and 0, then writes sprite frame values 26 or 27 to a global variable depending on whether bit 2 of the XOR of the two direction variables is set.
- `frag_tst_bne_move_beq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies 8 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies 6 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_move_addi_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to a fixed memory address (2 times in a row), then adds 8 to a fixed memory address, then copies 23 to a fixed memory address, then jumps to another point in the code.
- `frag_move_addi_bra`: Short code fragment that copies a fixed memory address to a fixed memory address, then adds 24 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then adds 8 to a fixed memory address, then copies 10 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_move_bra_9`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 9 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_move_bra_10`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 0 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies 11 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_beq_move_bne_lea_moveq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 6 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads 3 into d1, then loads 40 into d2, then jumps to another point in the code.
- `frag_tst_beq_move_bra_11`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `selects_event_source_and_resets_flag`: Loads a table pointer into a0 and sets d2 to 32 or 40 depending on whether a global word at offset 65782 is zero, writing that same word to zero in both paths.
- `update_timer_with_direction_offset`: Selects an offset value in d1: starts at 1, changes to 4 if a global word is nonzero, or to 2 if another global word is nonzero.
- `dispatch_event_by_type_code`: Compares the event type in d1 against values 2, 5, and 7, branching to a shared exit for those cases.
- `frag_bclr_moveq_move_btst_beq_bra`: Short code fragment that clears bit 0 of a fixed memory address, then loads 0 into d1, then copies a fixed memory address to d1, then loads 0 into d6, then tests bit 0 of d0, then branches if the last result was zero, then copies 65534 to d6, then jumps to another point in the code.
- `frag_btst_beq_moveq_move_add_bsr_bra`: Short code fragment that tests bit 1 of d0, then branches if the last result was zero, then loads 2 into d6, then copies d6 to a fixed memory address, then adds d6 to d1, then copies d6 to a fixed memory address, then copies d1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `initialize_state_and_call_service`: Stores 1 into a global variable at offset a fixed address, tests a second global at offset a fixed address and branches if nonzero, then tests a third global at offset a fixed address and branches if nonzero.
- `frag_tst_beq_btst_cmpi_bne_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests bit 0 of d7, then branches if the last result was zero, then compares a fixed memory address with 2, then branches if the last result was not zero, then copies 1 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `initialize_entity_state_block`: Sets a global flag to 1, then checks two conditions: if a countdown counter is nonzero and an active flag is clear, it sets that flag, decrements the counter, stores -1 into another variable, and initializes a block of entity state fields including position coordinates (with one offset by 5), velocity set to 256, a pointer to a table at address a fixed address, and direction flags.
- `frag_btst_beq_move_movem_moveq_jsr_bra`: Short code fragment that tests bit 3 of d0, then branches if the last result was zero, then copies 0 to a fixed memory address, then copies 512 to a fixed memory address, then saves registers on the stack, then loads 50 into d0, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_sub_rts`: Short code fragment that copies a fixed memory address to d0, then subtracts a fixed memory address from d0, then copies d0 to a fixed memory address, then returns.
- `reset_entity_state_and_scroll_position`: Calls a routine via jsr with d0 equal to 10 and d1 equal to 0, then clears several global words to zero or -1.
- `initialize_four_entity_slots`: Shifts d1 left by 2, adds 149, then loops 4 times over a table of entities starting at offset a fixed address with stride 88 bytes.
- `reset_scroll_state_and_clamp_offset`: Clears seven consecutive 16-bit global words starting at offset a fixed address to zero, then reads a scroll position from a global word, adds 64, and caps it at 1024.
- `clamp_scroll_offset_and_check_entity`: Clamps an incoming scroll offset (d1) by adding 128 if bit 1 of d0 is set, capping it at 1024, then stores the result into two global words and computes a pixel-level scroll position by shifting left 8 bits and adding to a base address.
- `initialize_scroll_state_and_direction`: Clears a 32-bit global variable at offset a fixed address and a word at offset a fixed address, then tests bit 2 of d0 to set a scroll delta in d6 to either -4 or 0; when the bit is set it also stores 1 into a global word at offset a fixed address before falling through to a shared scroll-offset clamping routine.
- `clamp_scroll_offset_with_direction`: Tests bit 3 of d0; if set, loads 4 into d6 as a delta, clears a global word at offset a fixed address, reads a global word from offset a fixed address into d2 and adds the delta.
- `frag_cmp_blt_move_bra`: Short code fragment that compares d2 with 232, then branches if the comparison was less, then copies 232 to d2, then copies 2 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 65535 to a fixed memory address, then copies d2 to a fixed memory address, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_btst_bne_move_rts`: Short code fragment that tests bit 7 of d0, then branches if the last result was not zero, then copies 0 to a fixed memory address, then returns.
- `frag_move_tst_bne_beq_rts`: Short code fragment that copies 1 to a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_movem_moveq_jsr_move_rts`: Short code fragment that saves registers on the stack, then loads 48 into d0, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then copies 1 to a fixed memory address, then returns.
- `reset_level_state_variables`: Calls a routine with function number 16, then resets multiple global variables: sets one to 1, decrements another by 1, stores -1 in a third, copies and adds 7 to a fourth.
- `frag_move_tst_beq_rts_2`: Short code fragment that copies 65528 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then copies 65535 to a fixed memory address, then copies 30 to a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then copies 147 to a fixed memory address, then returns.
- `update_scroll_position_with_bounds_check`: Reads a signed delta from a global variable at offset a fixed address and exits if negative, otherwise computes a new horizontal coordinate by adding 20 to the value at offset a fixed address and stores it at offset a fixed address.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_cmpi_bge_rts`: Short code fragment that copies 0 to a fixed memory address (2 times in a row), then compares a fixed memory address with 1, then branches if the comparison was greater or equal, then returns.
- `update_scroll_offset_and_refresh_view`: Reads a global scroll offset word, adds 128 to it, clamps it to a maximum of 2048, then computes a pixel position by shifting left 8 bits and adding a base address from another global.
- `frag_btst_bne_swap_move_bra`: Short code fragment that tests bit 2 of d7, then branches if the last result was not zero, then tests bit 1 of d7, then branches if the last result was not zero, then swaps the halves of d1, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_tst_bpl_ori_addq_swap_move_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was not negative, then merges 7 into d1, then adds 1 to d1, then swaps the halves of d1, then copies 0 to d1, then swaps the halves of d1, then jumps to another point in the code.
- `compute_scroll_offset_from_direction`: Masks the direction value in d1 (subtracting one, then AND with 248) and stores it as a long into a global variable at offset 91830.
- `frag_cmpi_bne_move_bra_3`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was not zero, then copies 63361 to d6, then jumps to another point in the code.
- `adjust_scroll_offset_by_direction`: Initializes a scroll offset to 256, stores it to a global variable, then reloads the offset from another global.
- `clamp_scroll_offset_and_call_tile_scan`: Adds a delta in d5 to a scroll offset in d6, clamps it to zero if negative, then computes a pixel address by combining the offset with a base pointer and a global multiplier shifted left by eight.
- `clamp_value_and_call_tile_scan`: Clamps the signed word in d2 to zero if negative, stores zero into a global variable at offset a fixed address and the clamped value into globals at offsets a fixed address and a fixed address, then calls another routine.
- `frag_subi_andi_swap_move_btst_bne_rts`: Short code fragment that subtracts 1 from d2, then masks d2 with 248, then swaps the halves of d2, then copies d2 to a fixed memory address, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `initialize_entity_and_check_bounds`: Calls a routine with function number 19, then initializes several global variables including storing 0, 2, 0 and the constant 77940.
- `frag_tst_bne_move_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0, then returns.
- `read_next_byte_from_stream`: Loads a pointer from a global address into a0, then tests a byte at offset 4 of that address.
- `frag_move_movea_rts`: Short code fragment that copies 65535 to a fixed memory address, then copies the top of the stack to a0, then returns.
- `frag_tst_bne_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_rts_6`: Short code fragment that copies 0 to a fixed memory address, then copies an address to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `clear_flag_in_linked_list`: Uses d0 as an index multiplied by 8 to offset into a table at a fixed address, then reads a word at offset 6 of that entry to get a secondary offset.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_movea_cmpa_bne_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then compares a0 with 0, then branches if the last result was not zero, then jumps to another point in the code.
- `traverse_list_with_index_bound`: Reads a byte from the address in a0; if zero it exits.
- `frag_move_movem_rts`: Short code fragment that copies a0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_tst_beq_bne_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `iterate_sprite_list_checking_visibility`: Saves registers d0-d1, d7, a0, and a6, then loads a pointer from a global variable at offset a fixed address and exits if null.
- `check_bit_and_range_bounds`: Tests bit 7 of the byte at offset 2 in a0 and branches if clear.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_movea_bsr_bcc_bra`: Short code fragment that copies 0 to a6, then calls another routine, then branches if the carry flag is clear, then jumps to another point in the code.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_moveq_cmp_bne_bsr_bra`: Short code fragment that copies d0 to the stack, then loads 0 into d0, then copies the memory at a0 to d0, then compares d0 with 120, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmp_bne_bsr_bra`: Short code fragment that compares d0 with 124, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_cmp_blt_bgt_bsr_bra`: Short code fragment that compares d0 with 1, then branches if the comparison was less, then compares d0 with 116, then branches if the comparison was greater, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies the top of the stack to d0, then returns.
- `initialize_object_from_map_entry`: Calls a lookup routine that returns a map entry pointer in a0; if the carry flag is clear it jumps ahead, otherwise it stores the entry pointer at offset 42 of the structure in a6 and branches on bits 2-5 of byte 3 to handle special object types or look up a graphic descriptor from a table at a fixed address indexed by the low 7 bits of byte 0.
- `frag_move_bra_3`: Short code fragment that copies 0 to the memory at an offset from a6, then copies 39 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 0 to the memory at an offset from a6, then copies 40 to the memory at an offset from a6, then jumps to another point in the code.
- `initialize_structure_fields_conditionally`: Stores constant a fixed address into the long at offset 30 of a6, then checks a global word for value 4.
- `init_projectile_entity_from_type_byte`: Calls a collision check, then uses the low bits of the byte at a0 to select a type table entry, storing animation, position, velocity and flags into a6 and marking a0.
- `frag_move_lea_moveq_bra`: Short code fragment that copies d0 to the stack, then loads the address of a fixed memory address into a6, then loads 5 into d0, then jumps to another point in the code.
- `check_sign_of_global_entries`: Loads a base address into a6, sets d0 to 3 as a loop counter, then tests a word at that address.
- `frag_move_ori_rts`: Short code fragment that copies the top of the stack to d0, then merges 1 into the condition codes, then returns.
- `validate_coordinate_ranges`: Reads a word at offset 6 of the structure in a6 into d0; if negative or greater than or equal to 128 it branches away.
- `frag_move_ori_rts_2`: Short code fragment that copies the top of the stack to d0, then merges 1 into the condition codes, then returns.
- `init_two_sprite_block_arrays`: Saves d7 and a6, then calls a per-block setup routine four times over one array and six times over a second array, stepping 88 bytes each time, before restoring registers.
- `clear_channel_flag_and_clear_bit7`: If the word at a6 is nonzero, zeroes it, loads the pointer at offset 42 into a0, and if non-null clears bit 7 of the byte it points to.
- `clear_channel_flag_unless_bit6_set`: If the word at a6 is nonzero, zeroes it, loads the pointer at offset 42 into a0, and clears bit 7 of its byte only when bit 6 of byte 3 is clear.
- `process_entity_activation_flags_2`: Reads bits 0-1 at offset 3 of the entity structure in a0 to determine a count, then iterates that many linked child entities (each starting at offset 4 from the parent).
- `process_entity_activation_flags`: Iterates over a count of 4-byte entity structures pointed to by a1, testing individual activation flag bits (2 through 5) at offset 3 of each entity and calling boundary-check subroutines against two tables of 44-byte entries when those flags are set.
- `check_entity_activation_flag`: Tests bit 7 of the flags byte at offset 3 of the entity structure pointed to by a1; if set, branches elsewhere.
- `frag_tst_beq_andi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then masks the condition codes with 254, then returns.
- `test_rectangle_overlap_with_margins`: Saves d0, d1 and d7, then loads a global into d7 and adds 20; compares d0 against it and branches if d0 is greater or equal.
- `frag_subi_add_cmp_blt_movem_ori_rts`: Short code fragment that subtracts 16 from d7, then adds d3 to d1, then compares d1 with d7, then branches if the comparison was less, then restores saved registers from the stack, then merges 1 into the condition codes, then returns.
- `frag_movem_andi_rts`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `frag_movem_tst_beq_move_bsr_bcc_ori_rts`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d6, then copies a fixed memory address to d7, then calls another routine, then branches if the carry flag is clear, then restores saved registers from the stack, then merges 1 into the condition codes, then returns.
- `frag_movem_andi_rts_2`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `check_two_coordinate_bounds`: Saves d6 and d7, tests a global word at offset a fixed address and another at a fixed address for zero, exiting early if either is zero.
- `frag_movem_andi_rts_3`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `check_single_coordinate_bounds`: Saves d6 and d7, tests a global word at offset a fixed address for zero and exits early if it is.
- `frag_movem_andi_rts_4`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `check_coordinate_bounds_against_extents`: Saves d6 and d7, subtracts d0 from d6 and branches if the result is negative or if it exceeds d2.
- `frag_movem_andi_rts_5`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `frag_tst_beq_andi_rts_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was zero, then masks the condition codes with 254, then returns.
- `test_bounds_from_structure_fields`: Saves d0, d1 and d7, then reads a word at offset 2 of the structure in a2 into d7 and adds 20.
- `frag_movem_andi_rts_6`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `check_bounds_against_structure`: Tests whether a coordinate pair in d0 and d1 lies within a rectangular region defined by base offsets at 2 and 6 of the structure in a2 plus size values at offsets 38 and 40, branching to another routine if any boundary check fails; otherwise it restores registers and sets the extend flag in the condition code register before returning.
- `frag_movem_andi_rts_7`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `frag_tst_beq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_moveq_tst_beq_move_bsr_dbra_rt`: Short code fragment that loads the address of a fixed memory address into a6, then loads 5 into d7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies d7 to the stack, then calls another routine, then copies the top of the stack to d7, then loads the address of the memory at an offset from a6 into a6, then loops back while counting down d7, then returns.
- `dispatch_entity_type_and_update_position`: Masks the entity type word at offset 0 of the structure in a6 with decimal 60, branching to a separate handler if the result equals decimal 32, 40, or 44; otherwise tests bit 1 of the flags byte at offset 1 and, when set, loads velocity deltas from offsets 2 and 6 into d0 and d1 before falling through to position-update logic that adds those deltas into the entity coordinates.
- `dispatch_entity_flag_checks`: Calls another routine and branches if the carry flag is clear.
- `frag_bclr_move_andi_cmp_bne_bset_bra`: Short code fragment that clears bit 4 of the memory at an offset from a6, then copies the memory at an offset from a6 to d7, then masks d7 with 28, then compares d7 with 20, then branches if the last result was not zero, then sets bit 5 of the memory at an offset from a6, then jumps to another point in the code.
- `update_entity_position_and_state`: Adds velocity deltas from d0 and d1 into position fields at offsets 2 and 6 of the entity structure in a6, stores previous positions at offsets 58 and 60, then calls collision and animation subroutines.
- `frag_move_andi_bne_eori_bra`: Short code fragment that copies the memory at an offset from a6 to d7, then masks d7 with 28, then branches if the last result was not zero, then copies the memory at an offset from a6 to d7, then exclusive-ors 2 into d7, then copies d7 to the memory at an offset from a6, then jumps to another point in the code.
- `dispatch_event_and_swap_fields`: Compares a command byte in d7 against constants 28 and 12, branching to other handlers for each match; if bit 3 is clear it sets bit 6 of the status byte at offset 46 of the structure in a6, otherwise it sets bits 5 and 6 as needed and swaps three field pairs (byte at offsets 1/48, longword at 22/50, longword at 30/54) then zeroes two words at offsets 26 and 34.
- `frag_bset_btst_beq_rts`: Short code fragment that sets bit 4 of the memory at an offset from a6, then tests bit 5 of the memory at an offset from a6, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a6, then returns.
- `validate_and_dispatch_entity_action`: Tests a word at offset 78 of the structure in a6, calls validation and collision-check routines, then loads coordinates from offsets 2 and 6 into d0 and d1 with constants 24 and 21 for a bounds check.
- `frag_bsr_bcc_move_bra`: Short code fragment that calls another routine, then branches if the carry flag is clear, then copies 65535 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_bcs_subi_addi_rts`: Short code fragment that calls another routine, then branches if the carry flag is set, then subtracts 16 from d0, then subtracts 14 from d1, then adds 32 to d2, then adds 29 to d3, then calls another routine, then branches if the carry flag is set, then returns.
- `dispatch_entity_action_type`: Reads a byte at offset 1 of the structure in a6, masks it with decimal 60, and branches to one of two handlers if the result equals decimal 32 or decimal 40.
- `frag_move_movem_moveq_jsr_bra`: Short code fragment that copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then saves registers on the stack, then loads 20 into d0, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `initialize_entity_and_set_defaults`: Loads 1280 into d0 and calls another routine via bsr, then saves d0-d1 on the stack and calls an external routine through a pointer with d0=21 and d1=0.
- `initialize_entity_and_validate_position`: Calls an external routine via pointer at offset a fixed address with d0=19 and d1=0, then initializes fields in the structure pointed to by a6: stores -1 at offset 78, sets bit 6 of the byte at offset 1, stores a long value at offset 30, and zeroes the word at offset 34.
- `frag_subi_rts`: Short code fragment that subtracts 2 from the memory at an offset from a6, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `frag_move_andi_rts`: Short code fragment that copies the top of the stack to d5, then masks the condition codes with 254, then returns.
- `scan_four_slots_for_free_entry`: Saves d7 and a2, walks four 88-byte slots starting at a global table, and for each active slot with two zero words calls a test routine, setting word 76 to minus one when the test fails.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then returns.
- `test_overlap_for_entity_collision`: Saves d4 through d7, loads a word from a global offset into d4 and adds 8, loads another global word into d5, sets d6 to 8 and d7 to 16, then calls an overlap-test routine.
- `frag_move_rts_7`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `start_timer_and_play_sound`: Tests the timer active flag; if zero, sets it to -1, stores 8192 and 25 as timer values, then calls the sound routine with d0=17 and d1=0.
- `stop_timer_and_clear_sound_bit`: If the timer active flag is set, clears it, passes the stored timer value to a conversion routine, calls the sound routine with d0=1, then sets bit 7 at (a0).
- `frag_tst_bne_rts_4`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_subi_beq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns.
- `subtract_bcd_counter_value`: Stores the value 25 into a global word, clears the extend flag, loads two address pointers, performs a BCD subtraction of a byte from a global buffer using an immediate operand, tests a global longword for zero, and zeroes another global word if the result is nonzero.
- `init_five_sprite_slots`: Saves d7/a0/a6, writes 20 to a global, then fills five 88-byte sprite slots from a source table, calling a setup routine per slot, and clears several state words before returning.
- `frag_tst_beq_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `check_entity_bounds_and_flag`: Loops four times over entity structures spaced 88 bytes apart, adding returned coordinate offsets at word offsets 2 and 6 of each structure.
- `swap_registers_and_initialize_entities`: Swaps data register pairs d0-d4, d1-d5, d2-d6, and d3-d7, then calls a bounds-check routine; on carry it stores 65535 to a global variable.
- `swap_registers_and_check_bounds`: Swaps data register pairs d0-d4, d1-d5, d2-d6, and d3-d7, then calls a bounds-check routine on the new values.
- `swap_registers_and_adjust_coordinates`: Swaps data registers d0-d3 with d4-d7, subtracts 16 from d0 and 14 from d1, adds 32 to d2 and 29 to d3, then calls a bounds-check routine.
- `frag_bsr_rts_3`: Short code fragment that calls another routine, then returns.
- `initialize_four_entity_structures`: Calls a helper with 20480, clears a global word, then loops four times to initialize entity structures starting at a fixed address: each structure receives type 17, status byte 96, two longwords copied from a template table, and several zeroed words; afterwards it initializes a separate control block with specific constants and calls another routine with arguments 11 and 0.
- `frag_tst_beq_subi_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `initialize_entity_and_compute_velocity`: Calls an external routine through a pointer with d0=34 and d1=0, then stores default values into several global words.
- `compute_velocity_from_input`: Arithmetically shifts d0 and d1 right by one bit each, then checks if both are zero.
- `move_shot_and_check_collision`: Decrements a timer, adds velocity to the shot position, writes the position to a sprite, checks tile collision and a flag bit, and on hit sets a hit marker and clears the active flag.
- `reset_entity_active_flags`: Calls an external routine with arguments 24 and 0, then loops four times over entity structures at a fixed base address (stride 88 bytes) setting the word at offset 16 to 1 in each; it decrements a global counter and branches to another routine when that counter reaches zero, otherwise it restores d7 and clears the extend flag before returning.
- `frag_move_ori_rts_3`: Short code fragment that copies the top of the stack to d7, then merges 1 into the condition codes, then returns.
- `accumulate_tile_flags_scan_entities`: Initializes several global variables (to 5, 16, 32767, and 0), loads a tile-property table base into a0, computes a direction-dependent iteration count from a global at offset 160ae, then accumulates tile property bytes from records pointed to by a1 (advancing by 48 bytes per record) into combined flags via bitwise OR.
- `read_flags_and_advance_entry`: Clears d4, reads a byte from the buffer in a1 into d4, loads a byte from a table indexed by d4 using a0 as base into d0, then ORs another byte from the same table (indexed by the next byte at a1) into d0; it advances a1 by 31 bytes, tests bit 1 of d0, and if set stores -1 into a global word before branching to shared code.
- `accumulate_tile_flags_and_scan_entities`: Initializes three global variables to zero, twenty-one, and thirty-two thousand seven hundred sixty-seven, then selects a direction-dependent parameter by reading a global offset, masking it with seven, and comparing against four.
- `accumulate_entity_flags_from_table`: Loops over a table of 48-byte entries pointed to by a1, reading three bytes per entry from a lookup table in a0 and OR-accumulating them into two flag words d0 and d1.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then loads 0 into d4, then jumps to another point in the code.
- `accumulate_tile_flags_from_pairs`: Loops d2 times reading two byte indices per 32-byte record at a1, OR-ing the corresponding bytes from the table in a0 into d0, then masks the accumulated value with 42 and the final pair with 127, combines them into d3, stores the result to a global word, and branches to another routine.
- `check_entity_collision_with_dimensions`: Tests a global word for negative; if so, clears bit 2 of a status byte at offset 2 of another global.
- `check_entity_overlap_with_dimensions`: Tests a global word at offset a fixed address for negative and exits if so.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `test_overlap_with_dimensions`: Saves registers d0 through d7, then performs four pairwise comparisons: adds d4 to d6 and checks against d0, adds d0 to d2 and checks against d4, adds d5 to d7 and checks against d1, and adds d1 to d3 and checks against d5; if all four comparisons pass it restores registers and sets the extend flag, otherwise it branches to another routine.
- `frag_movem_andi_rts_8`: Short code fragment that restores saved registers from the stack, then masks the condition codes with 254, then returns.
- `process_tilemap_entry_for_collision`: Saves all data and address registers, loads a base address at offset a fixed address into a0, calls a tilemap-row-pointer routine with d7=0, then reads a byte from the table indexed by a1 into d4 and fetches a byte from that tilemap entry.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `accumulate_tile_flags_and_scan`: Saves registers d0-d7/a0-a1, sets a global word to 32767, loads the tile data table base into a0, and computes an iteration count of 1 or 2 based on bits 0-2 of a global value at offset 160ae (calling a helper routine when the count is 2).
- `accumulate_tile_flags_alternate_mask`: Loops d2 times reading two byte indices per 32-byte record at a1, OR-ing table bytes from a0 into d0, then masks the accumulated value with 35 and the final pair with 39, combines them into d3, stores to the same global word, and branches to another routine.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d0, then loads 0 into d4, then jumps to another point in the code.
- `accumulate_tile_flags_single_index`: Loops d2 times reading one byte index per 32-byte record at a1, OR-ing the corresponding byte from the table in a0 into d0, then masks the accumulated value with 43 and the final single index byte with 39, combines them into d3, stores to the global word, and branches to another routine.
- `check_entity_collision_alternate_bounds`: Nearly identical to R4 but uses different dimension constants for the overlap test: d4 is offset by 8 instead of 4, d5 has no scroll adjustment, d6=8 and d7=16.
- `check_entity_overlap_alternate_dimensions`: Tests a global word at offset a fixed address for negative and exits if so.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compute_tilemap_row_pointer`: Loads the tilemap base at 65300, adds the row offset from 160ae shifted left twice and the column offset from 160ac divided by eight, returning the tile pointer in a1.
- `compute_tileset_offset_and_copy`: Loads a base pointer from a global address, computes a byte offset into a tileset by shifting a global scroll value right by 3 then left by 3, stores the result and a plane index (bits 0-1 of the shifted value) into globals; if the plane index is nonzero it calls a helper to copy tile data, then loops nine times calling another routine for each row.
- `frag_bsr_dbra_tst_beq_moveq_move_movem`: Short code fragment that calls another routine, then loops back while counting down d2, then tests a fixed memory address, then branches if the last result was zero, then loads 0 into d0, then copies a fixed memory address to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_tilemap_block_and_advance_column`: Saves registers, copies 39 rows of 32 bytes from the source tilemap to the destination buffer, then calls the tile blitter for the current column and advances the column index and source pointer.
- `copy_blocks_and_cycle_buffer_index`: Saves all data and address registers, then copies thirty-eight blocks of eight longs each from one memory region to another, walking both pointers downward by thirty-two bytes per iteration.
- `blit_tile_column_from_tileset`: Saves registers, selects a tileset plane from the index in d0, then copies eight tile rows of four bytes each from the tileset into the destination buffer, advancing the destination by 32 bytes per row.
- `copy_eight_sprite_blocks_from_table`: For eight entries, reads a byte from (a0), scales it by sixteen, and copies four longwords from the table at a fixed address into (a1), 28(a1), 60(a1) and 92(a1), advancing a1 by one longword each time.
- `frag_bsr_rts_4`: Short code fragment that calls another routine, then returns.
- `advance_byte_counter_mod`: Saves d0, loads the word at the counter address, adds the word at the increment address, masks the result to a byte, stores it back to the counter, restores d0 and returns.
- `clear_structure_fields_loop`: Tests the word at offset 0 of the structure in a6 and branches if negative; otherwise it zeroes fields at offsets 0, 16, 26, 28, 30, 34, and 16 of the structure, advances a6 by 88 bytes, and branches back to repeat the test and clear cycle.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_movea_lea_bsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a6, then calls another routine, then restores saved registers from the stack, then returns.
- `reset_sound_state_via_pointer`: Saves a1 and a6, loads a1 from the global pointer, points a6 at the sound state area, calls the reset routine, restores a1 and a6 and returns.
- `frag_bsr_rts_5`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_movem_tst_bmi_beq_bne_bsr_lea_bra`: Short code fragment that saves registers on the stack, then tests the memory at a6, then branches if the last result was negative, then branches if the last result was zero, then tests the memory at an offset from a6, then branches if the last result was not zero, then calls another routine, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `iterate_entity_structures_clearing_flag`: Saves a1 and a6 on the stack, then loops: tests the word at (a6) for negative or zero to exit, checks the word at offset 20 of the structure and clears it if nonzero, calls a sprite-data routine via bsr, advances a6 by 88 bytes, and branches back to the loop start.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `select_sprite_data_by_type`: Saves all data and address registers, loads a default base address at offset a fixed address into a0, then reads a word from offset 9 of the structure in a6 into d7.
- `frag_cmp_blt_lea_subi_bra`: Short code fragment that compares d7 with 128, then branches if the comparison was less, then loads the address of a fixed memory address into a0, then subtracts 128 from d7, then jumps to another point in the code.
- `frag_cmp_blt_lea_subi_bra_2`: Short code fragment that compares d7 with 64, then branches if the comparison was less, then loads the address of a fixed memory address into a0, then subtracts 64 from d7, then jumps to another point in the code.
- `compute_indexed_offset_and_call`: Computes an address in a0 by starting at a fixed base and adding d7 shifted left by 4, then three more times with d7 doubled each step (total offset is d7 multiplied by 224); it reads two words from offsets 2 and 6 of the structure in a6, adjusts them by subtracting 56 and 32 respectively, tests the word at offset 18, and either calls an external routine or branches past the call.
- `frag_jsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_lea_tst_bmi_beq_add_bra`: Short code fragment that loads the address of a fixed memory address into a6, then tests the memory at a6, then branches if the last result was negative, then branches if the last result was zero, then adds d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_bne_andi_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then masks the condition codes with 254, then returns.
- `frag_tst_beq_subi_andi_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a6, then masks the condition codes with 254, then returns.
- `frag_movem_moveq_movea_move_bmi_lea_bra`: Short code fragment that saves registers on the stack, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d0, then branches if the last result was negative, then copies d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a0 into a0, then copies a0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_cmp_bne_move_adda_moveq_bra`: Short code fragment that compares d0 with 65535, then branches if the last result was not zero, then copies the memory at an offset from a0 to d0, then adds d0 to a0, then copies a0 to the memory at an offset from a6, then loads 255 into d1, then jumps to another point in the code.
- `validate_and_load_entity_data`: Compares d0 against -3; if not equal it branches away.
- `store_word_and_advance_pointer`: Stores a word from offset 2 of the source in a0 into offset 34 of the structure in a6, decrements that stored value by 1, stores a second word from offset 4 of a0 into offset 14 of the structure, advances a0 past the source data by 6 bytes and saves it at offset 30, then tests d1 and branches if nonzero before restoring registers and returning.
- `frag_movem_ori_rts`: Short code fragment that restores saved registers from the stack, then merges 1 into the condition codes, then returns.
- `frag_moveq_tst_bne_andi_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then tests the memory at an offset from a6, then branches if the last result was not zero, then masks the condition codes with 254, then returns.
- `advance_frame_pointer_and_load_bytes`: Saves a0, loads a pointer from offset 22 of the structure in a6.
- `check_range_call_and_advance`: Compares a word at offset 6 of the structure in a6 against bounds 35 and 328, skipping if out of range; otherwise saves d0-d1, loads a word from offset 2 of a0 into d0 with d1 zeroed, calls another routine, restores registers, advances a0 by 4 bytes, and branches back to an earlier address.
- `frag_move_movea_andi_rts`: Short code fragment that copies a0 to the memory at an offset from a6, then copies the top of the stack to a0, then masks the condition codes with 254, then returns.
- `frag_moveq_tst_bne_andi_rts_2`: Short code fragment that loads 0 into d0, then loads 0 into d1, then tests the memory at an offset from a6, then branches if the last result was not zero, then masks the condition codes with 254, then returns.
- `frag_movem_movea_cmpi_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to a0, then compares the memory at an offset from a6 with 0, then branches if the last result was zero, then jumps to another point in the code.
- `frag_cmpi_bne_adda_bra`: Short code fragment that compares the memory at a0 with 0, then branches if the last result was not zero, then adds the memory at an offset from a0 to a0, then jumps to another point in the code.
- `scan_terminator_call_and_advance`: Checks if the word at a0 equals -1 as a sentinel; if not, tests a word at offset 6 of the structure in a6 against bounds 35 and 328, then saves d0-d1, loads a word from offset 2 of a0 into d0 with d1 zeroed, calls another routine, restores registers, advances a0 by 4 bytes, and branches back to an earlier address.
- `load_word_decrement_and_advance`: Stores a word from the buffer in a0 into offset 26 of the structure in a6, reads two bytes at offsets 2 and 3 of a0 into d0 and d1 with sign extension, decrements the stored word by 1, advances a0 past four bytes when the decremented value is zero, and saves the new pointer at offset 22 before restoring registers and returning.
- `frag_move_movem_ori_rts`: Short code fragment that copies a0 to the memory at an offset from a6, then restores saved registers from the stack, then merges 1 into the condition codes, then returns.
- `frag_move_lea_tst_bmi_bra`: Short code fragment that copies a6 to the stack, then copies 0 to a fixed memory address, then copies 95538 to a fixed memory address, then loads the address of a fixed memory address into a6, then tests the memory at a6, then branches if the last result was negative, then copies 0 to the memory at a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `function_epilogue_16`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_cmpi_bne_rts_4`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `increment_table_entries_with_bounds`: Loops over a table of 14-byte entries starting at a global address, skipping inactive entries whose first byte is zero or negative; for each active entry it adds 32 to the longword at offset 2 and checks whether the result exceeds 65740, clearing the entry's status byte and decrementing a global counter when that threshold is exceeded before advancing to the next entry.
- `frag_move_lea_bra`: Short code fragment that copies d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `function_epilogue_14`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_cmpi_bne_rts_3`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `decrement_table_entries_with_bounds`: Loops over the same 14-byte-entry table as routine R3, skipping inactive or negative entries; for each active entry it subtracts 32 from the longword at offset 2 and checks whether the result drops below 65400, clearing the entry's status byte and decrementing a global counter when that lower threshold is reached before advancing to the next entry.
- `frag_move_lea_bra_2`: Short code fragment that copies d0 to the memory at an offset from a6, then loads the address of the memory at an offset from a6 into a6, then jumps to another point in the code.
- `function_epilogue_15`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_ori_move_rts`: Short code fragment that merges 134 into d1, then copies 0 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then copies 6 to a fixed memory address, then copies 65535 to a fixed memory address, then returns.
- `increment_score_display_counter`: Pushes d0, loads the word at a fixed address, increments it, clamps it to at most 6, stores it back, sets the word at a fixed address to all ones, then restores d0 and returns.
- `bcd_add_score_and_split_digits`: If the flag word is zero, saves registers, stores d0, adds three bytes of d0 into a buffer with decimal adjust, splits three bytes into nibble digits in memory, restores registers and sets the flag word to all ones.
- `frag_move_bsr_dbra_bra`: Short code fragment that copies a fixed memory address to d1, then copies an address to d0, then calls another routine, then loops back while counting down d1, then copies a fixed memory address to d1, then jumps to another point in the code.
- `frag_move_bsr_dbra_bra_2`: Short code fragment that copies 20480 to d0, then calls another routine, then loops back while counting down d1, then copies a fixed memory address to d1, then jumps to another point in the code.
- `iterate_table_with_bit_shift`: Calls a BCD arithmetic routine 65536 times via dbra on d1, then enters a secondary block that walks a linked structure by shifting d2 left and following signed word offsets at each node, storing qualifying bytes into a buffer pointed to by a1 while counting down a separate counter in d0.
