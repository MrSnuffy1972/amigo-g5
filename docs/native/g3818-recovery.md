# Game 3818 (Gnome Alone): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/03818). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (929956 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 43 raw-word lines |
| Functions named and described | pass, 367 of 367 named (0 author symbols), 367 of 367 described (187 by rule, 145 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3073 of 3076 (99.90%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6816 of 6816 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 35961 |
| code | 25936 |
| data | 793809 |
| padding | 10 |
| unused | 74240 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gnome Alone.adf:bootblock | 1 | 24 | 2 |
| logged disk load from Gnome Alone.adf boot-block load | 1 | 882 | 38 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4019 | 260 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1889 | 65 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- Gnome Alone/Gnome Alone.adf: custom-format (non-DOS) disk, 1613 non-empty blocks: matched against track-loaded segments
- 5 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- Gnome Alone/Gnome Alone.adf: the boot block reads 35840 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- runtime segment an address: 1872 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1199 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 2 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 2 first-run image unit(s) in 1 version group(s); 0 unexecuted gap bytes taken from the RAM snapshot; 3 not decodable
- Gnome Alone/Gnome Alone.adf: 1 logged loads cover 35840 bytes of the image
- Gnome Alone/Gnome Alone.adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.69)
- 1 packed track region(s), 789504 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gnome Alone.adf:bootblock

- `boot_block_init_chip_reboot`: Configures chip-set registers (disk control, interrupt mask, diskette data, pin assignment) via a pointer passed in a1, then calls DoIO to reset the drive.
- `frag_move_jmp`: Short code fragment that copies an address to a fixed memory address, then jumps to another point in the code.

### logged disk load from Gnome Alone.adf boot-block load

- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `decompress_bitstream_data`: Decompresses a bit-packed stream into a destination buffer using a variable-length coding scheme, reading literal bytes or back-references with offset and length decoded from the stream via the bit reader.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
- `frag_cmpi_bne_move_bra_movem_bsr_rts`: Short code fragment that compares d3 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address (2 times in a row), then jumps to another point in the code, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then calls another routine, then returns.
- `decode_mfm_sector_loop`: Splits a byte count into sector and offset fields, then loops over the remaining sectors, filling gaps with an alternating-bit pattern and decoding sectors while advancing the sector position.
- `fill_buffer_with_alternating_pattern`: Fills a buffer of 416 longwords with an alternating one-and-zero bit pattern, unless its first longword already holds that pattern.
- `validate_sector_number_retry`: Loops up to 11 times, calling a read routine and then checking whether the returned byte in d0 is below 11.
- `decode_sector_loop_with_checksum`: Loops over a count in d2, computing a destination offset from the start sector in d0 and a running counter in d4 multiplied by 1088.
- `blit_mfm_decode_pass`: Programs the blitter with source, mask and destination pointers plus a size computed from a sector offset, then waits for the blitter to finish running one bit-mask pass over a track buffer.
- `advance_sector_index_wrapping_modulo_11`: Steps a sector index forward by one for each count in d2, wrapping back to zero after reaching eleven.
- `start_blitter_copy_pass`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `verify_disk_track_data_checksums`: Reads a header longword via a helper routine, copies track data into a buffer, then iterates over 11 blocks of 1088 bytes each.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `verify_xor_checksum_and_disk_id`: Reads ten longwords from memory at a0 (or via repeated calls when d2 is nonzero), XOR-accumulates the alternating-bit positions masked with a fixed address, then computes a checksum over the last two longwords using shift and merge helpers.
- `merge_alternating_bit_longwords`: Merges two longwords by keeping the alternating-bit positions of each, shifting the first one left by one bit and OR-ing it with the second.
- `xor_checksum_table`: XORs together the longwords of a table, sized by the count in the data register, then masks the result with an alternating-bit pattern and returns it.
- `shift_longword_pair_bits`: Shifts a longword and the word after it by the same count, then combines the shifted parts into one 32-bit result.
- `run_three_routines_in_sequence`: Calls three unnamed routines in sequence with no other work of its own.
- `store_masked_bit_pattern`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `scan_buffer_for_sync_pattern`: Scans forward through a buffer at a0 up to an end address computed from d0, looking for a 16-bit sync word equal to either 43690 or 21845.
- `frag_tst_beq_subq_addq_move_bsr_rts`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `initialise_control_block_fields`: Writes a DMA control word, a full-width mask, an alternating one-and-zero fill word and clears three further fields in a register block.
- `start_disk_dma_read`: Under a condition from the caller, loads the disk buffer pointer, programs the disk control register for an MFM read, enables disk DMA and starts a read of a fixed length.
- `start_disk_dma_write`: When bit three of a status byte is set, points the disk pointer at a buffer, writes control and DMA words, starts a write of a fixed length and returns the routine's result.
- `wait_disk_transfer_done`: Polls a status word at a fixed offset from a pointer for a fixed number of passes, clears a register at another offset, and returns zero when a flag bit is set or minus one on timeout.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `deselect_drive_bit`: Clears one drive-select bit in the drive port register, with the bit chosen from a stored drive index, and keeps the other port bits unchanged.
- `wait_for_drive_ready_timeout`: Sets all bits in the CIA port-B register, calls a helper routine, then calls another routine with a delay value of 24000.
- `seek_drive_to_track`: Compares the stored track position with the target track, steps the head once for each track of difference, records the new position and returns 0.
- `poll_port_bit_clear_slot`: Polls bit four of a global and, while it stays set, calls a routine up to 85 times.
- `pulse_drive_select_and_motor`: Calls a routine that builds drive-select port bits, then if the result in d1 is non-negative clears both bit 0 and bit 1 of d0 and writes the value to the CIA port-B register.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 1800 to d0.
- `pulse_cia_timer_for_delay`: Sets a busy flag in a global variable, configures CIAA control register A to clear latches and stop the timer, loads a 16-bit delay value into the timer low/high registers, then repeatedly waits for the interrupt flag bit 0 in the CIAA interrupt control register.
- `build_drive_select_bits`: Builds a drive-select port value by clearing the bit chosen from the drive index, clears a second bit when the drive's stored flag is set, and returns the value.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_clr_rts`: Short code fragment that merges 124 into d3, then clears a fixed memory address, then returns.
- `scroll_position_with_wraparound`: Initializes two word fields at offsets 4 and 6 of a structure pointed to by a0, then reads a global scroll position, subtracts 184, adds 32, and stores the result.
- `frag_cmpi_bne_move_lea_moveq_tst_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies 8 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `frag_cmpi_bne_move`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then copies 2 to a fixed memory address.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies 2 to the memory at an offset from a0 (2 times in a row), then copies 1000 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_move_cmpi_beq_rts_lea_bra`: Short code fragment that calls another routine, then copies 24 to a fixed memory address, then compares a fixed memory address with 10, then branches if the last result was zero, then returns, then calls another routine, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `initialize_state_and_branch`: Compares a global word at a fixed address with zero and branches if not equal.
- `frag_clr_move_moveq_tst_rts`: Short code fragment that clears the memory at a0, then copies 4 to a fixed memory address, then loads 1 into d0, then tests d0, then returns.
- `frag_moveq_cmpi_bne_rts`: Short code fragment that loads 0 into d0, then compares a fixed memory address with 10, then branches if the last result was not zero, then returns.
- `decrement_counter_and_reset_state`: Tests a global counter word; if zero it branches elsewhere.
- `frag_cmpi_bne_lea_bsr_bra`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then calls another routine, then jumps to another point in the code.
- `frag_lea_cmpi_bne_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then compares a fixed memory address with 1, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `tiny_moveq_tst_rts_2`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `process_joyboard_input_state`: Calls two subroutines to obtain a 16-bit value, then masks it with 3 and stores the result as a byte at offset 17 of the structure at global address a fixed address; if the masked value is zero it branches to a separate handler, otherwise it also stores the pointer to that structure into offset 46 of the caller's structure in a0.
- `clear_counter_check_joyboard_state`: Clears the long at offset 46 of the structure in a0, then checks whether the word at offset 2 equals 154 and the long at offset 30 matches a specific constant; on match it increments the word at offset 0 by 13 and branches if that value does not reach 448.
- `write_marker_and_compare_values`: Writes the value 128 to the byte at address a1, advances a1 by 25 bytes, then compares the new byte at that address against three constants: if it equals 1 or 129 it branches forward past the next check, if it equals 0 it also branches forward, otherwise it writes 129 to that byte before falling through.
- `set_byte_and_compare_at_offset_25`: Writes the value 128 to the byte at a1, then advances a1 by 25.
- `frag_move_clr_lea_bsr_tst_bne_addq_bra`: Short code fragment that copies 128 to the memory at a1, then clears a fixed memory address, then loads the address of a fixed memory address into a0, then calls another routine, then tests a fixed memory address, then branches if the last result was not zero, then copies 1 to a fixed memory address, then adds 2 to a fixed memory address, then jumps to another point in the code.
- `decrement_counter_and_set_flag`: Subtracts 13 from the word at offset 0 of the structure in a0, stores the constant a fixed address at offset 34 of that structure, writes 14 to a global word, loads a pointer from a global variable into a1, then tests the byte at (a1) against values 1, 129, and 0.
- `toggle_flag_advance_by_25`: Writes the value 128 to the byte at a1, then advances a1 by 25 bytes.
- `set_byte_and_compare_at_offset_25_2`: Writes the value 128 to the byte at a1, then advances a1 by 25.
- `frag_move_addq_cmpi_beq_bra`: Short code fragment that copies 128 to the memory at a1, then adds 1 to a1, then compares the memory at a1 with 1, then branches if the last result was zero, then compares the memory at a1 with 129, then branches if the last result was zero, then compares the memory at a1 with 0, then branches if the last result was zero, then copies 129 to the memory at a1, then jumps to another point in the code.
- `toggle_entity_flag_after_blit`: Stores 128 at the byte in a1, decrements a1 by 25 and saves the result to a global pointer, clears a global word, then saves all registers and calls a sprite grid blitting routine.
- `frag_move_lea_rts`: Short code fragment that copies 128 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to a fixed memory address, then returns.
- `handle_joyboard_input_cycle`: Checks that the word at offset 2 of the structure in a0 equals 75 and that d7 matches a specific cycle constant; on match it stores a return address into the structure, sets a global flag to 15, and toggles bit 7 of a byte pointed to by a global pointer through three states (0, 1, or 128) at that pointer and two offsets backward.
- `toggle_flag_regress_by_25`: Writes the value 128 to the byte at a1, then moves a1 backward by 25 bytes.
- `patch_sprite_flag_byte`: Stores the value 128 at the byte pointed to by a1, advances a1 by one, then compares the new byte against values 1, 129, and 0.
- `frag_move_lea_clr_movem_bsr_rts`: Short code fragment that copies 128 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to a fixed memory address, then clears a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `increment_cycle_counter_toggle_flag`: Compares d7 against a constant; if equal it tests bit 2 of d1, otherwise it tests bit 2 as well.
- `frag_move_lea_bra`: Short code fragment that copies 128 to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then copies a1 to a fixed memory address, then jumps to another point in the code.
- `increment_counter_cycle_entity_flag`: Tests bit 3 of d1 and exits if clear.
- `initialize_entity_and_scan_table`: Stores 128 at the byte in a1, advances a1 by 25 and saves the result to a global pointer.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a0 (2 times in a row), then returns.
- `check_entity_table_entries`: Loads the addresses of eighteen entity structures spread across two memory regions into a2 and calls a checker subroutine on each one in sequence.
- `frag_tst_beq_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was zero, then returns.
- `frag_cmpi_bne_rts`: Short code fragment that compares the memory at an offset from a2 with an address, then branches if the last result was not zero, then returns.
- `frag_tst_beq_subq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then returns.
- `check_trigger_and_activate_entity`: Reads two coordinate pairs from the structures in a2 and a0, adjusts one by a constant (34 or 3 depending on whether a long at offset 30 of the structure in a0 equals a specific value), then tests whether the first pair lies within a horizontal window of the second and the adjusted second lies within a vertical window.
- `frag_movem_lea_clr_move_andi_beq_moveq`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then loads the address of a fixed memory address into a1, then copies the memory at an offset from a1 to d1, then masks d1 with 1, then branches if the last result was zero, then loads 250 into d0, then jumps to another point in the code.
- `offset_position_and_check_objects`: Copies the horizontal coordinate from offset 4 of the structure in a0 plus 12 into offset 4 of the structure in a1.
- `test_object_rectangle_overlap`: Reads 16-bit coordinates from offsets 4 and 6 of two structures in a0 and a1, adds 2 to the a0 values, then checks whether the a1 position falls within a bounding box of width 24 and height 16 around the adjusted a0 position.
- `frag_tst_beq_rts_2`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_move_rts`: Short code fragment that copies an address to the memory at an offset from a0, then copies 0 to a fixed memory address, then returns.
- `clamp_scroll_relative_position`: Subtracts a global horizontal scroll value from the word at offset 0 of the structure in a0, adds 32, and checks whether the result is between 0 and 159 inclusive; if so it stores the result at offset 4.
- `toggle_animation_direction_flags`: Loads the address of a structure at a fixed location and returns immediately if a global flag equals 1.
- `frag_lea_move_clr_moveq_tst_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 3 to a fixed memory address, then copies 1 to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `check_entity_proximity_trigger`: Returns unless a global state equals 1 and another flag is not set.
- `check_entity_proximity_trigger_2`: Returns unless a global state word equals 1 and a flag byte at offset 56 of the structure at a fixed address is zero.
- `spawn_entity_on_timer_expiry`: Checks a byte at offset 56 of the structure pointed to by a0 and returns if nonzero, then decrements a global countdown variable and resets it to 145 when it reaches zero.
- `process_entity_list_reload_timer`: Calls a collision-response routine ten times for structures spaced 58 bytes apart starting from a fixed address.
- `process_entity_collision_response`: Returns if byte 28 of the structure in a0 is nonzero.
- `initialize_entity_group_positions`: Returns unless a global word equals 4.
- `frag_move_clr_add_sub_eori_addi_rts`: Short code fragment that copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies d0 to the memory at an offset from a0, then adds d2 to d1, then copies d1 to the memory at an offset from a0, then subtracts d2 from d1, then exclusive-ors 20 into d2, then adds 32 to d0, then returns.
- `frag_cmpi_beq_rts`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_move_moveq_tst_rts`: Short code fragment that copies an address to a fixed memory address, then loads 1 into d0, then tests d0, then returns.
- `frag_cmpi_beq_rts_2`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was zero, then returns.
- `frag_lea_andi_move_moveq_tst_rts`: Short code fragment that loads the address of a fixed memory address into a3, then masks the memory at an offset from a3 with 3, then copies an address to the memory at an offset from a3, then loads 1 into d0, then tests d0, then returns.
- `compute_difficulty_score_threshold`: Decrements a global countdown word and returns unless it reaches zero, in which case it reloads the counter with 50.
- `process_sprite_animation_frames`: Reads a global counter, halves it, and uses the result to select between two different helper routines called three times each in a loop.
- `frag_move_add_cmpi_bcc_rts`: Short code fragment that copies a fixed memory address to d1, then adds d0 to d1, then compares d1 with 75, then branches if the carry flag is clear, then copies d1 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies 74 to a fixed memory address, then returns.
- `frag_move_sub_bmi_beq_rts_clr_bra`: Short code fragment that copies a fixed memory address to d1, then subtracts d0 from d1, then branches if the last result was negative, then branches if the last result was zero, then copies d1 to a fixed memory address, then returns, then clears a fixed memory address (2 times in a row), then jumps to another point in the code.
- `decrement_timer_and_trigger_action`: Checks a global variable at offset a fixed address for value 1 or 2, returning if neither matches.
- `frag_clr_move_tst_rts`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then returns.
- `frag_clr_lea_move_moveq_tst_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `cycle_through_animation_states`: Decrements a global timer and returns if nonzero.
- `frag_roxr_lea_cmpi_beq_rts`: Short code fragment that rotates d0 right through the extend flag by 6, then loads the address of a fixed memory address into a1, then compares the memory at an offset from a1 with 4, then branches if the last result was zero, then returns.
- `frag_clr_move_lea_rts`: Short code fragment that clears a fixed memory address, then copies 11 to a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then returns.
- `frag_lea_tst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then clears a fixed memory address, then returns.
- `frag_ori_cmpa_clr_move_rts`: Short code fragment that merges 0 into the memory at a3, then compares a1 with 16889, then merges 52 into d2, then clears the memory at an offset from a0, then copies an address to the memory at an offset from a0, then copies 12 to a fixed memory address, then returns.
- `frag_cmpi_bne_rts_2`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_lea_rts_2`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then returns.
- `frag_cmpi_bne_rts_3`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `frag_tst_bne_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_lea_rts_3`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then returns.
- `frag_cmpi_bne_rts_4`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `frag_tst_bne_rts_3`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_lea_rts_4`: Short code fragment that copies 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies 1 to the memory at an offset from a0, then returns.
- `frag_tst_bne_rts_4`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_cmpi_bcs_movea_tst_bne_rts`: Short code fragment that compares a fixed memory address with 15, then branches if the carry flag is set, then copies a fixed memory address to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_clr_movea_move_rts`: Short code fragment that clears the memory at an offset from a0, then clears a fixed memory address (2 times in a row), then copies the memory at an offset from a0 to a1, then copies 1 to the memory at an offset from a0 (2 times in a row), then clears the memory at an offset from a1, then returns.
- `frag_clr_rts_2`: Short code fragment that clears a fixed memory address, then returns.
- `frag_bclr_ori_clr_rts`: Short code fragment that clears bit d3 of an indexed entry from a0, then merges 0 into a fixed memory address, then clears a fixed memory address (2 times in a row), then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares the memory at an offset from a0 with 255, then branches if the last result was zero, then copies 2 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 0 to a fixed memory address, then returns.
- `frag_move_rts_4`: Short code fragment that copies 1 to a fixed memory address, then copies 1 to the memory at an offset from a0, then returns.
- `tick_countdown_timer_with_state_check`: Returns immediately if a global variable equals 3 or 4.
- `frag_move_rts_5`: Short code fragment that copies 1 to a fixed memory address, then returns.
- `frag_move_rts_6`: Short code fragment that copies 2 to a fixed memory address, then returns.
- `frag_move_rts_7`: Short code fragment that copies 4 to a fixed memory address, then returns.
- `frag_move_rts_8`: Short code fragment that copies 5 to a fixed memory address, then returns.
- `frag_move_rts_9`: Short code fragment that copies 6 to a fixed memory address, then returns.
- `frag_lea_tst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_clr_move_tst_rts_2`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then tests a fixed memory address, then returns.
- `frag_tst_bne_rts_5`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts_5`: Short code fragment that compares a fixed memory address with 4, then branches if the last result was not zero, then returns.
- `frag_cmpi_bne_rts_6`: Short code fragment that compares a fixed memory address with 6, then branches if the last result was not zero, then returns.
- `initialize_level_data_structures`: Stores a code address into a global pointer, sets several global words to constants (5, 1, 1), clears bytes at offsets 17 of one structure and 56 of another, then conditionally writes coordinate-like word values (65/45 or 66/55) depending on whether a mode variable equals 2.
- `frag_move_bra`: Short code fragment that copies 2 to a fixed memory address, then copies 65 to the memory at an offset from a0, then copies 25 to the memory at an offset from a0, then copies 68 to the memory at an offset from a1, then copies 35 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_tst_rts`: Short code fragment that tests a fixed memory address, then returns.
- `frag_ori_bsr_cmpi_beq_rts`: Short code fragment that merges 2 into the memory at an offset from a0, then calls another routine, then compares the memory at an offset from a1 with 4, then branches if the last result was zero, then returns.
- `frag_clr_move_lea_rts_2`: Short code fragment that clears a fixed memory address, then copies 14 to a fixed memory address, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then returns.
- `frag_lea_cmpi_beq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then compares the memory at an offset from a1 with 5, then branches if the last result was zero, then jumps to another point in the code.
- `frag_bsr_tst_bne_rts`: Short code fragment that calls another routine, then tests the memory at an offset from a1, then branches if the last result was not zero, then returns.
- `frag_lea_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then clears a fixed memory address, then returns.
- `clear_entity_flag_under_conditions`: Tests three global variables in sequence: one must equal 1, another byte must equal 1, and a third word must equal 6.
- `tiny_moveq_tst_rts_3`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_move_rts_10`: Short code fragment that copies an address to a fixed memory address, then returns.
- `clear_flag_when_conditions_met`: Loads a base address into a0, checks that the byte at offset 56 is nonzero and that three separate global bytes (at offsets a fixed address, a fixed address, a fixed address) all equal 1.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_clr_rts`: Short code fragment that copies an address to a fixed memory address, then clears a fixed memory address, then returns.
- `frag_clr_tst_bne_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was not zero, then tests a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_clr_move_rts_2`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address, then returns.
- `frag_clr_move_rts_3`: Short code fragment that clears a fixed memory address, then copies 1 to a fixed memory address (2 times in a row), then returns.
- `frag_move_subq_rts`: Short code fragment that copies a fixed memory address to the memory at an offset from a0, then subtracts 8 from the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then returns.
- `frag_lea_tst_beq_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_lea_tst_beq_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns.
- `frag_lea_eori_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then exclusive-ors 1 into the memory at an offset from a0, then clears a fixed memory address, then returns.
- `frag_movea_move_clr_rts`: Short code fragment that copies a fixed memory address to a0, then copies 4 to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears a fixed memory address, then returns.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `check_flags_and_loop_entity_fields`: Compares a global word with zero and a byte at a fixed address with 1, branching past the rest if either check fails.
- `find_nearest_table_entry_spawn_entity`: Stores a0 into a global pointer, reads coordinates from an entity structure, then loops over 45 entries in a table at a fixed address computing Manhattan distance to each.
- `frag_movea_move_bra`: Short code fragment that copies a1 to a6, then copies d5 to d6, then jumps to another point in the code.
- `find_nearest_entity_and_link`: Checks a global word for zero and a byte at a fixed address for one, then loops up to 12 times over a table of pointers in a1, dereferencing each entry and testing byte offset 6 for zero.
- `find_nearest_table_entry_and_copy`: Stores the pointer in a0 to a global variable, reads coordinates from a fixed table at address a fixed address, then loops 12 times over an entry table starting at a fixed address (stride 4 bytes), computing the absolute Manhattan distance from the current position to each entry and tracking the minimum.
- `frag_movea_move_bra_2`: Short code fragment that copies a1 to a6, then copies d5 to d6, then jumps to another point in the code.
- `scan_entity_table_for_activation`: Decrements a global timer and returns if nonzero, otherwise resets it to 1000.
- `convert_coordinates_to_grid_cell`: Reads two word values from offsets 0 and 2 of a structure, adds constants (8 and 28) then subtracts bounds (129 and 77), returning if either result is negative.
- `tiny_moveq_tst_rts_4`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_movea_addi_move_rts`: Short code fragment that copies the top of the stack to a0, then adds 100 to d0, then copies d0 to the memory at an offset from a0, then returns.
- `frag_lea_bsr`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then loads the address of a fixed memory address into a0.
- `toggle_direction_and_check_proximity`: Returns immediately if byte 56 of the structure in a0 is nonzero.
- `frag_clr_move_tst_rts_3`: Short code fragment that clears a fixed memory address, then copies 10000 to a fixed memory address, then tests a fixed memory address, then returns.
- `initialize_entity_slot_array`: Loads a base address into a0 and loops 40 times with a stride of 20 bytes.
- `initialize_entity_table_entries`: Loops over 11 pointers in a global table, and for each entry whose byte at offset 6 is zero, writes 1 to bytes at offsets 7 and 8.
- `iterate_entity_tables_by_state`: Returns immediately if a global variable equals 1 or 2.
- `process_entity_collision_response_2`: Checks early-exit conditions on the structure in a0 (bytes at offsets 2 and 3, a word counter at offset 5, and a function pointer at offset 6), then calls that function pointer.
- `frag_clr_moveq_bsr_tst_rts`: Short code fragment that clears the memory at a0, then loads 10 into d0, then calls another routine (2 times in a row), then loads 1 into d0, then tests d0, then returns.
- `frag_clr_moveq_bra`: Short code fragment that clears the memory at a0, then loads 10 into d0, then jumps to another point in the code.
- `initialize_game_state_and_hardware`: Calls another routine to disable DMA and clear interrupts, then writes COP1LCH to address a fixed address+128 (decimal) and triggers COPJMP1 by writing zero to offset 136.
- `read_joy1_port_and_fire_button`: Reads the JOY1DAT register and detects direction changes by XORing with a one-bit-shifted copy to set directional bits (4 for right, 8 for down) in d0.
- `read_joystick_input_state`: Returns immediately if a global flag is nonzero.
- `periodically_activate_map_grid_cells`: Returns immediately if a global word equals 1 or 2, otherwise increments that word and returns unless it reaches 2500, at which point it clears the counter.
- `blit_sprite_grid_from_map_table`: Loads a pointer to an 8-by-25 byte map table and iterates over it with two nested loops (8 rows of 24 columns).
- `blit_four_sprite_rows_via_copper`: Computes a chip-memory source address from parameters in d0 and d1, then performs four sequential blits using the Amiga blitter.
- `frag_cmpi_beq_rts_3`: Short code fragment that compares a fixed memory address with 10, then branches if the last result was zero, then returns.
- `copy_sprite_descriptor_pairs`: Stores 50 into a global word, then repeatedly loads a source address in a0 and destination address in a1 from successive fixed memory locations spaced 62 bytes apart, calling another routine ten times to copy each pair.
- `frag_tst_bne_rts_6`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then returns.
- `frag_clr_move_rts_4`: Short code fragment that clears the memory at an offset from a0, then copies a1 to the memory at an offset from a0, then clears the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 2 to the memory at an offset from a0, then returns.
- `set_entity_active_flags`: Writes the value 1 as a single byte to ten fixed memory locations spaced approximately 54 bytes apart, activating corresponding entity structures.
- `initialize_entity_structures_sequentially`: Loads the addresses of ten entity structures spaced approximately 58 bytes apart starting at a fixed chip memory location, and calls another routine on each one in sequence to initialize them.
- `update_entity_animation_state`: Returns if byte at offset 56 of the structure in a0 is already set.
- `advance_multi_phase_state_machine`: Reads two global state variables to select a branch; decrements a countdown timer and when it reaches zero resets it and advances a phase index stored at offset 40 of an entity structure, cycling through values one through three.
- `frag_cmpi_bne_clr_lea_move_moveq_tst_rt`: Short code fragment that compares a fixed memory address with 0, then branches if the last result was not zero, then clears a fixed memory address, then loads the address of a fixed memory address into a0, then copies an address to the memory at an offset from a0, then loads 1 into d0, then tests d0, then returns.
- `tiny_moveq_tst_rts_5`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `copy_entity_position_with_offset`: Copies a byte from offset 17 of a source entity structure to the same offset in a destination structure, toggles a global parity word, then computes a horizontal position by adding 18 and the parity value to the source's offset-6 field.
- `compute_linked_entity_position`: Compares d0 against 8; if equal it branches elsewhere.
- `frag_move_subi_sub_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 10 from d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `frag_move_add_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds a fixed memory address to d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then returns.
- `select_entity_action_pointer`: Loads a fixed structure address into a0 and returns if byte at offset 56 is nonzero.
- `initialize_scene_from_saved_state`: Returns if a global word at a fixed address is zero.
- `validate_input_and_clamp_coordinates`: Returns immediately unless the input word in d0 is between 1 and 6 inclusive.
- `frag_lea_bra_4`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `blit_entity_sprites_via_copper`: Reads a global index, decrements by 1, multiplies by 130 to compute a source offset into a sprite data area pointed to by a0.
- `frag_subq_beq_rts_move_bra`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then copies 32000 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bne_move_tst_rts`: Short code fragment that compares a fixed memory address with 5, then branches if the last result was not zero, then copies 32000 to a fixed memory address, then tests a fixed memory address, then returns.
- `tiny_moveq_tst_rts_6`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_sub_lea_bsr_moveq_bra`: Short code fragment that subtracts d2 from d6, then loads the address of a fixed memory address into a0, then calls another routine, then loads 70 into d0, then jumps to another point in the code.
- `frag_cmpi_bne_rts_lea_clr`: Short code fragment that compares a fixed memory address with 21, then branches if the last result was not zero, then returns, then loads the address of a fixed memory address into a0, then clears the memory at an offset from a0, then returns.
- `copy_entity_from_source_struct`: Reads a source entity structure pointed to by a1, validates its x and y coordinates against bounds (x in 118-432, y in 32-175), then copies position fields with offsets adjusted by plus or minus 10 or 20 depending on a direction flag at offset 16 of the source.
- `frag_clr_cmpi_beq_move_bra`: Short code fragment that clears the memory at an offset from a0, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then copies an address to the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then copies 255 to the memory at an offset from a0, then clears a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_beq_rts_moveq_bsr_jmp`: Short code fragment that compares a fixed memory address with 25, then branches if the last result was zero, then returns, then loads 1 into d0, then calls another routine, then jumps to another point in the code.
- `decrement_timer_or_initialize_entities`: Tests a global word; if nonzero, decrements it by one and returns.
- `frag_move_rts_11`: Short code fragment that copies an address to a fixed memory address (4 times in a row), then copies 1 to a fixed memory address, then returns.
- `update_entity_collision_and_animation`: Calls three sub-routines, then checks a flag byte at offset 56 of an entity structure and returns if set.
- `frag_lea_bra_5`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `update_entity_collision_and_facing`: Operates on the entity structure at a fixed address in a0.
- `update_second_entity_collision_facing`: Operates on a different entity structure at a fixed address in a0, nearly identical to R3 but only XORs bits 2-3 (mask 3) into the facing byte at offset 17 based on the byte at offset 18, without the additional mask-c and mask-4 checks.
- `frag_move_clr_moveq_tst_rts`: Short code fragment that copies 5 to a fixed memory address, then clears a fixed memory address, then loads 1 into d0, then tests d0, then returns.
- `tiny_moveq_tst_rts_7`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `frag_move_clr_bra`: Short code fragment that copies 1 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `store_constants_to_globals`: Stores zero into one global variable, stores four into another global variable, loads 1 into d0, tests d0, and returns.
- `advance_dialogue_line_from_table`: Decrements a global line counter and returns if it is still nonzero; otherwise advances a pointer past the current null-terminated string, reads the next byte as an index, stores it in a global variable, shifts it left by 2, and loads a longword from a lookup table into the counter to set the duration for the next line.
- `manage_entity_state_transitions`: Checks two global words for specific values (1 and 6) before proceeding.
- `manage_directional_state_machine`: Tests a global word counter: if zero it compares two global coordinate values against globals at offsets from a base address to build a direction byte (values 1 or 2, ORed with 4 or 8), stores it to a global byte, and sets the counter to 100.
- `frag_move_addi_rts`: Short code fragment that copies a fixed memory address to d0, then adds 10 to d0, then copies d0 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then copies a fixed memory address to d0, then adds 10 to d0, then copies d0 to the memory at an offset from a0, then copies a fixed memory address to the memory at an offset from a0, then returns.
- `initialize_entity_positions_and_copy_data`: In its first path, reads four global words and writes them with offsets of 5 or 10 added into the four position fields at offsets 0, 2, 4, and 6 of the structure in a0.
- `initialize_entity_positions_on_timer`: Returns unless a global word equals 0 or 1, then requires another global word to equal 1.
- `initialize_entity_with_random_position`: Checks a byte at offset 56 of the structure in a0; if zero, returns immediately.
- `process_six_entities_in_sequence`: Loads the addresses of six entity structures spaced 58 bytes apart starting at a fixed chip memory address and calls another routine on each one in order, then returns.
- `update_entity_proximity_and_facing`: Operates on an entity structure in a0.
- `install_interrupt_handlers_and_enable`: Writes 32767 to DMACON (a fixed address), INTENA (a fixed address), and INTREQ (a fixed address) to disable DMA and clear all interrupts.
- `handle_copper_interrupts`: Reads the interrupt request register and checks for three interrupt sources.
- `copy_entity_fields_to_target_struct`: Loads two fixed addresses into a0 and a1, copies the byte at offset 17 from the source in a0 to offset 17 of the destination in a1, reads the word at offset 6 of the source, subtracts 4, and stores it at offset 6 of the destination, then copies the word at offset 4 from source to destination.
- `frag_cmpi_bcc_bra`: Short code fragment that compares a fixed memory address with 60, then branches if the carry flag is clear, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 31, then branches if the last result was zero, then returns.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `copy_entity_data_with_direction_check`: Loads three fixed addresses into a0, a1, and a2, copies the byte at offset 17 from the source in a0 to offset 17 of the destination in a1, reads the word at offset 6 of the source, adds 7, and stores it at offset 6 of the destination.
- `frag_cmpi_beq_move_addi_rts`: Short code fragment that compares d0 with 8, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then compares d0 with 1, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then adds 9 to d0, then copies d0 to the memory at an offset from a1, then copies 1 to the memory at an offset from a2, then returns.
- `frag_move_addq_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 4 to d0, then copies d0 to the memory at an offset from a1, then copies 2 to the memory at an offset from a2, then returns.
- `frag_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then adds 3 to d0, then copies d0 to the memory at an offset from a1, then clears the memory at an offset from a2, then returns.
- `update_ride_position_and_direction`: Validates a ride structure pointer, checks a frame counter threshold and a status flag bit 4, then adjusts a horizontal position by plus or minus 16 based on direction bits (masked with 3) from the source structure.
- `frag_lea_tst_beq_rts_subq_move`: Short code fragment that loads the address of a fixed memory address into a0, then tests the memory at an offset from a0, then branches if the last result was zero, then returns, then subtracts 1 from a fixed memory address, then branches if the last result was zero, then returns, then copies 1 to the memory at an offset from a0, then returns.
- `conditionally_reset_linked_pointers`: If a global word at offset 48 in another segment is zero, clears a global byte and stores two absolute addresses into fields at offsets 34 and 46 of structures pointed to by a0, then returns one.
- `tiny_moveq_tst_rts_8`: Small routine of 3 instructions that loads 0 into d0, then tests d0, then returns.
- `toggle_direction_and_set_coordinates`: Loads two structures into a0 and a1, checks a word at offset 14 of a0, toggles bit 0 of a global word if nonzero, then adds 14 plus the global value to a coordinate from offset 6 of a0 and writes it to offset 6 of a1.
- `frag_move_subq_sub_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts 4 from d0, then subtracts a fixed memory address from d0, then copies d0 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 1 to the memory at an offset from a1, then returns.
- `frag_clr_rts_3`: Short code fragment that clears the memory at an offset from a1 (2 times in a row), then returns.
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
- `frag_movem_lea_bsr_rts_4`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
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
- `frag_movem_lea_bsr_rts_15`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_16`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_17`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then copies 214 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_18`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_19`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_20`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns, then saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_21`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_22`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_23`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_lea_bsr_rts_24`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then calls another routine, then restores saved registers from the stack, then returns.
- `write_blitter_display_registers`: Updates a global word by ORing it with the value at offset 12 of the structure in a0, then selects one of four register offset groups based on whether that offset equals 1, 2, 4, or none.
- `load_and_decompress_level_data`: Reads a word at offset 12 of the structure in a0 to select between four chip-memory base addresses (chip RAM or the range a fixed address) and writes an audio sample pointer and length into one of three audio channel register sets.
- `frag_lea_moveq_move_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a2, then loads the address of a location in the code into a3, then loads 15 into d0, then copies the memory at a1 to the memory at a2, then copies the memory at a1 (advancing a1) to the memory at a3, then adds 4 to a2, then adds 4 to a3, then loops back while counting down d0, then returns.
- `copy_words_to_two_tables`: Loops 16 times, copying the word pointed to by a1 into two separate destination tables addressed via PC-relative lea instructions, advancing each destination pointer by 4 bytes and the source pointer by 2 bytes per iteration.
- `frag_cmp_beq_addq_bra_rts`: Short code fragment that compares d0 with the memory at a0, then branches if the last result was zero, then adds 2 to a0, then jumps to another point in the code, then adds 8 to a0, then returns.
- `toggle_cop1_load_height`: Reads a global variable and compares it against 88416; if equal, stores an address into the variable and selects one COP1 instruction table address, otherwise stores 88416 back and selects the other table address.
- `frag_movea_lea_move_dbra_rts`: Short code fragment that copies a fixed memory address to a0, then loads the address of a fixed memory address into a1, then copies 7999 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `apply_xor_rle_decode_patches`: Iterates over 4 groups indexed by a counter in d1, using two pointer tables in a2 and a3 to locate source data and destination buffers.
- `decode_rle_block_data`: Decodes RLE-compressed byte data from a source buffer into a table of 200 entries, each pointed to by a pointer in an array indexed through a2.
- `decompress_run_length_bit_stream`: Reads a packed bit stream using a refill routine to fetch new longwords when bits are exhausted, decoding variable-length run codes: short runs copy literal bytes backward from the output buffer, while longer runs read additional bits for count and distance then copy repeated bytes.
- `frag_bne_rts`: Short code fragment that branches if the last result was not zero, then returns.
- `bk_refill_bit_buffer_2`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `count_set_bits_in_bitmask`: Counts the number of set bits in a 32-bit bitmask stored at the address in a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_words_from_definition_table`: Looks up an entry in a table indexed by d0 multiplied by 10, checks two flag bytes at offsets 0 and 1 of that entry, and if the second flag is not set and the first equals 1, copies half of the longword at offset 2 (as word count) worth of 16-bit words from a source address formed by adding offset 6 to a global base into the buffer pointed to by a1.
- `detect_and_record_chip_memory_ranges`: Writes 32767 to DMACON, INTENA, and INTREQ to enable all DMA channels and interrupts, raises the software interrupt priority to 7, then calls a validation routine on three pairs of chip memory address ranges (zero to two megabytes, twelve megabytes to twenty-two megabytes, and ten megabytes to sixteen megabytes), storing the validated start and end addresses into a table at offsets zero through 28.
- `validate_chip_memory_blocks`: Performs a read-write-read validation test on chip memory blocks spaced 4096 bytes apart starting from the address in a0.
- `initialize_dma_blist_and_registers`: Sets up DMA control registers in the structure pointed to by a5 and writes blitter list entries at two chip memory addresses separated by a fixed address bytes.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `check_chip_memory_sizes_and_clear`: Loads the address of a fixed global variable into a0 and compares three longwords at offsets 20, 28, and 4 from that address against constants a fixed address, a fixed address, and a fixed address using unsigned branch-if-higher-or-equal.
- `frag_lea_move_cmpi_bne_dbra_clr_rts`: Short code fragment that loads the address of a fixed memory address into a1, then loads the address of a fixed memory address into a0, then copies 3 to d0, then copies an address to the memory at a1 (advancing a1), then compares the memory at a0 (advancing a0) with an address, then branches if the last result was not zero, then loops back while counting down d0, then clears a fixed memory address, then returns.
- `frag_move_rts_12`: Short code fragment that copies an address to a fixed memory address, then returns.
- `frag_move_rts_13`: Short code fragment that copies an address to a fixed memory address, then returns.
- `frag_move_rts_14`: Short code fragment that copies an address to a fixed memory address, then returns.
- `increment_frame_counter_check_flag`: Saves registers d0-d4 and a0-a6 to the stack, increments a global byte counter at a fixed address, then compares it against a threshold byte; if the counter exceeds the threshold it clears the counter.
- `update_audio_channel_periods`: Updates four audio channel period values by calling a setup routine for each channel at fixed memory addresses, then reads a global index to select from a table of entries (each 72 bytes), computes a byte offset multiplied by 32 plus a base value, clears a related word, and calls an update routine for each of the four channels.
- `initialize_entity_from_template`: Computes a combined type index from high nibbles of two bytes in an entity structure, then populates the entity's graphics pointer, dimensions, position, and scroll offsets from a template table indexed by that value.
- `dispatch_entity_action_by_type_3`: Calls another routine, then reads a 12-bit type field at offset 2 of the structure in a6; if zero it copies a word from offset 16 to offset 6 of the structure in a5 and returns.
- `adjust_scroll_position_with_clamping`: Copies a word from offset 16 of the structure in a6 to offset 6 of the structure in a5.
- `search_sorted_table_for_coordinate`: Masks the word at offset 0 of the structure in a6 to 12 bits, then uses byte 18 multiplied by 74 as an index into a table to scan up to 37 entries (stride 2) for the first value greater than or equal to the masked coordinate.
- `update_scroll_position_from_input`: Tests a word at offset 24 of the structure in a6; if zero it skips ahead.
- `compute_scroll_offset_from_input`: Reads a direction byte at offset 27 of the structure in a6, looks up a magnitude from a table indexed by bits shifted right by 2, scales it by a speed nibble at offset 26 via multiply and shift, then adds or subtracts the result from the horizontal position at offset 16 of the structure in a5 depending on the sign bit.
- `dispatch_entity_action_by_type_2`: Reads the low nibble of a type byte at offset 2 of the structure in a6 to select one of several action paths, each using the high or low nibble of a parameter byte at offset 3.
- `dispatch_entity_action_by_type`: A large multi-path routine that reads the low nibble of a byte at offset 3 of the structure in a6 to determine an action type.
- `clear_sprite_entry`: The routine reads a nibble from a byte in a structure, uses it as an index into a global table and adds the result to another byte in the same structure.
- `frag_cmpi_bne_move_bra_bsr_rts`: Short code fragment that compares d3 with an address, then branches if the last result was not zero, then copies an address to a fixed memory address (2 times in a row), then jumps to another point in the code, then calls another routine (2 times in a row), then returns.
- `execute_disk_sector_read_write`: Stores parameters (track, sector count, direction, buffer pointers) into a global structure at a fixed address, validates the total size against 1760 bytes, then computes track and block offsets by dividing by 11.
- `frag_movea_move_cmp_beq_dbra_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then copies 416 to d0, then copies an address to d1, then compares d1 with the memory at a0, then branches if the last result was zero, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `verify_disk_block_markers`: Loops 11 times, calling a verification routine each iteration; if the returned value is at least 11, it stores the word value 65535 into a global table indexed by a track number from offset 0 of the structure in a5.
- `write_disk_sector_records_with_sync`: Writes disk sector data in a loop controlled by d2, computing a byte offset from d0 and d1 to index into a buffer area at offset 1668 of the structure in a5.
- `blit_mfm_decode_pass_2`: Programs the blitter with source, mask and destination pointers plus a size computed from a sector offset, then waits for the blitter to finish running one bit-mask pass over a track buffer.
- `blit_data_to_disk_buffer_slots`: Copies 512-byte blocks from a source buffer in a3 into disk buffer slots indexed by a computed position within an 11-slot ring.
- `start_blitter_copy_pass_2`: Computes three blitter pointer values from its input and an offset, programs the blitter control and size registers, and then calls a routine.
- `verify_disk_track_data_blocks`: Loads a buffer pointer from offset 10 of a global structure, reads header data via a helper routine, then iterates over 11 blocks of 1088 bytes each within the buffer.
- `toggle_mfm_flux_bit_in_byte`: Reads a byte from the address in a0 and tests bit 0 of the preceding byte.
- `verify_disk_data_checksum_and_sync`: Reads 10 longwords from memory (either directly from a0 or via a helper routine when d2 is nonzero), accumulates an XOR checksum of their alternating-bit patterns masked with a fixed address, then calls two helper routines to merge and shift pairs of longwords.
- `merge_alternating_bit_longwords_2`: Merges two longwords by keeping the alternating-bit positions of each, shifting the first one left by one bit and OR-ing it with the second.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then masks d0 with an address, then copies the top of the stack to d2, then returns.
- `shift_longword_pair_bits_2`: Shifts a longword and the word after it by the same count, then combines the shifted parts into one 32-bit result.
- `run_three_routines_in_sequence_2`: Calls three unnamed routines in sequence with no other work of its own.
- `store_masked_bit_pattern_2`: Builds a masked bit pattern from the input value by inverting the alternating-bit mask and combining it with the input's high bits, then stores it in a longword.
- `scan_buffer_for_sync_markers`: Scans forward through a word-aligned buffer starting at a0 up to an end address computed from d0, looking for 16-bit sync words equal to either 43690 or 21845.
- `frag_tst_beq_subq_addq_move_bsr_rts_2`: Short code fragment that tests d1, then branches if the last result was zero, then subtracts 2 from a1, then adds 2 to d0, then copies the memory at a1 to the stack, then calls another routine, then copies the top of the stack to the memory at a1, then returns.
- `start_blitter_decode_pass_2`: Programs the blitter control, size and pointer registers for a decode pass, using a shifted parameter and a computed size, then calls a routine.
- `initialise_control_block_fields_2`: Writes a DMA control word, a full-width mask, an alternating one-and-zero fill word and clears three further fields in a register block.
- `initialize_disk_transfer`: Calls another routine and if the zero flag is set, configures custom chip registers including DSKLEN, DSKPTH, ADKCON, DMACON, and INTREQ using values from a structure in a5, then calls another routine.
- `start_disk_write_dma`: When a status bit is set, points the disk DMA pointer at the record buffer, writes the ADKCON control value, enables disk DMA and starts a write with a fixed length word, then calls an unnamed routine.
- `wait_for_disk_interrupt_flag`: Calls a timing routine with a delay value, then tests bit 1 of a word at offset 30 of the structure in a0.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_addq_bclr_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at a5 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `reset_disk_drive_and_poll_status`: Writes 255 to the CIA-B port B register at a fixed address, clears bit 7 of d1, calls a timing routine, then calls another routine with delay value 16000.
- `seek_disk_drive_track`: Reads the current 16-bit track number for the drive selected by the index in a5 from a word table, then steps the disk drive one track at a time toward the target track passed in d2 using a step routine, calling a motor-settle routine if the stored track is negative.
- `poll_disk_drive_ready_signal`: Saves d2, loads 85 into d2, then tests bit 4 of the CIAA_PRA register at address a fixed address.
- `pulse_disk_drive_select_line`: Calls a helper routine that returns a byte in d0 and a status in d1.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then copies 600 to d0, then calls another routine, then returns.
- `frag_bsr_move_btst_beq_rts`: Short code fragment that calls another routine, then copies a fixed memory address to d0, then tests bit 2 of d0, then branches if the last result was zero, then returns.
- `write_time_of_day_clock_registers`: Masks all interrupt requests by writing 127 to the CIA interrupt control register, sets bit 7 of the control-B port register, then writes the three bytes of d0 (high, middle, low) as a time-of-day value into consecutive CIA registers.
- `update_port_bit_from_table_flag`: Reads a byte from a global variable as an index, sets all bits in the CIA port-B register except those below bit 7, then clears the bit at position (index + 3).
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_move_moveq_bsr_lsl_dbra_rts`: Short code fragment that loads the address of a location in the code into a3, then copies an address to the memory at a3 (advancing a3), then loads 2 into d2, then loads 16 into d3, then calls another routine, then shifts d3 left by 1, then loops back while counting down d2, then returns.
- `read_joystick_direction_bits`: Inverts a byte in d3 to use as a strobe pattern, initializes the CIA port-B register, then loops 32 times: each iteration shifts a result accumulator left by one bit, writes the inverted pattern to port B to clear the latch, reads CIA port A, and if bit 5 is set ORs a 1 into the accumulator.
- `frag_move_rts_15`: Short code fragment that copies 62612 to a fixed memory address, then returns.
- `frag_jsr_tst_beq_rts_movem_movea`: Short code fragment that calls another routine, then tests d7, then branches if the last result was zero, then returns, then saves registers on the stack, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `decompress_disk_sector_data`: Decompresses data from a 512-byte packed buffer at 63386 into a destination buffer pointed to by offset 18 of the control block in a5, using a byte-oriented RLE-style scheme with literal and repeat-run tokens.
- `check_disk_write_protection_state`: Tests a global variable against a byte at offset 28 of the structure in a5; if they match and bit 2 of the CIA-A peripheral data register is set, it returns.
- `load_position_data_from_table`: Uses an index at offset 4 of the structure pointed to by a5 to look up an entry in a table at 63908 (each entry is 8 bytes), loading a longword into offset 0 and conditionally storing another longword at offset 14 if that field was zero.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `send_byte_to_hardware_port`: Looks up a byte from a table indexed by d0, writes 253 then 133 to the CIA port-B register with two NOP delays between them, then XORs the looked-up byte with 125 and writes the result to port B. It then busy-waits approximately 45056 iterations using a DBRA loop before restoring d0 from the stack and returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
