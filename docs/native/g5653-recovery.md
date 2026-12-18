# Game 5653 (Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05653). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4820414 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 66 of 66 named (0 author symbols), 66 of 66 described (9 by rule, 19 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 293 of 293 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1279 of 1354 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2011755 |
| code | 5022 |
| data | 2801935 |
| padding | 1702 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 101 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 153 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 189 | 17 |

## Cases handled

- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 433 of the 575 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121152 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121152 PCs the canonical run never executed (not a prefix of it)
- 293 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 5 first-run image unit(s) in 1 version group(s); 952 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270]/Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf:bootblock

- `load_chip_segments_via_exec`: Sets up a memory structure at a1 with segment parameters and calls AllocMem, then tries three chip-memory address ranges in sequence by calling DoIO for each; on success it jumps to the loaded code at the corresponding entry point, or falls through to jump there with zero arguments if all attempts fail.

### Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf:bootblock

- `load_chip_segments_via_exec_2`: Configures a structure pointed to by a1 with segment addresses and sizes, calls AllocMem to allocate chip memory, then probes three fixed address ranges via DoIO; each successful probe jumps to the loaded code at that range's entry point, otherwise it continues to the next attempt or exits with zeroed registers.

### logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].adf boot-block load

- `dispatch_disk_command`: Saves registers, clears fields at offsets 0, 1, 12, 16 and 20 of the structure in a5, stores the ADKCONR value at offset 22, then dispatches on d1 (values 1 through 9) by calling sub-routines for disk reset, track seeking, motor control via CIAB_PRB bit manipulation with a retry loop polling CIAA_PRA bit 5 up to 400 times, and name-table search.
- `read_four_disk_blocks_with_retry`: Saves registers, calls a reset routine, sets bit 2 of CIAB_PRB, clears a counter at offset 16 in the structure pointed to by a5, then calls a calibration routine; if no error occurs it reads four consecutive 1024-byte blocks from the buffer pointer stored at offset 4 into successive memory locations, checking an error flag at offset 20 after each block and branching to an error handler on failure.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_to_target_disk_track`: Compares a 16-bit track counter at offset 18 of the structure in a5 against d0 and returns when they match; otherwise it steps the disk head one track inward or outward by toggling direction and step bits on CIAB_PRB with delay calls between pulses, incrementing or decrementing the counter each iteration until the target is reached.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_until_disk_status_clears`: Loops calling a delay routine and testing bit 4 of CIAA_PRA; while that bit remains set it issues direction, step, and step-release pulses on CIAB_PRB with delays between each, then clears the 16-bit counter at offset 18 of the structure in a5 and returns when the status bit is clear.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)[compilation Commodore Promotion Pack][0270].ipf#adf boot-block load

- `dispatch_disk_command_2`: Clears fields at offsets 0, 1, 12, 16, and 20 of the structure in a5, saves the ADKCON register value from offset 16 of the custom chip registers into offset 22 of that structure, then dispatches on the command number in d1 (values 1 through 9) by calling various disk subroutines including motor control, track seeking, and sector reading.
- `read_four_track_blocks`: Calls a setup routine, sets bit 2 of CIAB port B, clears the error field at offset 16 of the structure in a5, then calls another routine to seek.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match_2`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track_2`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header_2`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_to_target_disk_track_2`: Compares d0 against the word at offset 18 of the structure in a5, returning immediately if equal; otherwise it steps the disk head by one track toward or away from the center using CIAB_PRB bit manipulation with delay calls, adjusting the counter up or down and looping until the target track is reached.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_until_disk_status_clears_2`: Repeatedly calls a delay routine and checks bit 4 of CIAA_PRA; while set, it pulses direction, step, and release lines on CIAB_PRB with intervening delays, then zeroes the word at offset 18 in the structure pointed to by a5 before returning once that status bit clears.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words_2`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `play_sound_channel_sequence`: Advances a row counter at offset 144 of the structure in a5, wrapping it and resetting a sub-counter at offset 146 to 120 when the row reaches 640.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_scaled_product_stores_pair`: Saves registers d0-d7, a0-a2, and a5 on the stack, loads a base address from a PC-relative offset into a5, then right-shifts d2 by 3 and stores the result as a 16-bit value at offset 16 of that structure.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_sprite_position_velocity`: Computes a screen position by multiplying a 16-bit value by the width stored at offset 8 of the structure in a5, adds a vertical offset derived from a high word and a base address, then stores the resulting coordinates into fields at offsets 80 and 84 of the structure in a6.
- `play_sound_channel_sequence_2`: Plays a sound effect by reading a frequency word from a table indexed by a counter at offset 114 of the music state in a5, accumulating it into a pitch accumulator at offset 98, then writes four DMA-style parameter blocks (period, address offsets incremented by 16640, and length 1064) to the audio channel pointed to by a6, waiting for each block's control byte bit 6 to clear before writing the next.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_main_update_cycle`: Saves all registers, sets a6 to the custom chip base address and a5 to a data table, then calls several subroutines; if a word at offset 268 of the table is zero it makes four additional subroutine calls before restoring registers.
- `decrement_counter_or_reload_five`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `frag_movea_tst_beq_ori_addi_rts`: Short code fragment that copies the memory at an offset from a2 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then merges 0 into d0 (3 times in a row), then adds 12 to the memory at an offset from a2, then returns.
- `perform_four_sequential_calls`: Calls four routines one after another and returns.
- `test_word_and_rotate_register`: Tests the 16-bit word at offset 4 of the structure pointed to by a2 and branches forward if it is zero.
- `execute_multiple_subroutines`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `call_subroutine_and_test_byte`: Calls another routine via bsr, then tests the byte at offset 29 of the structure pointed to by a3 and branches forward if it is zero.
- `frag_tst_bne_beq_ori_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then tests the memory at an offset from a3, then branches if the last result was zero, then merges 0 into d0 (3 times in a row), then copies a2 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then returns.
- `initialize_four_sound_channels`: Loads a table address into a1 and another into a4, sets d0 to 1, then calls a subroutine four times with a2 pointing at offsets 140, 172, 204, and 236 from the structure in a5.
- `test_byte_and_rotate_register`: Tests the byte at offset 24 of the structure pointed to by a2 and branches forward if it is zero.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_move_rts`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
