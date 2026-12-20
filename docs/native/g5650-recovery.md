# Game 5650 (Lemmings (1991)(Psygnosis)[0132]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05650). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9602241 top-level bytes in 13 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 12 raw-word lines |
| Functions named and described | pass, 87 of 87 named (0 author symbols), 87 of 87 described (23 by rule, 13 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 300 of 300 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1690 of 1712 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3992353 |
| code | 6194 |
| data | 5601998 |
| padding | 1696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 99 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 452 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 263 | 39 |

## Cases handled

- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 417 of the 575 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121136 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121136 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 99 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 60 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 141 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[0132]/Lemmings (1991)(Psygnosis)[0132](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf:bootblock

- `load_chip_segments_via_io`: Sets up an IO request structure in a1 with AllocMem tag 2, memory at address an address and size 1024, then calls AllocMem.

### Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf:bootblock

- `load_boot_block_segments`: Sets up an IO request for chip memory, then tries to load three segments from disk addresses into chip memory locations using DoIO. If all loads succeed, it jumps to the first segment; otherwise it returns with zero.

### logged disk load from Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).adf boot-block load

- `execute_disk_command_dispatch`: Saves registers d2-d7/a0-a6, clears fields at offsets 0, 1, 12, 16 and 20 of the structure in a5, stores the ADKCONR value into offset 22, then dispatches on a command number in d1 (values 1 through 9) by calling various motor-control, seek, and track-read subroutines.
- `read_four_blocks_from_track`: Saves registers d0, d1 and a1 on the stack, calls a motor-control routine, sets bit 2 of CIAB_PRB to select the drive, and clears the word at offset 16 of the structure in a5.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `step_disk_head_to_track`: Compares a word at offset 18 of the structure in a5 against d0 and returns when they match.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `pulse_steps_while_motor_active`: Calls a delay routine and then tests bit 4 of CIAA_PRA (the disk motor-on status).
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)[0132](Disk 1 of 2).ipf#adf boot-block load

- `dispatch_disk_command_by_type`: Saves registers d2-d7/a0-a6, clears fields at offsets 0, 1, 12, 16 and 20 of the structure in a5, saves ADKCONR into offset 22, then dispatches on the command number in d1 (values 1 through 9) by calling motor-control, seek, or read routines appropriate to each case.
- `read_four_disk_tracks`: Calls a setup routine, sets bit 2 of the CIAB Port B data register, clears the error field at offset 16 of the structure in a5, and calls another routine; then reads four consecutive tracks of 1024 bytes each (track numbers 0 through 3) from the buffer pointer stored at offset 4 into successive 1024-byte regions, checking the error flag at offset 20 after each track read and aborting early if an error is set.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match_2`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track_2`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header_2`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `step_disk_head_to_track_2`: Compares a word at offset 18 of the structure in a5 against d0 and returns when they match.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `pulse_steps_while_motor_active_2`: Calls a delay routine and then tests bit 4 of CIAA_PRA (the disk motor-on status).
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words_2`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_scroll_and_update_display`: Increments a scroll offset at offset 144 of the structure in a5, adds a word from a lookup table indexed by that offset to an accumulator at offset 98, then programs four sequential display DMA transfers via the blitter control registers through a6 with busy-wait loops between each.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_movea_rts`: Short code fragment that copies d0 to the memory at an offset from a5, then copies d1 to the memory at an offset from a5, then copies the top of the stack to a5, then returns.
- `setup_blitter_multi_pass`: Computes scroll offsets, then configures blitter registers at offset 64 of the structure in a6 with source and destination pointers, dimensions, and control words for one or more passes across d4 iterations, using flag bits in d5 to select between different pass configurations.
- `compute_scroll_offset_and_clear_table`: Computes a word-sized offset by iterating in steps of 16 within bounds stored at offsets 4 and 6 of the structure pointed to by a5, storing the result at offset 18; if a flag bit is set and a negative value in d1 passes a bounds check against offset 2, it stores a scaled product from offset 16 into offset 20.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `clear_four_longword_block`: Computes an address at offset 270 from a base table loaded into a5 via PC-relative addressing, then writes zero as a longword four times in succession starting at that address using post-increment on a4.
- `decrement_counter_or_reload_five`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `frag_movea_tst_beq_subq_rts_addi`: Short code fragment that copies the memory at an offset from a2 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then tests the memory at an offset from a2, then branches if the last result was zero, then returns, then adds 12 to the memory at an offset from a2, then returns.
- `perform_four_sequential_calls`: Calls four routines one after another and returns.
- `copy_record_and_write_dma`: When a field in the source record is set, copies about fourteen bytes of the record to a destination, writes the argument to the DMA control register, clears the source field and sets a status byte in a linked block to minus one.
- `execute_multiple_subroutines`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `step_value_with_delay_counter`: After one call to an unnamed routine, runs a delay counter; when it expires it reloads the counter and steps a 16-bit value up toward 63 or down toward zero, depending on a mode byte, and writes the result to a second record.
- `select_output_pair_from_record`: When a flag byte in the record is clear, writes a longword and a word to the output: the record's stored values if its count is nonzero, otherwise the source longword with a count of one.
- `call_routine_four_times`: Sets a register to one, then loads four source addresses and calls another routine on each one in turn, then returns.
- `load_channel_block_set_dma`: When a flag byte is set, writes the argument to the DMA control register, loads a block pointer from a table indexed by the record's channel number, copies fields from that block into the record and clears the flag.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then returns.
- `frag_tst_bne_subq_move_rts`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then subtracts 3 from d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a3, then returns.
- `frag_subi_move_rts`: Short code fragment that subtracts 166 from d0, then copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_move_rts_2`: Short code fragment that subtracts 176 from d0, then copies 1 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_andi_lea_st_rts`: Short code fragment that subtracts 187 from d0, then masks d0 with 255, then loads the address of the memory at an offset from a5 into a1, then sets an indexed entry from a1 to all ones, then returns.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears the memory at an offset from a1, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 4 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_cmpi_bne_move_subi_rts`: Short code fragment that compares the memory at an offset from a2 with 255, then branches if the last result was not zero, then copies the memory at an offset from a2 to the memory at an offset from a2, then subtracts 209 from d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 255 to the memory at an offset from a2, then returns.
- `frag_subq_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_subi_rts_move`: Short code fragment that subtracts 12 from the memory at an offset from a2, then returns, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies 32769 to the memory at an offset from a6, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32770 to the memory at an offset from a6, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32772 to the memory at an offset from a6, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32784 to the memory at an offset from a6, then returns.
- `frag_move_rts_5`: Short code fragment that copies 32800 to the memory at an offset from a6, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32832 to the memory at an offset from a6, then returns.
