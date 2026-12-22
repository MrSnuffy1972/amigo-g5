# Game 5648 (Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05648). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9605077 top-level bytes in 12 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 87 of 87 named (0 author symbols), 87 of 87 described (8 by rule, 31 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 101 of 101 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1604 of 1626 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3995484 |
| code | 5938 |
| data | 5601959 |
| padding | 1696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 367 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 21 |

## Cases handled

- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 74 of the 101 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121267 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121267 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-deep-nr1): 59 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-nr1): 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf:bootblock

- `boot_load_and_verify_chip_segments`: Sets up an IO request in the structure pointed to by a1 with length 4608 and buffer at chip address an address, then calls AllocMem.

### Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf:bootblock

- `boot_load_and_verify_chip_segments_2`: Sets up an IO request in the structure pointed to by a1 with length 4608 and buffer at chip address an address, then calls AllocMem.

### logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf boot-block load

- `execute_disk_command_dispatch`: Initializes fields in the disk driver structure pointed to by a5 (clearing offsets 0, 1, and 12, setting offset 16 to -1), saves the ADKCONR register value into offset 22 of that structure, then dispatches on a command number in d1 via a chain of comparisons.
- `read_full_track_into_buffer`: Saves registers, calls a setup routine, sets bit 2 on CIAB port B and clears the half-track flag at offset 16 of the structure in a5, then calls a sub-routine to position the head.
- `seek_disk_track_with_retries`: If d0 is non-negative it stores track data, calls two sub-routines to position the head, and returns.
- `search_name_table_for_match`: Compares a 12-character name from a0 against up to 192 sixteen-byte table entries starting at the pointer stored in offset 4 of the structure in a5, stopping at the first full match or at the end of the table.
- `read_sector_blocks_from_track`: Looks up a record from a table indexed by d1, scans a sector map starting at offset 3072 of the structure for a matching byte, and when found adjusts the motor direction bit on CIAB port B and calls sub-routines to seek if the track or half-track flag changed.
- `verify_read_length_match`: Calls two sub-routines to perform disk reads into a buffer computed from offset 166 of a data structure and an index in d1 multiplied by 2052.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header`: Configures the disk controller by writing command words to offsets 158, 126, and 150 of the structure in a6, then fills a buffer with 80 alternating gap words followed by a sync word.
- `step_disk_head_to_target_track`: Compares a target track number in d0 with a current track counter at offset 18 of the structure in a5, returning immediately if they are equal.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `repeat_step_pulses_until_clear`: Loops calling a delay routine and testing bit 4 of CIAA_PRA; while that status bit remains set it pulses the direction, step, and motor-on lines on CIAB port B with delays between each pulse.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf boot-block load

- `execute_disk_command_dispatch_2`: Clears fields at offsets 12, 16, 20, 0, and 1 of the structure in a5, saves the ADKCON register value to offset 22, then dispatches based on the command number in d1 by calling various sub-routines.
- `read_four_track_segments_into_buffer`: Saves registers d0, d1, and a1, calls a setup routine, sets bit 2 on CIAB port B, clears the half-track flag at offset 16 of the structure in a5, then calls another sub-routine.
- `seek_disk_track_with_retries_2`: If the track number in d0 is non-negative, it stores that value plus 3 at offset 2 of the structure in a5 and calls two sub-routines to position the head.
- `search_name_table_for_match_2`: Compares a 12-character name from a0 against up to 192 sixteen-byte table entries starting at the pointer stored in offset 4 of the structure in a5, stopping at the first full match or at the end of the table.
- `read_sector_blocks_from_track_2`: Looks up the record for a track, scans a twelve-slot sector map for the requested sector, updates the half-track flag via CIAB parallel register bit 2 when it changes, then reads blocks of 1024 bytes until the requested amount is consumed.
- `verify_read_length_match_2`: Calls two sub-routines to perform disk reads into a buffer computed from offset 166 of a data structure and an index in d1 multiplied by 2052.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header_2`: Configures the disk controller by writing command words to offsets 158, 126, and 150 of the structure in a6, then fills a buffer with 80 alternating gap words followed by a sync word.
- `step_disk_head_toward_track`: Compares d0 with a word at offset 18 of the structure in a5 and returns if equal, otherwise steps the head one track toward the target by pulsing CIAB port B bits (motor on, step pulse, motor off) with delay calls between each pulse.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `pulse_until_disk_ready_clears`: Calls a delay routine then tests bit 4 of CIAA PRA; while that bit is set it pulses CIAB port B (motor on, step pulse, motor off) with delays between each pulse and loops back.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words_2`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_load_resources`: Calls several setup routines to configure bitplane pointers and display parameters, stores initial values into offsets 36 through 40 of a structure in a5 and offsets 146 through 266 of a structure in a6, checks CIAA_PRA bit 6 for a disk condition, and if set calls additional routines from fixed memory addresses while updating display configuration values.
- `handle_cia_interrupt_request`: Saves registers, reads the CIA-A interrupt control register at offset a fixed address, and tests bit 0; if set it calls a routine through a pointer in a table.
- `swap_bitplane_buffer_pointers`: Toggles a state byte between two frame buffer addresses and writes five buffer pointers into the display list, each stored as a high and a low word and spaced 8800 bytes apart.
- `set_bitplane_pointers_five`: Writes five buffer pointers, stored as high and low words and spaced 8800 bytes apart, into the display list from a fixed start address.
- `set_bitplane_pointers_four`: Writes four buffer pointers, stored as high and low words and spaced 16000 bytes apart, into the display list from a fixed start address.
- `initialize_state_structure_fields`: Stores several constant values into word and longword fields of the structure pointed to by a6, including copying a value from offset 64 of the structure in a5 into offset 84 of the a6 structure.
- `wait_beam_for_screen_updates`: Saves register d1, calls a busy-wait routine on the video beam position, and if the result is nonzero enters a loop that writes the value 399 to offset 384 of the structure in a6, calls another routine, then writes zero to the same offset and calls it again, repeating this cycle for 512 iterations controlled by a dbra.
- `frag_move_bsr_andi_lsr_cmp_bge_dbra_rts`: Short code fragment that copies 1000 to d0, then calls another routine, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 300, then branches if the comparison was greater or equal, then loops back while counting down d0, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `busy_wait_on_beam_position`: Busy-waits on the video beam's vertical position word until a fixed comparison of its high byte is met.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `unpack_iff_body_packbits_variant`: Decompresses the BODY chunk of an IFF file using run-length packing, with a different set of destination pointers and a four-entry table.
- `unpack_lzw_compressed_block`: Decodes an LZW-compressed block by reading control bits from the bit buffer via the refill helper, emitting either literal bytes or back-references to previously written data at the output pointer in a2.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.
- `fill_block_rows_with_word`: Runs sixteen passes and on each pass writes a word value repeatedly across a count of words into a destination buffer, calling routines to produce each value.
- `approach_word_by_nibble_steps`: Compares two 16-bit values nibble by nibble from the low to the high digit, adjusting the first value toward the second by adding or subtracting 1, 16, or 256 at each level until they match.
- `frag_movem_lea_st_move_addq_rte`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then sets the memory at an offset from a5 to all ones, then copies 32 to a fixed memory address, then adds 1 to the memory at an offset from a5, then restores saved registers from the stack, then returns from the exception.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_blt_clr_rts`: Short code fragment that calls frag_clr_tst_beq_rts, then compares the memory at an offset from a5 with 2, then branches if the comparison was less, then clears the memory at an offset from a5, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 250 to d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_disk_command_by_type`: Saves registers, zeroes fields at offsets 2, 3, 14, and 20 of the structure in a5, saves ADKCONR into offset 22, sets offset 18 to -1, then dispatches on a command number in d1 via sequential decrement tests.
- `read_disk_tracks_into_buffer`: Calls a helper to reset state, sets bit 2 on CIAB port B, clears the word at offset 18 of the structure in a5, calls another routine, then reads four tracks sequentially by calling a read routine for each track with incrementing track numbers and advancing the buffer pointer by 1024 bytes, checking an error flag at offset 20 after each read and branching to an error handler if nonzero.
- `retry_disk_seek_with_timeout`: If d0 is non-negative it stores d0 plus 3 into the byte at offset 4 of the structure in a5 and calls two other routines before returning.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_memory_pattern`: Writes hardware register values through a6, fills 80 words with the pattern 43690 followed by one word of 17545 into a buffer from a5 offset 10, then loops five times calling two subroutines while checking for the longword a fixed address at the buffer position; on failure it writes 65531 to a5 offset 20.
- `step_counter_toward_target_via_pulses`: Loops comparing a word at offset 0 of the structure in a5 against d0; when they differ it pulses bits 1, 0, and 0 on CIAB port B with delay calls between each step, then increments or decrements the counter and loops back until the values match.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Calls a helper routine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `merge_odd_even_bit_words_3`: Loops over pairs of source words pointed to by a0, shifting the first word left by one bit, masking even bits from each pair with 21845 and 43690 masks, combining them into one merged word, and writing the result through a1 until d7 iterations are exhausted.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the video beam position word at offset 6 of the structure in a6 changes the number of times specified in d0, counting each change as one scanline of raster time before returning.
