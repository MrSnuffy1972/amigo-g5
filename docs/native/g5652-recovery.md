# Game 5652 (Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05652). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9711837 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 149 of 149 named (0 author symbols), 149 of 149 described (34 by rule, 35 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 320 of 320 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2238 of 2260 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4098871 |
| code | 8204 |
| data | 5603066 |
| padding | 1696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 273 | 41 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 367 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 21 |

## Cases handled

- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 81 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 141 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 56 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- `dispatch_disk_command_by_type` (runtime segment an address (play-lgpwide)): Saves registers, reads ADKCONR into offset 22 of the structure in a5, clears several fields (offsets 2, 3, 14 and a word at offset 18 set to 65535), then dispatches on a command number in d1 via a chain of decrement-and-branch tests. Kind: not judged: timed out. Pass path: not determined.
- `load_four_bitmapped_pages` (runtime segment an address (play-lgpwide)): Sets bit 2 of a hardware register at CIA-B base plus 256, clears a word at offset 18 of the structure in a5, then calls an initialization routine and checks a status flag at offset 20. Kind: not judged: timed out. Pass path: not determined.
- `select_disk_drive_and_verify` (runtime segment an address (play-lgpwide)): If d0 is non-negative it adds 3 to d0, stores the result as a byte at offset 4 of the structure in a5, calls two subroutines, and returns. Kind: not judged: timed out. Pass path: not determined.
- `scan_buffer_for_position_match` (runtime segment an address (play-lgpwide)): Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument. Kind: not judged: timed out. Pass path: not determined.
- `drive_ciab_clocked_bit_sequence` (runtime segment an address (play-lgpwide)): Compares a 16-bit value in d0 against a counter at offset 0 of the structure pointed to by a5, returning immediately when they match. Kind: not judged: timed out. Pass path: not determined.
- `wait_for_disk_ready_signal` (runtime segment an address (play-lgpwide)): Loops calling a delay subroutine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns. Kind: not judged: timed out. Pass path: not determined.
- `frag_bclr_move_bsr_rts_3` (runtime segment an address (play-lgpwide)): Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns. Kind: not judged: timed out. Pass path: not determined.
- `pulse_selected_control_bit` (runtime segment an address (play-lgpwide)): Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again. Kind: not judged: timed out. Pass path: not determined.

## Functions


### Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf:bootblock

- `load_boot_block_segments`: Sets up an IO request structure in a1 with chip memory at address 4608 and length 1024, calls AllocMem to allocate it, then attempts DoIO three times with different disk addresses (an address, an address, an address) and lengths.

### Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf:bootblock

- `load_boot_block_segments_2`: Sets up an IO request structure in a1 with chip memory at address 4608 and length 1024, calls AllocMem to allocate it, then attempts DoIO three times with different disk addresses (an address, an address, an address) and lengths.

### logged disk load from Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf boot-block load

