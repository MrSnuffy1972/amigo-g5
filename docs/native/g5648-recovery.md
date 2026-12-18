# Game 5648 (Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05648). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9603647 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 69 of 69 named (0 author symbols), 69 of 69 described (8 by rule, 29 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 183 of 183 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1156 of 1186 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3995484 |
| code | 4324 |
| data | 5602135 |
| padding | 1704 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 30 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 189 | 17 |

## Cases handled

- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 270 of the 354 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 121210 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121210 PCs the canonical run never executed (not a prefix of it)
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: 3 executed PCs whose RAM was overwritten before any snapshot match its bytes 1248-1312: recovered as a unit run at an address
- 180 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 5 first-run image unit(s) in 1 version group(s); 666 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Lemmings (1991)(Psygnosis)(NTSC)(US)[0901]/Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf: 2 logged loads cover 4608 bytes of the image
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

### logged disk load from Lemmings (1991)(Psygnosis)(NTSC)(US)[0901](Disk 1 of 2).adf

- `reset_audio_and_pulse_port`: Clears several fields of the structure pointed to by a5 (offsets 0, 1, 12, 20 set to zero, offset 16 set to 65535) and saves the ADKCON register value at offset 22.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_state_and_set_port_bit`: Copies a word from offset 16 of the structure in a6 to offset 22 of the structure in a5, clears bytes at offsets 2 and 3 and a longword at offset 14 of the a5 structure, and sets offset 18 to 65535.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bsr_btst_bne`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `pulse_data_port_bit`: Clears bits 0 through 6 of CIAB PRB, reads a byte from offset 4 of the structure in a5 and masks it with 7 to select a bit index, then clears that specific bit in CIAB PRB. Calls another routine three times during the sequence before returning.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the word at offset 6 of the structure in a6 changes, incrementing a counter each time it does, and loops until the counter equals d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `save_registers_run_init_sequence`: Saves all data and address registers on the stack, sets a6 to the custom chip base address a fixed address and a5 to a data table via PC-relative addressing, then calls several subroutines in sequence.
- `decrement_counter_or_reload_five`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `frag_movea_tst_beq_ori_addi_rts`: Short code fragment that copies the memory at an offset from a2 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then merges 0 into d0 (3 times in a row), then adds 12 to the memory at an offset from a2, then returns.
- `perform_four_sequential_calls`: Calls four routines one after another and returns.
- `test_flag_and_rotate_d0`: Tests the word at offset 4 of the structure in a2; if zero it returns immediately.
- `execute_multiple_subroutines`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `call_subroutine_and_test_byte`: Calls another routine via bsr, then tests the byte at offset 29 of the structure in a3; if zero it returns immediately.
- `frag_tst_bne_beq_ori_move_rts`: Short code fragment that tests the memory at an offset from a3, then branches if the last result was not zero, then tests the memory at an offset from a3, then branches if the last result was zero, then merges 0 into d0 (3 times in a row), then copies a2 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then returns.
- `call_routine_four_offsets`: Loads four addresses into a1, a4, d0, and a2 from PC-relative offsets and a fixed offset from a5, then calls another routine four times in succession, each time passing a different offset from a5 (140, 172, 204, 236) as the pointer in a2.
- `test_byte_and_rotate_d0`: Tests the byte at offset 24 of the structure in a2; if zero it skips to the end.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_move_rts`: Short code fragment that jumps to another point in the code, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
