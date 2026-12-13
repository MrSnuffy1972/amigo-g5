# Game 6247 (gnome alone (1988)(ice)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06247). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (935326 top-level bytes in 25 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 26 of 26 units identical (bytes and relocations), 37 raw-word lines |
| Functions named and described | pass, 369 of 369 named (0 author symbols), 369 of 369 described (144 by rule, 147 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2764 of 2764 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7155 of 7155 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 38488 |
| code | 27194 |
| data | 795394 |
| padding | 10 |
| unused | 74240 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gnome Alone (1988)(ICE).adf:bootblock | 1 | 24 | 2 |
| logged disk load from Gnome Alone (1988)(ICE).adf boot-block load | 1 | 882 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3803 | 212 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1889 | 66 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 123 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 106 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 135 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 27 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 70 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- gnome alone (1988)(ice)/Gnome Alone (1988)(ICE).adf: custom-format (non-DOS) disk, 1613 non-empty blocks: matched against track-loaded segments
- gnome alone (1988)(ice)/Gnome Alone (1988)(ICE).adf: the boot block reads 35840 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- runtime segment an address: 1809 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 955 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- gnome alone (1988)(ice)/Gnome Alone (1988)(ICE).adf: 1 logged loads cover 35840 bytes of the image
- gnome alone (1988)(ice)/Gnome Alone (1988)(ICE).adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.69)
- RAMSCAN: 22 confirmed routine segment(s) from the run-end RAM image, 5374 bytes, added as run-time units
- 1 packed track region(s), 789504 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gnome Alone (1988)(ICE).adf:bootblock

- `initialize_boot_block_entry`: Copies a1 to a2, then jumps forward past a block that writes values to offsets 28 through 44 of the structure in a1 and calls two routines via the Exec base.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.

### logged disk load from Gnome Alone (1988)(ICE).adf boot-block load

- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `decompress_bitstream_data`: Decompresses a bit-packed stream into a destination buffer using a variable-length coding scheme, verifying data integrity via a checksum.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `frag_cmpi_bne_move_bra_movem_bsr_rts`: Short code fragment that compares d3 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address (2 times in a row), then jumps to another point in the code, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `decode_mfm_sector_loop`: Splits a byte into sector and offset fields, then loops over the sector count, filling gaps with an alternating-bit pattern and decoding sectors while advancing the sector position.
- `fill_buffer_with_alternating_pattern`: Fills a buffer of 416 longwords with an alternating one-and-zero bit pattern, unless its first longword already holds that pattern.
- `validate_sector_number_retry`: Reads a byte and returns when it is below eleven, which is the valid sector range.
- `decode_mfm_sector_loop_2`: Loops over a count of sectors in d2, computing a destination offset from the passed sector index and a running counter multiplied by 1088.
- `blit_mfm_decode_pass`: Programs the blitter with source, mask and destination pointers plus a size computed from a sector offset, then waits for the blitter to finish running one bit-mask pass over a track buffer.
- `copy_blocks_via_blitter`: Computes a starting block index from inputs d0 and d1 using modular arithmetic with divisor 11, then loops d2 times: each iteration multiplies the current index by 1088 to form a source offset into a table at base plus 64, sets the destination pointer, copies 512 bytes via the blitter helper, advances the destination by 512, and increments the index wrapping back to zero after reaching 11.
- `start_blitter_copy_pass`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `validate_disk_sector_data`: Reads sector data from a disk buffer via helper calls, then loops over eleven blocks of 1088 bytes checking for marker patterns (a fixed address, a fixed address) and checksum longwords (a fixed address), verifying embedded byte fields against expected values.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `verify_sector_checksum_and_header`: Reads ten longwords from the buffer in a0 (or via helper calls when d2 is nonzero), accumulating an XOR checksum masked with a fixed address on even-indexed words.
- `frag_move_andi_lsl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then copies the top of the stack to d2, then returns.
- `frag_move_moveq_sub_lsl_lsr_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 to d1, then loads 16 into d3, then subtracts d2 from d3, then shifts d0 left by d3, then shifts d1 right by d2, then merges d1 into d0, then returns.
- `frag_movem_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `store_masked_bit_pattern`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `search_buffer_for_marker_pattern`: Scans forward through a buffer from a0 up to an end address computed by adding d0 to a0, looking for a word equal to either 43690 or 21845.
- `frag_tst_beq_subq_addq_move_bsr_rts`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `frag_move_clr_rts`: Short code fragment that copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `start_disk_dma_read`: Under a condition from the caller, loads the disk buffer pointer, programs the disk control register for an MFM read, enables disk DMA and starts a read of a fixed length.
- `start_disk_dma_write`: When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result.
- `wait_disk_transfer_done`: Polls a status word at a fixed offset from a pointer for a fixed number of passes, clears a register at another offset, and returns zero when a flag bit is set or minus one on timeout.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `deselect_drive_bit`: Clears one drive-select bit in the drive port register, with the bit chosen from a stored drive index, and keeps the other port bits unchanged.
- `wait_for_drive_ready_timeout`: Sets all bits in the CIA port-B register, calls a helper routine, then calls a delay routine with a count of 24000.
- `seek_drive_to_track`: Compares the stored track position with the target track, steps the head once for each track of difference, records the new position and returns 0.
- `poll_port_bit_clear_slot`: Polls bit four of a global and, while it stays set, calls a routine up to 85 times.
- `pulse_drive_select_and_motor`: Calls a routine that builds drive-select port bits, then if the result in d1 is non-negative clears both bit 0 and bit 1 of d0 and writes the value to the CIA port-B register.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 1800 to d0.
- `pulse_cia_timer_for_delay`: Sets a busy flag in a global variable, configures CIAA control register A to clear interrupt latches and stop the timer by writing 192 ORed with 8, loads a 16-bit delay value from d0 into the timer low and high registers, then repeatedly waits for interrupt flag bit 0 in the CIAA interrupt control register.
- `build_drive_select_bits`: Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_clr_rts`: Short code fragment that merges 124 into d3, then clears a fixed memory address, then returns.
- `scroll_position_with_wraparound`: Initializes two word fields at offsets 4 and 6 of a structure pointed to by a0 to 184 and 79 respectively, then reads a global scroll position, subtracts 184, adds 32, and stores the result.
- `tiny_moveq_tst_rts`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies 2 to the memory at an offset from a0 (2 times in a row), then copies 1000 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_move_cmpi_beq_rts_lea_bra`: Short code fragment that calls another routine, then copies 24 to a fixed memory address, then compares a fixed memory address with 10, then branches if the last result was zero, then returns, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `initialize_boot_block_entry_2`: Checks whether a global word at an absolute address is zero; if not, branches away.
- `frag_clr_move_moveq_tst_rts`: Short code fragment that clears the memory at a0, then copies 4 to a fixed memory address, then loads 1 into d0, then tests d0, then returns.
- `frag_moveq_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then compares a fixed memory address with 10, then branches if the last result was not zero, then returns.
- `decrement_counter_and_initialize_entity`: Tests a global word and branches if zero, otherwise decrements it by one, sets two other global words to 10, loads a fixed structure address into a0 and writes values 123 and 55 at offsets 0 and 2, stores a long constant at offset 34, clears byte 17, updates two more globals, calls another routine, and returns with 1 in d0.
- `frag_cmpi_bne_lea_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then calls another routine, then jumps to another point in the code.
- `frag_lea_cmpi_bne_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `tiny_moveq_tst_rts_2`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `process_input_and_update_entity`: Calls two subroutines to obtain an input value in d1, then masks it with 3 and stores the result as a byte at offset 17 of the entity structure at a fixed address; if the masked value is zero it branches to a handler that clears fields at offsets 46 and 50, otherwise it also stores the pointer to that structure at offset 46.
- `update_type_154_entity_state`: Clears two longs at offsets 46 and 50 of the structure in a0, then checks if the type word at offset 2 equals 154 and a field at offset 30 matches a constant.
- `store_flag_and_check_neighbor_byte_4`: Stores the value 128 as a byte through a1, advances a1 by 25 bytes, then compares the byte at the new a1 against 1, 129, and 0; if none match it stores 129 there, otherwise it returns without modification.
- `store_flag_and_check_neighbor_byte`: Stores the value 128 as a byte through a1, advances a1 by 25 bytes, then compares the byte at the new a1 against 1, 129, and 0; if none match it stores 129 at the new a1 before returning.
- `frag_move_clr_lea_bsr_tst_bne_addq_bra`: Short code fragment that copies 128 to the memory at a1, then clears a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then adds 2 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_and_toggle_map_byte`: Decrements a word at offset 0 of the structure in a0 by 13, stores the constant 19094 as a long at offset 34, and writes 14 to a global word.
- `store_flag_and_check_neighbor_byte_2_2`: Stores the value 128 as a byte through a1, advances a1 by 25 bytes, then compares the byte at the new a1 against 1, 129, and 0; if none match it stores 129 there, otherwise it returns without modification.
- `store_flag_and_check_neighbor_byte_2`: Stores the value 128 as a byte through a1, advances a1 by 25 bytes, then compares the byte at the new a1 against 1, 129, and 0; if none match it stores 129 at the new a1 before returning.
- `frag_move_addq_cmpi_beq_bra`: Short code fragment that copies 128 to the memory at a1, then adds 1 to a1, then compares the memory at a1 with 1, then branches if the last result was zero, then compares the memory at a1 with 129, then branches if the last result was zero, then compares the memory at a1 with 0, then branches if the last result was zero, then copies 129 to the memory at a1, then jumps to another point in the code.
- `store_flag_and_cycle_state`: Stores 128 as a byte through a1, decrements a1 by 25 bytes, and saves the new pointer into a global variable while clearing a global word at offset 4 from it.
- `frag_move_lea_rts`: Short code fragment that copies 128 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to a fixed memory address, then returns.
- `handle_entity_type_75_activation`: If the entity type word at offset 2 of the structure in a0 equals 75 and a global timer register matches a specific value, stores a pointer into the entity's field at offset 34, sets a global counter to 15, then toggles the direction byte at a global table pointer among values 0, 1, and 129.
- `store_flag_and_check_backward_neighbor`: Stores the value 128 as a byte through a1, decrements a1 by 25 bytes, then compares the byte at the new a1 against 1, 129, and 0; if none match it stores 129 there, otherwise it returns without modification.
- `store_flag_and_check_neighbor_byte_3`: Stores the value 128 as a byte through a1, increments a1 by 1, then compares the byte at the new a1 against 1, 129, and 0; if none match it stores 129 at the new a1 before returning.
- `frag_move_lea_clr_movem_bsr_rts`: Short code fragment that copies 128 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to a fixed memory address, then clears a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_entity_direction_and_cycle_map`: Compares d7 against a constant; if equal it tests bit 3 of d1, otherwise bit 2.
- `frag_move_lea_bra`: Short code fragment that copies 128 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to a fixed memory address, then jumps to another point in the code.
- `update_entity_and_cycle_global_counter`: Tests bit 3 of d1; if clear it zeroes a word at offset 14 and a byte at offset 19 of the structure in a0.
- `initialize_entity_and_update_globals`: Stores 128 as a byte through a1, advances a1 by 25 bytes and saves the result into a global pointer, copies d1 into byte 17 of the structure in a0, sets byte 19 to 1, clears it if the long at offset 46 is nonzero, writes 1 as a word at offset 14, then reads a global word and returns or branches based on whether it is zero.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then returns.
- `initialize_entity_table_entries`: Repeatedly loads addresses of eighteen fixed memory locations into a2 separated by stride values of 58 and 54 bytes, calling another routine after each load to process each entity slot in sequence.
- `frag_tst_beq_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was zero, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at an offset from a2 with an address, then branches if the last result was not zero, then returns.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `check_trigger_and_activate_entity`: Reads two coordinate pairs from the structures in a2 and a0, adjusts the second pair's vertical component by a constant (34 or 3 depending on whether a long at offset 30 of the structure in a0 equals a specific value), then tests whether the first pair lies within a horizontal window of the second and the adjusted second lies within a vertical window.
- `frag_movem_lea_clr_move_andi_beq_moveq`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a1 to d1, then masks d1 with 1, then branches if the last result was zero, then loads 250 into d0, then jumps to another point in the code.
- `offset_position_and_check_objects`: Copies the horizontal coordinate from offset 4 of the structure in a0 plus 12 into offset 4 of the structure in a1.
- `test_object_rectangle_overlap`: Reads 16-bit coordinates from offsets 4 and 6 of two structures in a0 and a1, adds 2 to the a0 values, then checks whether the a1 position falls within a bounding box of width 24 and height 16 around the adjusted a0 position; if the overlap test passes it stores a constant value at offset 34 of the structure in a0.
- `frag_tst_beq_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_move_rts_2`: Short code fragment that copies an address to the memory at an offset from a0, then copies 0 to a fixed memory address, then returns.
- `clamp_scroll_relative_position`: Subtracts a global horizontal scroll value from the word at offset 0 of the structure in a0, adds 32, and checks whether the result is between 0 and 159 inclusive; if so it stores the result at offset 4.
- `toggle_animation_direction_flags`: Loads the address of a structure at a fixed location and returns immediately if a global flag equals 1.
- `frag_lea_move_clr_moveq_tst_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 3 to a fixed memory address, then copies 1 to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `check_entity_proximity_trigger`: Returns unless a global state equals 1 and another flag is not set.
- `check_entity_proximity_trigger_2`: Returns unless a global state word equals 1 and a flag byte at offset 56 of a structure is clear.
- `convert_entity_position_to_map_cell`: Loads a pointer to an entity structure and checks a byte at offset 56; if nonzero it returns immediately.
- `process_entity_list_and_tick_timer`: Calls a collision-response routine ten times on structures spaced 58 bytes apart starting at a fixed address.
- `process_entity_collision_response`: Returns if byte 28 of the structure in a0 is nonzero.
- `initialize_entity_table_entries_2`: Checks that a global variable equals 4, returning otherwise; clears another global word to zero, then loads a base address into a0 with d0=160, d1=160, d2=20 and calls an initialization subroutine.
- `frag_move_clr_add_sub_eori_addi_rts`: Short code fragment that copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then adds d2 to d1, then copies d1 to the memory at an offset from a0, then subtracts d2 from d1, then exclusive-ors 20 into d2, then adds 32 to d0, then returns.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_move_moveq_tst_rts`: Short code fragment that copies an address to a fixed memory address, then loads 1 into d0, then tests d0, then returns.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_lea_andi_move_moveq_tst_rts`: Short code fragment that loads the address of a fixed memory address into a3, then masks the memory at an offset from a3 with 3, then copies an address to the memory at an offset from a3, then loads 1 into d0, then tests d0, then returns.
- `compute_difficulty_score_threshold`: Decrements a global countdown word and returns unless it reaches zero, in which case it reloads the counter with 50.
- `process_sprite_animation_frames`: Reads a global counter, halves it, and uses the result to select between two different helper routines called three times each in a loop.
- `frag_move_add_cmpi_bcc_rts`: Short code fragment that copies a fixed memory address to d1, then adds d0 to d1, then compares d1 with 75, then branches if the carry flag is clear, then copies d1 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 74 to a fixed memory address, then returns.
- `frag_move_sub_bmi_beq_rts_clr_bra`: Short code fragment that copies a fixed memory address to d1, then subtracts d0 from d1, then branches if the last result was negative, then branches if the last result was zero, then copies d1 to a fixed memory address, then returns, then clears a fixed memory address (2 times in a row), then jumps to another point in the code.
- `check_timed_state_transition`: Returns unless a global variable equals 1 or 2.
- `frag_clr_move_tst_rts`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then returns.
- `frag_clr_lea_move_moveq_tst_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `advance_state_machine_index`: Decrements a global counter and returns unless it reaches zero, then reloads it with 300.
- `decrement_state_with_boundary_check`: Returns immediately if a global variable equals 4 or 3.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies 4 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 5 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 6 to a fixed memory address, then returns.
- `frag_lea_tst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_clr_move_tst_rts_2`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts_3`: Short code fragment that compares a fixed memory address with 6, then branches if the last result was not zero, then returns.
- `initialize_entity_structure_fields`: Stores an address into a global pointer, sets several global words to constants 5 and 1, stores a routine address, then clears byte 17 of a structure in a1 and byte 56 of a structure in a0.
- `frag_move_bra`: Short code fragment that copies 2 to a fixed memory address, then copies 65 to the memory at an offset from a0, then copies 25 to the memory at an offset from a0, then copies 68 to the memory at an offset from a1, then copies 35 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_tst_rts`: Short code fragment that tests a fixed memory address, then returns.
- `frag_movea_move_clr_rts`: Short code fragment that copies a fixed memory address to a0, then copies 4 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears a fixed memory address, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `check_global_flags_and_scan_field`: Checks whether a global word equals zero and another global byte equals 1; if either condition fails it returns.
- `find_nearest_entity_and_activate`: Searches a table of 45 entries spaced 4 bytes apart for the one whose combined absolute x and y distance from a source entity is smallest.
- `frag_movea_move_bra`: Short code fragment that copies a1 to a6, then copies d5 to d6, then jumps to another point in the code.
- `scan_table_for_nearest_entry`: Loads a pointer to a table of eleven entries and loops over them, checking byte offset 6 of each entry's structure for zero.
- `find_nearest_table_entry_by_distance`: Stores a0 into a global variable, reads coordinates from a fixed table at address 2e534, then loops over 11 entries in a four-word-per-entry table starting at 2fcb2, computing the absolute Manhattan distance (sum of absolute differences) between the source coordinates and each entry.
- `frag_movea_move_bra_2`: Short code fragment that copies a1 to a6, then copies d5 to d6, then jumps to another point in the code.
- `scan_entities_for_collision_match`: Decrements a global countdown and returns unless it reaches zero, then reloads it with 1000.
- `validate_grid_cell_and_set_marker`: Loads two words from offsets 0 and 2 of a structure in a1, adds 8 to the first and 28 to the second, subtracts 129 and 77 respectively, and returns if either result is negative.
- `tiny_moveq_tst_rts_3`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0.
- `update_entity_facing_and_check_proximity`: Returns immediately if a byte at offset 56 of the structure in a0 is nonzero.
- `frag_clr_move_tst_rts_3`: Short code fragment that clears a fixed memory address, then copies 10000 to a fixed memory address, then tests a fixed memory address, then returns.
- `initialize_entity_slot_array`: Loads a base address into a0 and loops 40 times with a stride of 20 bytes.
- `initialize_entity_table_entries_3`: Loops over 11 pointers in a global table of longwords, and for each entry whose byte at offset 6 is zero, writes 1 to bytes at offsets 7 and 8.
- `iterate_entity_tables_by_state`: Returns immediately if a global variable equals 1 or 2.
- `process_entity_state_machine`: Checks multiple condition bytes in the structure pointed to by a0 and returns early if any are nonzero or if a global counter equals 3.
- `frag_clr_moveq_bsr_tst_rts`: Short code fragment that clears the memory at a0, then loads 10 into d0, then calls another routine (2 times in a row), then loads 1 into d0, then tests d0, then returns.
- `frag_clr_moveq_bra`: Short code fragment that clears the memory at a0, then loads 10 into d0, then jumps to another point in the code.
- `initialize_game_state_and_hardware`: Calls another routine to disable DMA and clear interrupts, then writes COP1LCH to offset 128 of the custom chip base and triggers COPJMP1 by writing zero to offset 136.
- `read_joy1_port_and_fire_button`: Reads the JOY1DAT register and detects direction changes by XORing with a one-bit-shifted copy to set directional bits (4 for right, 8 for down) in d0.
- `read_joystick_input_state`: Returns immediately if a global flag is nonzero.
- `cycle_map_cells_on_timer`: Checks a global word against 1 and 2, returning immediately if either matches.
- `blit_sprite_grid_from_map_table`: Loads a pointer to an 8-by-25 byte map table and iterates over it with two nested loops (8 rows of 24 columns).
- `blit_four_sprite_rows_via_copper`: Computes a chip-memory source address from parameters in d0 and d1, then performs four sequential blits using the Amiga blitter.
- `frag_cmpi_beq_rts_3`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was zero, then returns.
- `copy_entity_data_pairs`: Stores 50 into a global variable, then repeatedly loads pairs of fixed addresses into a0 and a1 and calls another routine to copy data between them.
- `frag_tst_bne_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then returns.
- `set_entity_active_flags`: Writes the value 1 as a single byte to ten fixed memory locations spaced approximately 54 bytes apart, activating corresponding entity structures.
- `update_entity_animation_states`: Calls an animation-update subroutine ten times in sequence, passing a0 as the pointer to each of ten entity structures spaced 58 bytes apart starting at a fixed address.
- `update_entity_animation_state`: Returns if byte at offset 56 of the structure in a0 is already set.
- `advance_dialogue_state_machine`: Tests several global state variables and a countdown timer to drive a multi-phase sequence.
- `frag_cmpi_bne_clr_lea_move_moveq_tst_rt`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then clears a fixed memory address, then loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `tiny_moveq_tst_rts_4`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `copy_entity_fields_to_secondary`: Copies the byte at offset 17 from a source entity structure to a destination structure, then toggles a global word between 0 and 1.
- `compute_entity_field_value`: Compares d0 against 8 and branches if equal.
- `frag_move_subi_sub_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 10 from d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `frag_move_add_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds a fixed memory address to d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `select_entity_action_pointer`: Loads a fixed structure address into a0 and returns if byte at offset 56 is nonzero.
- `initialize_scene_from_saved_state`: Returns if a global word is zero.
- `clear_and_increment_sprite_nibbles`: Selects a source pointer from one of six fixed addresses based on a value in d0 (1 through 6), then clears sixteen words at two separate global tables.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `blit_entity_sprites_via_copper`: Reads a global index, decrements it by one, multiplies by 130 to compute a source offset into a sprite data area pointed to by a0.
- `frag_subq_beq_rts_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then copies 32000 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_tst_rts`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was not zero, then copies 32000 to a fixed memory address, then tests a fixed memory address, then returns.
- `tiny_moveq_tst_rts_5`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_cmpi_bne_rts_lea_clr`: Short code fragment that compares a fixed memory address with 21, then branches if the last result was not zero, then returns, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then returns.
- `check_entity_screen_bounds_and_transform`: Checks whether an entity's x coordinate is between 118 and 431 and its y coordinate is between 32 and 175.
- `frag_cmpi_beq_rts_moveq_bsr_jmp`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was zero, then returns, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `decrement_timer_or_initialize_entities`: Tests a global word; if nonzero, decrements it by one and returns.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address (4 times in a row), then copies 1 to a fixed memory address, then returns.
- `update_entity_collision_and_animation`: Calls three sub-routines, then checks a flag byte at offset 56 of an entity structure and returns if set.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `update_entity_activation_facing`: Operates on an entity structure at a fixed address loaded into a0.
- `process_entity_collision_state`: Operates on an entity structure at a fixed address in a0: if the byte at offset 56 is nonzero it returns immediately; otherwise it checks whether the longword at offset 30 matches a specific constant and, if so, sets offset 56 to 1.
- `frag_move_clr_moveq_tst_rts`: Short code fragment that copies 5 to a fixed memory address, then clears a fixed memory address, then loads 1 into d0, then tests d0, then returns.
- `tiny_moveq_tst_rts_6`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_move_clr_bra`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `store_constants_and_return_one`: Stores zero to one global variable and four to another global variable, then loads 1 into d0, tests it, and returns.
- `advance_event_and_dispatch_action`: Decrements a global countdown variable and returns if it is still nonzero.
- `manage_entity_state_transitions`: Checks two global words for specific values (1 and 6) before proceeding.
- `manage_directional_state_machine`: Tests a global word counter: if zero it compares two global coordinate values against globals at offsets from a base address to build a direction byte (values 1 or 2, ORed with 4 or 8), stores it to a global byte, and sets the counter to 100.
- `frag_move_addi_rts`: Short code fragment that copies a fixed memory address to d0, then adds 10 to d0, then copies d0 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then copies a fixed memory address to d0, then adds 10 to d0, then copies d0 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then returns.
- `initialize_entity_positions_and_copy_data`: In its first path, reads four global words and writes them with offsets of 5 or 10 added into the four position fields at offsets 0, 2, 4, and 6 of the structure in a0.
- `check_state_and_copy_entity_data`: Checks a global state word at offset 30b4c and returns unless it is zero or one.
- `initialize_entity_with_random_position`: Checks a byte at offset 56 of the structure in a0; if zero, returns immediately.
- `update_six_entity_structures`: Calls another routine that operates on an entity structure, passing the addresses of six consecutive entity structures spaced 58 bytes apart in a global data area.
- `update_entity_proximity_and_facing`: Operates on an entity structure in a0.
- `install_interrupt_handlers_and_enable`: Writes 32767 to DMACON, INTENA, and INTREQ to disable DMA and clear all pending interrupts.
- `handle_copper_and_vblank_interrupts`: Reads the interrupt request register and checks for three interrupt sources.
- `copy_entity_fields_to_global`: Loads the address of a global structure into a0 and another fixed address into a1.
- `frag_cmpi_bcc_bra`: Short code fragment that compares a fixed memory address with 60, then branches if the carry flag is clear, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 31, then branches if the last result was zero, then returns.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `copy_state_and_check_flags`: Loads two source structures into a0 and a1, copies the byte at offset 17 from a0 to a1, adds 7 to the word at offset 6 of a0 and stores the result at offset 6 of a1, then masks the byte at offset 17 with decimal 11; if the result is zero it clears words at offsets 4 and 6 of a1 before returning, otherwise it branches to another routine.
- `frag_cmpi_beq_move_addi_rts`: Short code fragment that compares d0 with 8, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then compares d0 with 1, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then adds 9 to d0, then copies d0 to the memory at an offset from a1, then copies 1 to the memory at an offset from a2, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 4 to d0, then copies d0 to the memory at an offset from a1, then copies 2 to the memory at an offset from a2, then returns.
- `frag_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 3 to d0, then copies d0 to the memory at an offset from a1, then clears the memory at an offset from a2, then returns.
- `check_and_adjust_entity_position`: Validates several global conditions including a counter threshold, a status bit flag, and pointer fields before adjusting an entity's X position by plus or minus 16 pixels based on a direction value masked to two bits, adding 14 to its Y coordinate, clearing a state byte, storing the direction at offset 17 of the destination structure, setting a global timer to 20, and branching to another routine.
- `frag_lea_tst_beq_rts_subq_move`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then copies 1 to the memory at an offset from a0, then returns.
- `reset_entity_pointer_fields`: Checks a global word for zero; if nonzero it clears a byte at a fixed address, loads a structure pointer into a0, stores a fixed address at offset 46 of that structure, then reloads the same address and stores another fixed address at offset 34 before loading 1 into d0, testing it, and returning.
- `tiny_moveq_tst_rts_7`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `compute_entity_position_fields`: Reads a source structure, toggles a global flag with XOR 1, then computes two coordinate values by adding offsets (one plus 14, one plus 4) and the global flag to fields from the source, writing them into a destination structure.
- `frag_move_subq_sub_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 4 from d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then returns.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a1 (2 times in a row), then returns.
- `frag_move_add_rts_2`: Short code fragment that copies the memory at an offset from a0 to d0, then adds a fixed memory address to d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `frag_lea_move_bsr`: Short code fragment that loads the address of a fixed memory address into a0, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a0 to d1, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a1.
- `check_collision_and_set_target`: Compares a pointer at offset 30 of the structure in a1 against a fixed address; if it matches and a byte at offset 59 of that target is nonzero, sets byte 56 of a1 to 1.
- `frag_move_bsr_moveq_tst_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 5000 to a fixed memory address, then calls another routine, then loads 1 into d0, then tests d0, then returns.
- `frag_tst_bne_rts_move_cmp_clr`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns, then copies a fixed memory address to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then returns, then copies a fixed memory address to a fixed memory address, then clears a fixed memory address.
- `blit_sprite_data_via_copper`: Computes a source address by multiplying a global index by 420 and adding it to a base table address, then performs four successive blits using the Amiga custom chip.
- `handle_timed_event_countdown`: Checks byte 56 of a structure in a0 and a byte at offset 59 of a pointed-to sub-structure; if both conditions pass it sets byte 56 to 1, decrements a global countdown word, and returns unless it reaches zero.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_3`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_5`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_6`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_7`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_8`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_9`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_10`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_11`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_12`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_13`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_14`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then copies 214 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_15`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_16`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_4`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns, then saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_17`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_18`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_19`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_20`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `write_blitter_display_registers`: Updates a global word by ORing it with the value at offset 12 of the structure in a0, then selects one of four register offset groups based on whether that offset equals 1, 2, 4, or none.
- `load_and_decompress_level_data`: Reads a word at offset 12 of the structure in a0 to select between chip RAM or a fixed address as the base for audio channel register writes, storing a sample pointer and length into one of three audio channel register sets.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a3, then loads 15 into d0, then copies the memory at a1 to the memory at a2, then copies the memory at a1 (advancing a1) to the memory at a3, then adds 4 to a2, then adds 4 to a3, then loops back while counting down d0, then returns.
- `copy_words_to_two_tables`: Loops 16 times, copying the word pointed to by a1 into two separate destination tables addressed via PC-relative lea instructions, advancing each destination pointer by 4 bytes and the source pointer by 2 bytes per iteration.
- `frag_cmp_beq_addq_bra_rts`: Short code fragment that compares d0 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code, then adds 8 to a0, then returns.
- `toggle_cop1_load_height`: Calls an external routine, then reads a global longword and compares it against 88416; if equal, stores an address into the variable and selects one COPPER instruction table address via a PC-relative lea, otherwise stores 88416 back and selects the other table address.
- `frag_movea_lea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then copies 7999 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `apply_xor_rle_decode_patches`: Iterates over 4 groups indexed by a counter in d1, using two pointer tables in a2 and a3 to locate source RLE data and destination buffers of 40-byte stride.
- `decode_rle_block_data`: Decodes RLE-compressed byte data from a source buffer in a3 into a table of 200 entries, each pointed to by a pointer in an array indexed through a2, with each entry being 40 bytes.
- `decompress_bitpacked_rle_data`: Decodes a bitpacked run-length-encoded stream into a destination buffer pointed to by a1.
- `frag_bne_rts`: Short code fragment that branches if the last result was not zero, then returns.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `count_set_bits_in_bitmask`: Counts the number of set bits in a 32-bit bitmask stored at the address in a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_from_definition_table`: Looks up an entry in a table indexed by d0 multiplied by 10, checks two flag bytes at offsets 0 and 1 of that entry, and if the second flag is not set and the first equals 1, copies half of the longword at offset 2 (as word count) worth of 16-bit words from a source address formed by adding offset 6 to a global base into the buffer pointed to by a1.
- `detect_and_record_chip_memory_ranges`: Writes 32767 to DMACON, INTENA, and INTREQ to enable all DMA channels and interrupts, raises the software interrupt priority to 7, then calls a validation routine on three pairs of chip memory address ranges (zero to two megabytes, twelve megabytes to twenty-two megabytes, and ten megabytes to sixteen megabytes), storing the validated start and end addresses into a table at offsets zero through 28.
- `validate_chip_memory_blocks`: Performs a read-write-read validation test on chip memory blocks spaced 4096 bytes apart starting from the address in a0.
- `initialize_dma_blist_and_registers`: Sets up DMA control registers in the structure pointed to by a5 and writes blitter list entries at two chip memory addresses separated by an address bytes.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `check_memory_requirements_and_clear`: Loads the address of a hardware register block into a0 and compares three fields within it against thresholds: offset 20 against an address, offset 28 against an address, and offset 4 against an address.
- `frag_lea_move_cmpi_bne_dbra_clr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then copies 3 to d0, then copies an address to the memory at a1 (advancing a1), then compares the memory at a0 (advancing a0) with an address, then branches if the last result was not zero, then loops back while counting down d0, then clears a fixed memory address, then returns.
- `frag_move_rts_9`: Short code fragment that copies an address to a fixed memory address, then returns.
- `frag_move_rts_10`: Short code fragment that copies an address to a fixed memory address, then returns.
- `frag_move_rts_11`: Short code fragment that copies an address to a fixed memory address, then returns.
- `initialize_audio_channels`: Stores the base address of a chip data structure at offset 952, scans 128 bytes to find the highest value, then builds a table of 30 pointers into per-channel audio blocks spaced by a stride read from offset 42 of that structure.
- `check_wrap_and_update_audio`: Increments a global byte counter and compares it against a threshold byte; if the counter has not exceeded the threshold, returns.
- `update_audio_channel_periods`: Updates four audio channel period values by calling a setup routine for each of the four channels stored at consecutive 16-byte addresses starting at a fixed address, then computes a scroll offset from a global byte index multiplied by 32 plus an addition word, and calls a second routine for each channel with that offset.
- `process_sprite_dma_channel`: Processes a sprite DMA channel structure pointed to by a6: if the slot is empty it allocates one, then combines high nibbles from bytes 0 and 2 of the structure into an 8-bit type index, looks up a 30-byte entry in a table indexed by that value, and populates fields at offsets 4, 8, 14, 16, 18, 19, 36 and 40 with sprite data including position, length and speed.
- `dispatch_scroll_command_nibble`: Calls a setup routine, checks whether the low 12 bits of the word at offset 2 of the structure in a6 are nonzero, then extracts the low nibble of that same word and branches to one of several handlers based on its value (0 through 7, plus 10 and 14).
- `process_joystick_input_and_scroll`: Reads a global mode byte divided by 3 to select an input mode, then extracts nibbles from a byte at offset 3 of the structure in a6.
- `lookup_scroll_threshold_from_table`: Reads the low 12 bits of a word at offset 0 of the structure in a6, multiplies the byte at offset 18 by 74 to index into a table, then scans up to 37 word entries looking for the first entry whose value is greater than or equal to the masked coordinate.
- `update_scroll_position_and_clamp`: Checks whether a pending scroll delta at offset 24 of the structure in a6 is nonzero; if so, it adds or subtracts a byte from offset 23 into the position word at offset 16 depending on a direction flag at offset 22, then clamps the result against the maximum at offset 24 and clears the delta.
- `handle_joystick_scroll_and_zoom`: Processes multiple input axes from fields in the structure pointed to by a6.
- `dispatch_command_nibble`: Calls a setup routine, reads the low nibble of byte 2 of the structure in a6 as a command selector, then branches to one of several handlers (values 9 through 15) or falls through to another routine.
- `dispatch_input_and_configure_dma`: A large dispatch routine that reads the low nibble of a byte at offset 3 of the structure in a6 and branches on its value.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `frag_cmpi_bne_move_bra_bsr_rts`: Short code fragment that compares d3 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address (2 times in a row), then jumps to another point in the code, then calls another routine (2 times in a row), then returns.
- `execute_disk_sector_read_write`: Stores parameters (track, sector count, direction, buffer pointers) into a global structure at a fixed address, validates the total size against 1760 bytes, then computes track and block offsets by dividing by 11.
- `frag_movea_move_cmp_beq_dbra_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then copies 416 to d0, then copies an address to d1, then compares d1 with the memory at a0, then branches if the last result was zero, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `verify_disk_block_markers`: Loops 11 times, calling a verification routine each iteration; if the returned value is at least 11, it stores the word value 65535 into a global table indexed by a track number from offset 0 of the structure in a5 shifted left by one.
- `write_disk_sector_records_with_sync`: Writes disk sector data in a loop controlled by d2, computing a byte offset from d0 and d1 to index into a buffer area at offset 1668 of the structure in a5.
- `blit_mfm_decode_pass_2`: Programs the blitter with source, mask and destination pointers plus a size computed from a sector offset, then waits for the blitter to finish running one bit-mask pass over a track buffer.
- `perform_blitter_loop`: Calculates a value based on two input registers, then enters a loop that calls another routine to perform a blitter copy operation, decrementing a counter until it reaches zero.
- `start_blitter_copy_pass_2`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `verify_disk_data_checksums_and_markers`: Reads data from a buffer referenced through offset 10 of the structure in a5, calls helper routines to scan for markers and compute checksums over blocks of size 1088 bytes.
- `toggle_bit_seven_byte`: Reads a byte from the address in a0, tests bit 0 of the byte at offset minus one from a0, and if that bit is clear also tests bit 6 of the loaded byte; depending on those conditions it either sets or clears bit 7 of the byte and writes the modified value back to the original address.
- `verify_checksum_and_compare`: Reads ten longwords from memory (either directly via a0 or through two subroutine calls), XOR-accumulates the odd-indexed words masked with a fixed address into a checksum, then computes a blit-style hash of the first two longwords and compares both the checksum and the rotated high byte against a word at offset 14 of the structure in a5; returns 0 on match or 27 on mismatch.
- `frag_move_andi_lsl_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then shifts d0 left by 1, then merges d1 into d0, then returns.
- `frag_move_lsr_subq_moveq_eor_dbra_andi_2`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then copies the top of the stack to d2, then returns.
- `frag_move_moveq_sub_lsl_lsr_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 to d1, then loads 16 into d3, then subtracts d2 from d3, then shifts d0 left by d3, then shifts d1 right by d2, then merges d1 into d0, then returns.
- `frag_movem_move_lsr_bsr_rts_2`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `store_masked_bit_pattern_2`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `scan_for_marker_in_buffer`: Scans forward from a0 through a buffer up to an end address computed by adding d0, looking for a word equal to either 43690 or 21845; upon finding one it searches backward through consecutive matching words and compares each against entries in one of two lookup tables, returning the table index if a match is found or minus one otherwise.
- `frag_tst_beq_subq_addq_move_bsr_rts_2`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass_2`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `frag_move_clr_rts_2`: Short code fragment that copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `initialize_disk_transfer`: Calls another routine, and if the zero flag is set, configures custom chip registers including DSKLEN, DSKPTH, ADKCON, DMACON, and INTREQ using values from a structure in a5, then calls another routine.
- `start_disk_write_dma`: When a status bit is set, points the disk DMA pointer at the record buffer, writes the ADKCON control value, enables disk DMA and starts a write with a fixed length word, then calls an unnamed routine.
- `wait_for_disk_interrupt_flag`: Calls a timing routine with a delay value, then tests bit 1 of a word at offset 30 of the structure in a0.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_addq_bclr_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at a5 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `reset_disk_drive_and_poll_status`: Writes 255 to the CIA-B port B register, clears bit 7 of d1, calls a timing routine, then calls another routine with delay value 16000.
- `seek_disk_drive_track`: Reads the current 16-bit track number for the drive selected by the index in a5 from a word table, then steps the disk drive one track at a time toward the target track passed in d2 using a step routine, calling a motor-settle routine if the stored track is negative.
- `poll_disk_drive_ready_signal`: Saves d2, loads 85 into d2 as a retry counter, then tests bit 4 of the CIAA_PRA register.
- `pulse_disk_drive_select_line`: Calls a helper routine that returns a byte in d0 and a status in d1.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 600 to d0, then calls another routine, then returns.
- `frag_bsr_move_btst_beq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then tests bit 2 of d0, then branches if the last result was zero, then returns.
- `write_time_of_day_clock_registers`: Masks all interrupt requests by writing 127 to the CIA interrupt control register, sets bit 7 of the control-B port register, then writes the three bytes of d0 (high, middle, low) as a time-of-day value into consecutive CIA registers; it then clears bit 7 of the control-B register, zeroes the three time-of-day registers, and reads back the interrupt control register before returning.
- `update_port_bit_from_table_flag`: Reads a byte from a global variable as an index, sets all bits in the CIA port-B register except those below bit 7, then clears the bit at position (index plus 3); it uses the same index doubled as an offset into a table of words and if bit 0 of that word is set, it additionally clears bit 2 of the port-B value before returning the result in d0.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_move_moveq_bsr_lsl_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then copies an address to the memory at a3 (advancing a3), then loads 2 into d2, then loads 16 into d3, then calls another routine, then shifts d3 left by 1, then loops back while counting down d2, then returns.
- `read_joystick_direction_bits`: Inverts a byte in d3 to use as a strobe pattern, initializes the CIA port-B register, then loops 32 times: each iteration shifts a result accumulator left by one bit, writes the inverted pattern to port B to clear the latch, reads CIA port A, and if bit 5 is set ORs a 1 into the accumulator; after the loop it inverts the 32-bit result, stores it through the pointer in a3, and restores d3.
- `frag_move_rts_12`: Short code fragment that copies 62612 to a fixed memory address, then returns.
- `frag_jsr_tst_beq_rts_movem_movea`: Short code fragment that calls another routine, then tests d7, then branches if the last result was zero, then returns, then saves registers on the stack, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `decompress_level_data_to_buffer`: Decompresses run-length-encoded data from a source table at 63386 into a destination buffer pointed to by offset 18 of the structure in a5, using a shared decompression helper called repeatedly with varying parameters.
- `check_disk_write_protection_state`: Tests a global variable against a byte at offset 28 of the structure in a5; if they match and bit 2 of the CIA-A peripheral data register is set, it returns.
- `load_position_data_from_table`: Uses an index at offset 4 of the structure pointed to by a5 to look up an entry in a table (each entry is 8 bytes), loading a longword into offset 0 and conditionally storing another longword at offset 14 if that field was zero; it then divides the loaded value by 512 to compute quotient and remainder fields at offsets 6, 8, 10, and 12 of the structure.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `send_byte_to_hardware_port`: Looks up a byte from a table indexed by d0, writes 253 then 133 to the CIA port-B register with two NOP delays between them, then XORs the looked-up byte with 125 and writes the result to port B; it then busy-waits approximately 45056 iterations using a DBRA loop before restoring d0 from the stack and returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_13`: Short code fragment that copies 1 to a fixed memory address, then copies a fixed memory address to a fixed memory address, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_five_screen_strips_with_wait`: Computes a source address by multiplying a global value by 74 and adding an offset, then performs five sequential blit operations each waiting for the blitter to finish via DMACONR bit 14 before setting up BLTAPTH, BLTDPTH, BLTAMOD, BLTDMOD, BLTAFWM, BLTALWM, BLTCON0, BLTCON1, and BLTSIZE registers; each successive blit advances the source by 18056 bytes and the destination by 8928 bytes.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_rts_3`: Short code fragment that clears a fixed memory address (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `blit_four_screen_panels`: Performs four sequential copper-wait-and-BLT blits, each copying a 7820-word block from chip memory at the address in a global pointer (with offsets 0, 4880, 8928, and 13008) to fixed destination addresses spaced 4880 bytes apart, using BLTCON0 2544 for copy mode with full first-and-last-word masks.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `frag_clr_andi_rts`: Short code fragment that clears the memory at an offset from a0, then masks a fixed memory address with 15, then returns.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_indexed_table_offset`: Subtracts 112 from d0 and branches away if negative.
- `return_constant_2`: Returns the constant -1 in d0 to the caller without any other effect.
- `blit_five_blocks_with_wait`: Performs five sequential blitter copies from a fixed source at a fixed address to a destination loaded from a global pointer, each block offset by 4880 bytes from the previous.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_14`: Short code fragment that copies 6 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts_15`: Short code fragment that copies 6 to a fixed memory address, then copies 255 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_clipped_coordinate_byte`: Reads two words from a global structure at a fixed address, adds 16 and 30 respectively to form bounds.
- `frag_cmp_bcc_bcs_moveq_rts`: Short code fragment that compares d2 with d0, then branches if the carry flag is clear, then compares d0 with d3, then branches if the carry flag is set, then loads 1 into d0, then returns.
- `frag_cmp_bcc_bcs_bra`: Short code fragment that compares d2 with d1, then branches if the carry flag is clear, then compares d6 with d4, then branches if the carry flag is clear, then compares d4 with d7, then branches if the carry flag is set, then jumps to another point in the code.
- `frag_cmp_bcc_moveq_rts`: Short code fragment that compares d6 with d5, then branches if the carry flag is clear, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC, then returns.
- `empty_stub_16`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_moveq_move_addq_rts`: Short code fragment that loads 0 into d7, then loads 0 into d6, then copies the memory at a5 to d7, then copies the memory at an offset from a5 to d6, then copies an indexed entry from a4 to the memory at an offset from a5, then copies an indexed entry from a4 to the memory at a5, then adds 2 to a5, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `empty_stub_17`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_clr_rts_3`: Short code fragment that copies 25 to a fixed memory address, then copies an address to a fixed memory address, then copies 100 to a fixed memory address, then clears a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_18`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a0, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `frag_tst_bne_rts_3`: Short code fragment that tests d1, then branches if the last result was not zero, then returns.
- `frag_move_andi_beq_rts_2`: Short code fragment that copies 2 to the memory at an offset from a0 (2 times in a row), then copies d1 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 1 to a fixed memory address, then copies d1 to d0, then masks d0 with 3, then branches if the last result was zero, then copies an address to the memory at an offset from a0, then returns.
- `frag_andi_bne_rts`: Short code fragment that masks d1 with 12, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares d1 with 4, then branches if the last result was zero, then copies an address to the memory at an offset from a0, then returns.
- `frag_move_rts_16`: Short code fragment that copies an address to the memory at an offset from a0, then returns.
- `empty_stub_19`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `check_entity_flags_and_adjust_timer`: Reads a word at offset 2 of the structure in a0, adds 29, and checks whether the result falls between 108 and 138 inclusive.
- `check_adjusted_keycode_dispatch`: Reads a 16-bit value at offset 0 of the structure pointed to by a0, adds 16, then compares it against two groups of six constants each (values 104, 105, 108, 109, 111, 112 and values 470, 471, 474, 475, 478, 479).
- `frag_subq_rts`: Short code fragment that subtracts 2 from the memory at an offset from a0, then returns.
- `frag_addq_rts`: Short code fragment that adds 2 to the memory at an offset from a0, then returns.
- `dispatch_keycode_offset_adjustments`: Reads a 16-bit value from offset 0 of the structure in a0 and compares it against two sets of six constants without any prior addition.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_20`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then copies 4 to a fixed memory address, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0 (3 times in a row), then returns.
- `empty_stub_21`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_eori_tst_movem_rts`: Short code fragment that exclusive-ors 1 into d7, then tests d7, then restores saved registers from the stack, then returns.