- `execute_disk_command_dispatch`: Initializes a disk driver state structure pointed to by a5 (clearing error fields, saving ADKCONR at offset 22) and dispatches on a command number in d1 via a chain of subtractions.
- `read_four_disk_blocks_with_retries`: Calls a setup routine, sets bit 2 in CIAB port B to enable the drive, clears an error word at offset 16 of the structure in a5, then calls another routine and checks for errors.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `step_disk_head_to_track`: Loops comparing d0 against a 16-bit counter at offset 18 of the structure in a5, stepping the disk head one track per iteration by toggling direction and step bits in CIAB_PRB (bits 0 and 1) with delay calls between each pulse.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_until_motor_off`: Loops calling a step-pulse routine and checking bit 4 of CIAA_PRA (the disk motor-on flag).
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf boot-block load

- `dispatch_disk_command`: Initializes a disk driver state structure pointed to by a5 (clearing error fields, saving ADKCONR at offset 22), then dispatches on a command number in d1 through a jump table of nine cases.
- `read_four_blocks_via_dispatch_buffer`: Calls another routine, sets bit 2 of the CIAB port B register, clears the word at offset 16 of the structure in a5, calls another routine, then reads four consecutive blocks of 1024 bytes each from the buffer pointer stored at offset 4 of the structure into successive 1024-byte offsets.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match_2`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track_2`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header_2`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_ciab_track_position`: Compares d0 against a 16-bit value at offset 18 of the structure in a5 and returns if equal, otherwise loops adjusting the CIAB port B bits to step the stored track position toward d0 by one each iteration.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_until_motor_off_2`: Loops calling a step-pulse routine and checking bit 4 of CIAA_PRA (the disk motor-on flag).
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words_2`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_disk_command_by_type`: Saves registers, reads ADKCONR into offset 22 of the structure in a5, clears several fields (offsets 2, 3, 14 and a word at offset 18 set to 65535), then dispatches on a command number in d1 via a chain of decrement-and-branch tests.
- `load_four_bitmapped_pages`: Sets bit 2 of a hardware register at CIA-B base plus 256, clears a word at offset 18 of the structure in a5, then calls an initialization routine and checks a status flag at offset 20.
- `select_disk_drive_and_verify`: If d0 is non-negative it adds 3 to d0, stores the result as a byte at offset 4 of the structure in a5, calls two subroutines, and returns.
- `search_table_for_matching_string`: Searches a table of 191 entries, each 16 bytes apart, pointed to by the pointer at offset 6 of the structure in a5, comparing up to 12 bytes per entry against the null-terminated string from a0.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_disk_track_buffer`: Writes initial values to hardware registers at offsets 158, 126, and 150 of the structure in a6, fills 80 words with the value 43690 followed by one word 17545 into a buffer from offset 10 of the structure in a5, then retries up to five times calling two subroutines and checking whether the long at the buffer pointer equals a fixed address.
- `drive_ciab_clocked_bit_sequence`: Compares a 16-bit value in d0 against a counter at offset 0 of the structure pointed to by a5, returning immediately when they match.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Loops calling a delay subroutine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `interleave_bit_planes_from_words`: Reads pairs of 16-bit words from the source buffer in a0, shifts the first word left by one bit and masks it with 21845, masks the second word with 21845, ORs them together, and writes the result as a single word to the destination buffer in a1.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the vertical beam position word at offset 6 of the structure pointed to by a6 changes, counting each change as one raster line.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_bra`: Short code fragment that sets bit d1 of d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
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

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_display_and_check_disk`: Calls multiple setup routines to configure display pointers and hardware registers through a5 and a6, stores the Exec base if available, then reads CIAA_PRA bit 6; if set it calls four function pointers from fixed memory locations and adjusts display timing values.
- `handle_cia_interrupt_request`: Saves registers d0-d1 and a4-a6, reads the CIA-A interrupt control register, and if bit 0 is set calls another routine through a pointer loaded from a table.
- `swap_bitplane_buffer_pointers`: Toggles a state byte at offset 32 of the structure in a5 between two frame buffer addresses (a fixed address and a fixed address), storing the selected address at offset 64.
- `set_bitplane_pointers_five`: Writes five buffer pointers, stored as high and low words and spaced 8800 bytes apart, into the display list from a fixed start address.
- `set_bitplane_pointers_four`: Writes four buffer pointers, stored as high and low words and spaced 16000 bytes apart, into the display list from a fixed start address.
- `initialize_display_registers`: Writes a fixed value to offset 80 of the structure in a6, copies a long from offset 64 of the structure in a5 to offset 84, clears words at offsets 66, 100, and 102, writes 2544 to offset 64, and writes 64022 to offset 88.
- `wait_beam_and_delay_with_loop`: Saves d1 into d2, calls a routine to busy-wait on the video beam position, and tests the result.
- `frag_move_bsr_andi_lsr_cmp_bge_dbra_bra`: Short code fragment that copies 1000 to d0, then calls another routine, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 300, then branches if the comparison was greater or equal, then loops back while counting down d0, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `busy_wait_on_beam_position`: Busy-waits on the video beam's vertical position word until a fixed comparison of its high byte is met.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `unpack_iff_body_packbits_variant`: Decompresses the BODY chunk of an IFF file using run-length packing, with a different set of destination pointers and a four-entry table.
- `decode_lz77_compressed_block`: Decodes an LZ77-compressed block by reading control bits from the packed bit stream via helper routines, emitting literal bytes or copying back-references from previously decoded output into the destination buffer pointed to by a2.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.
- `fill_block_rows_with_word`: Runs sixteen passes and on each pass writes a word value repeatedly across a count of words into a destination buffer, calling routines to produce each value.
- `approach_word_by_nibble_steps`: Compares two 16-bit values in d0 and d1 nibble by nibble (low, middle, high), incrementing or decrementing d1 toward d0 at each level by one, sixteen, or two hundred fifty-six respectively.
- `frag_movem_lea_st_move_addq_rte`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then sets the memory at an offset from a5 to all ones, then copies 32 to a fixed memory address, then adds 1 to the memory at an offset from a5, then restores saved registers from the stack, then returns from the exception.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_blt_clr_rts`: Short code fragment that calls frag_clr_tst_beq_rts, then compares the memory at an offset from a5 with 2, then branches if the comparison was less, then clears the memory at an offset from a5, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 250 to d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_disk_command_2`: Dispatches on d1 via sequential subtractions, clearing fields at offsets 2, 3, 14, 18 and 20 of the structure in a5 and saving ADKCONR at offset 22.
- `load_four_disk_blocks_with_check`: Saves registers, sets bit 2 of CIAB port B, clears offset 18 of the structure in a5, calls an initialization routine, then loads four blocks of 1024 words each from successive buffer offsets by calling a read subroutine with d1 set to 0 through 3.
- `select_disk_drive_and_verify_2`: If d0 is non-negative it adds 3 to d0, stores the result at offset 4 of a structure in a5, calls two subroutines, and returns.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `scan_buffer_for_position_match_2`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error_2`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `sum_words_through_pointer_loop`: Saves registers d7 and a1 on the stack, then loops 512 times adding successive words from the buffer pointed to by a1 into d1 while advancing the pointer.
- `frag_move_btst_beq_rts_7`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_4`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_8`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_memory_pattern`: Writes hardware register values through a6, fills 80 words with the pattern 43690 followed by one word of 17545 into a buffer from a5 offset 10, then loops five times calling two subroutines while checking for the longword an address at the buffer position; on failure it writes 65531 to a5 offset 20.
- `step_counter_toward_target_via_clock`: Loops comparing a word at offset 0 of the structure in a5 against d0, toggling bits 0 and 1 of CIAB port B with delay calls between each toggle to clock out one step, then incrementing or decrementing the counter until it matches d0.
- `frag_bsr_move_moveq_rts_4`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_12`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal_2`: Calls a subroutine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_4`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit_2`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `merge_odd_even_bit_words_3`: Saves registers d0 through d7 and a1, then loops over pairs of source words from a0: shifts the first word left by one, masks it with 43690, masks the second word with 21845, ORs them together, and writes the merged result to the destination pointed to by a1.
- `frag_move_moveq_bsr_rts_10`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_11`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_4`: Waits until the high byte of the video beam's vertical position word at offset 6 of the structure in a6 changes the number of times given in d0, counting each change as one scanline of raster time.
