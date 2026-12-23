# Game 5652 (Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05652). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9735043 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 33 raw-word lines |
| Functions named and described | pass, 328 of 328 named (0 author symbols), 328 of 328 described (117 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2581 of 2583 (99.92%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5129 of 5151 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4109924 |
| code | 18336 |
| data | 5605087 |
| padding | 1696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 119 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 879 | 37 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 568 | 76 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 598 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1467 | 116 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 622 | 24 |

## Cases handled

- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-deep-lemclick): 96 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 444 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 272 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 389 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 793 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 590 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 174 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 1 of 2).ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089]/Lemmings (1991)(Psygnosis)[compilation Award Winners - Platium Edition][2089](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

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

- `advance_display_line_counter`: Increments a word counter at offset 144 of the structure in a5, and when it reaches 640 decrements a countdown word at offset 146, resetting both to zero and 120 respectively when that countdown hits zero.
- `increment_cycle_counter`: Increments a cycle counter in a global variable and calls another routine twice to perform additional processing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words`: Stores its two 16-bit inputs into a pair of global variables.
- `setup_display_viewport`: Computes viewport dimensions from a level descriptor structure in a5, then iterates over d4 rows writing copper-list display parameters (source address, modulo, position words) into a command buffer at offset 64 of the structure in a6, selecting between different bit-plane configurations based on flag bits in d5 and calling a sub-routine to check for available memory before proceeding.
- `compute_grid_boundary_offset`: Counts how many steps of 16 fit between a coordinate in d0 and the boundary values stored at offsets 4, 6, and 2 of the structure in a5, storing the result at offsets 18 and 20.
- `write_hardware_init_sequence`: Writes the value 33296 to offset 150 of the structure in a6, restores registers d2-d4 and d6-a3 from a table on the stack, zeroes d0 and d1, pushes a code address onto the stack, pops it into offset 16, then executes an illegal instruction opcode.
- `frag_movem_pea_move_movea`: Short code fragment that saves registers on the stack, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then copies a7 to a0.
- `build_exception_stack_frame`: Copies the stack pointer from a0 to a7, restores registers d0-d7 and a0-a6 from a table on the stack, pushes ten long-word constants onto the new stack including an rts opcode and several encoded values, masks d6 with 42783, stores the final stack pointer into a global variable at offset 36, raises the processor interrupt priority to supervisor mode, advances the global pointer by 6, and loads -123 into d1.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_neg_bvs`: Short code fragment that negates d4, then branches if the overflow flag is set.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_disk_command_2`: Dispatches on a command number in d1 via a chain of decrements: initializes fields at offsets 2, 3, 14, 18 and 20 of the structure in a5 to zero or sentinel values, saves the ADKCON register value from offset 16 into offset 22, then branches to one of several command handlers.
- `read_four_disk_buffers`: Saves registers, calls a setup subroutine, sets bit 2 of CIAB port B, clears offset 18 of the structure in a5, then calls a read routine.
- `select_disk_drive_and_verify`: If d0 is non-negative it adds 3 to d0, stores the result at offset 4 of a structure in a5, calls two subroutines, and returns.
- `search_table_for_matching_string`: Searches a table of 191 entries, each 16 bytes apart starting from the pointer at offset 6 of the structure in a5, comparing up to 12 bytes per entry against the null-terminated string pointed to by a0.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_disk_track_buffer`: Writes initial values to hardware registers at offsets 158, 126, 150 and 36 of a global structure in a6, fills 80 words with the value 43690 followed by one word 17545 into a buffer from a5+10, then retries up to five times calling two subroutines and checking whether the long at the buffer pointer equals a fixed address.
- `step_motor_toward_target_track`: Compares d0 against the word at offset 0 of the structure in a5 and returns if equal.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Calls a helper routine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `interleave_bit_planes_from_words`: Reads pairs of 16-bit words from a source buffer in a0, shifts the first word left by one bit, masks it with 43690, masks the second word with 21845, ORs them together, and writes the result as a single word to the destination buffer in a1.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the video beam vertical position register at offset 6 of the structure in a6 changes, counting each change as one scanline.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `initialize_hardware_and_chip_registers`: Saves all registers, sets the hardware base pointer to chip memory at address a fixed address, loads a data table pointer from a nearby offset, calls three subroutines with parameters zero and fifteen respectively, then writes 32783 to the DMA control register at offset 150 of the base.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of the memory at an offset from a5 into a4, then clears the memory at a3 (advancing a3), then compares a4 with a3, then branches if the last result was not zero, then returns.
- `frag_move_bsr_moveq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then loads 1 into d0, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `update_slot_size_and_pointers`: Looks up a slot, calls one routine and stores halved width and height values from a record into the slot together with a pointer and a second pointer offset by a size value.
- `scan_buffer_for_four_byte_match`: Scans forward through memory starting at a0, comparing each position against four bytes of a 32-bit value in d0 rotated left by 8 bits.
- `frag_suba_movem_rts`: Short code fragment that subtracts a0 from a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_tst_beq_bsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `store_data_to_offsets`: Stores byte values to specific offsets in memory locations, calculates an offset based on input parameters, and updates multiple memory locations with the same pointer value.
- `frag_movem_movea_tst_beq_bsr_addq_bra_2`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a2, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `call_routine_four_times`: Calls another routine four times with different memory addresses using calculated offsets from input parameters to determine which routine to call each time.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then copies 255 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `copy_records_and_update_cia_timers`: Copies four records of fourteen bytes each from a computed source structure to four destination tables, then if the byte at offset 56 of the source is not -1, writes that byte and the following byte to two CIA timer low/high register pairs.
- `frag_btst_beq_move_sf_ror_rts`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then clears the memory at an offset from a2, then rotates d0 right by 1, then returns.
- `process_four_records_and_finalize`: Calls a record-processing subroutine four times with destination pointers at offsets 140, 172, 204, and 236 from a base table in a5, then calls a finalization routine before returning.
- `store_record_bytes_when_flagged`: When bit zero of the flag argument is set, stores two bytes of the value into a record, also stores a third byte when a status byte is clear, and clears one more byte.
- `configure_dma_channels_from_flags`: Tests bits 0 through 3 of d0 and for each set bit sets the corresponding bit in a byte at offset 58 of a structure while writing the matching value (1, 2, 4, or 8) to the DMACON register at offset 150 of the custom chip base, then calls another routine with d0 cleared.
- `update_four_vertex_flag_entries`: Calls a flag-updating subroutine four times in sequence, passing a4 pointers at offsets 140, 172, 204, and 236 from a base table loaded into a5.
- `frag_btst_beq_move_st_ror_rts`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag`: Loads a word value from a table through a pointer, uses it as an offset to load a byte from another table, then clears that byte and returns.
- `frag_movem_lea_subq_andi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `run_frame_update_pipeline`: Saves all registers, sets the hardware base pointer to the chip memory address, and loads a data table pointer from a nearby offset.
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
- `call_routine_four_times_2`: Sets a register to one, then loads four source addresses and calls another routine on each one in turn, then returns.
- `load_channel_block_set_dma`: When a flag byte is set, writes the argument to the DMA control register, loads a block pointer from a table indexed by the record's channel number, copies fields from that block into the record and clears the flag.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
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

- `run_lemmings_click_intro_sequence`: Runs a multi-phase intro sequence that initializes display registers, copies word data from a table into a buffer at a fixed address, then repeatedly waits for the fire button on CIAA port A while decrementing a countdown timer stored at offset 60 of the structure in a5.
- `accumulate_structured_offsets_over`: Loops eight times over a table of ten-byte entries starting at a fixed address; for each entry with a positive count field it reads successive eight-byte records from a pointer, accumulates the two 16-bit fields at offsets 2 and 4 into running totals, advances the pointer by 8, sets the count to -1 if a signed field goes negative, and calls another routine.
- `accumulate_deltas_into_structure_fields`: Reads a 32-bit value from a pointer stored at offset 48 of the structure in a5; if that value is neither zero nor -1 it adds the low and high 16-bit halves to the fields at offsets 44 and 46 respectively, advances the pointer by 4, stores the updated totals back, and calls another routine.
- `reset_display_list_on_frame_counter`: Increments a frame counter at offset 62 of the structure in a5; when it reaches 15 the counter is cleared and eight display-list slots are scanned downward from a fixed table, writing two words (3206 and 83) plus an active flag into the first slot whose flag is not already 1.
- `reset_display_list_with_vhpos_value`: Increments a frame counter at offset 62 of the structure in a5; when it reaches 23 the counter is cleared and eight display-list slots are scanned downward, writing a word derived from the lower seven bits of a hardware register plus 140, a second word of -76, and an active flag into the first inactive slot.
- `toggle_flag_and_reset_display_list`: Increments a frame counter at offset 62; when it reaches 23 and a byte at offset 34 is zero, the counter is cleared, a toggle byte at offset 35 is inverted, and eight display-list slots are scanned downward to write two words (320 and 62) plus an active flag into the first inactive slot; if the toggle wraps to zero the byte at offset 34 is also set.
- `check_flag_and_set_display_list_entry`: Tests a byte at offset 35 of the structure in a5 and branches away if nonzero; otherwise clears that byte, loads two PC-relative addresses into a0 and a1, stores a1 into offset 6 of the first address, writes three word constants (205, 220, and 1) at offsets 0, 2, and 4 of the structure pointed to by a0, then returns.
- `initialize_gameplay_state`: Initializes gameplay state by setting up display parameters through multiple helper routines, writing configuration values to structures at offsets 36 and 146 in one structure and offset 256 in another, then reads the CIAA_PRA register to check bit 6 for a fire button or disk status condition.
- `handle_cia_interrupt_request`: Saves registers d0-d1 and a4-a6 on the stack, loads the CIAA interrupt control register into d0, and tests bit 0; if set, it calls another routine through a jump table at offset 64 of a PC-relative base in a4.
- `swap_bitplane_buffer_pointers`: Toggles a state byte at offset 32 of the structure in a5 and selects one of two chip-memory addresses accordingly.
- `set_bitplane_pointers_five`: Writes five buffer pointers, stored as high and low words and spaced 8800 bytes apart, into the display list from a fixed start address.
- `set_bitplane_pointers_four`: Writes four buffer pointers, stored as high and low words and spaced 16000 bytes apart, into the display list from a fixed start address.
- `initialize_chip_registers_for_display`: Writes a fixed value to offset 80 of the structure in a6, copies a long from offset 64 of the structure in a5 to offset 84 of the structure in a6, clears words at offsets 66 and 100 and 102, writes constants 2544 and 64022 to offsets 64 and 88 respectively, then tests bit 6 of the byte at offset 2 of the structure in a6 and branches if set before returning.
- `blink_display_registers_in_vblank_loop`: Saves d1 into d2, calls another routine to check a condition, and if the result is zero exits.
- `frag_move_bsr_andi_lsr_cmp_bge_dbra_bra`: Short code fragment that copies 1000 to d0, then calls another routine, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 300, then branches if the comparison was greater or equal, then loops back while counting down d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `busy_wait_on_beam_position`: Busy-waits on the video beam's vertical position word until a fixed comparison of its high byte is met.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `unpack_iff_body_packbits_variant`: Decompresses the BODY chunk of an IFF file using run-length packing, with a different set of destination pointers and a four-entry table.
- `decode_lemming_compressed_stream`: Decodes a compressed byte stream into an output buffer pointed to by a1, reading packed data from a stack frame via a bit-reader that refills its 32-bit buffer and folds consumed words into a checksum.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.
- `fill_block_rows_with_word`: Runs sixteen passes and on each pass writes a word value repeatedly across a count of words into a destination buffer, calling routines to produce each value.
- `approach_word_by_nibbles`: Compares two 16-bit values nibble by nibble, adjusting the value in d1 toward the target in d0 by adding or subtracting 1, 16, or 256 depending on which nibble differs first.
- `frag_movem_lea_st_move_addq_rte`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then sets the memory at an offset from a5 to all ones, then copies 32 to a fixed memory address, then adds 1 to the memory at an offset from a5, then restores saved registers from the stack, then returns from the exception.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_blt_clr_rts`: Short code fragment that calls frag_clr_tst_beq_rts, then compares the memory at an offset from a5 with 2, then branches if the comparison was less, then clears the memory at an offset from a5, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 250 to d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_row_geometry_fields_2`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words_2`: Stores its two 16-bit inputs into a pair of global variables.
- `setup_copper_display_list`: Computes display dimensions into a descriptor structure pointed to by a5, then builds a Copper 68000 instruction list in video memory via the pointer at offset 72 of the structure in a6.
- `compute_scroll_offset_bounds`: Clamps a horizontal position from d0 against bounds stored at offsets 4 and 6 of the structure in a5, accumulating a row offset in sVar2 by steps of 2.
- `clear_pair_and_call_handler`: Calls a global function pointer, stores 32767 as two 16-bit values at offsets 150 and 154 of the structure in a6, then makes three more calls to the same routine before falling through.
- `update_pointer_table`: Flips bit 0 of a byte at offset 32 from a5, then conditionally swaps two constant values before writing them as longwords to offsets 64 and 68 of the structure.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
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
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `initialize_chip_and_hardware`: Saves registers, sets a6 to the custom chip base at a fixed address, loads a data table address into a5, then calls three subroutines for initialization.
- `frag_lea_clr_cmpa_bne_rts_2`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of the memory at an offset from a5 into a4, then clears the memory at a3 (advancing a3), then compares a4 with a3, then branches if the last result was not zero, then returns.
- `frag_move_bsr_moveq_rts_2`: Short code fragment that copies d0 to the stack, then calls another routine, then loads 1 into d0, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `update_slot_size_and_pointers_2`: Looks up a slot, calls one routine and stores halved width and height values from a record into the slot together with a pointer and a second pointer offset by a size value.
- `search_for_four_byte_tag`: It searches for a four-character tag.
- `frag_movem_movea_tst_beq_bsr_addq_bra_r`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `store_data_to_offsets_2`: Stores byte values to specific offsets in memory locations, calculates an offset based on input parameters, and updates multiple memory locations with the same pointer value.
- `frag_movem_movea_tst_beq_bsr_addq_bra_3`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a2, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `call_routine_four_times_3`: Calls another routine four times with different memory addresses using calculated offsets from input parameters to determine which routine to call each time.
- `frag_move_clr_rts_2`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then copies 255 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `update_cia_timers`: Looks up a record via a word index in d0 doubled and used as an offset into a table, then calls a copy routine four times with source offsets 0, 14, 28, and 42 from the record.
- `frag_btst_beq_move_sf_ror_rts_2`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then clears the memory at an offset from a2, then rotates d0 right by 1, then returns.
- `process_four_source_records`: Saves all registers, sets a6 to the custom chip base address, then calls another routine four times with a1 pointing to offsets 140, 172, 204, and 236 from a table in a5.
- `store_record_bytes_when_flagged_2`: When bit zero of the flag argument is set, stores two bytes of the value into a record, also stores a third byte when a status byte is clear, and clears one more byte.
- `configure_dma_channels`: Tests bits 0 through 3 of d0 individually; for each set bit it sets the corresponding bit in a byte at offset 58 from a record and writes the matching value (1, 2, 4, or 8) to the DMACON register at offset 150 from the custom chip base.
- `update_vertex_flags`: Saves registers d1 and a4 through a5, then calls another routine four times in succession with a4 set to offsets 140, 172, 204, and 236 from a table pointed to by a5.
- `frag_btst_beq_move_st_ror_rts_2`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag_2`: Loads a word value from a table through a pointer, uses it as an offset to load a byte from another table, then clears that byte and returns.
- `frag_movem_lea_subq_andi_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `run_frame_update_sequence`: Saves all registers, sets a6 to the custom chip base, then calls several subroutines in sequence.
- `decrement_counter_or_reload_five_2`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times_2`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts_2`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `advance_record_with_countdown`: Loads a pointer from offset 10 of a2, then checks a byte at offset 13 of that record.
- `perform_four_sequential_calls_2`: Calls four routines one after another and returns.
- `copy_record_and_write_dma_2`: When a field in the source record is set, copies about fourteen bytes of the record to a destination, writes the argument to the DMA control register, clears the source field and sets a status byte in a linked block to minus one.
- `execute_multiple_subroutines_2`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `step_value_with_delay_counter_2`: After one call to an unnamed routine, runs a delay counter; when it expires it reloads the counter and steps a 16-bit value up toward 63 or down toward zero, depending on a mode byte, and writes the result to a second record.
- `select_output_pair_from_record_2`: When a flag byte in the record is clear, writes a longword and a word to the output: the record's stored values if its count is nonzero, otherwise the source longword with a count of one.
- `call_routine_four_times_4`: Sets a register to one, then loads four source addresses and calls another routine on each one in turn, then returns.
- `load_channel_block_set_dma_2`: When a flag byte is set, writes the argument to the DMA control register, loads a block pointer from a table indexed by the record's channel number, copies fields from that block into the record and clears the flag.
- `execute_multiple_updates_2`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp_2`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_nop_bra_2`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bset_rts_2`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts_tst_bne_subq_move`: Short code fragment that clears bit 1 of a fixed memory address, then returns, then tests the memory at an offset from a1, then branches if the last result was not zero, then subtracts 3 from d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a3, then returns.
- `frag_subi_move_rts_3`: Short code fragment that subtracts 166 from d0, then copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_move_rts_4`: Short code fragment that subtracts 176 from d0, then copies 1 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_andi_lea_st_rts_2`: Short code fragment that subtracts 187 from d0, then masks d0 with 255, then loads the address of the memory at an offset from a5 into a1, then sets an indexed entry from a1 to all ones, then returns.
- `frag_st_rts_2`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_sf_rts_2`: Short code fragment that clears the memory at an offset from a1, then returns.
- `frag_lea_move_clr_dbra_rts_2`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 4 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_cmpi_bne_move_subi_rts_2`: Short code fragment that compares the memory at an offset from a2 with 255, then branches if the last result was not zero, then copies the memory at an offset from a2 to the memory at an offset from a2, then subtracts 209 from d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_tst_bne_move_rts_2`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 255 to the memory at an offset from a2, then returns.
- `frag_subq_move_rts_2`: Short code fragment that subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_subi_rts`: Short code fragment that subtracts 12 from the memory at an offset from a2, then returns.
- `frag_move_rts_7`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_move_rts_8`: Short code fragment that copies 32769 to the memory at an offset from a6, then returns.
- `frag_move_rts_9`: Short code fragment that copies 32770 to the memory at an offset from a6, then returns.
- `update_status_flag`: Compares a1 with four different offsets of a structure in a5 and writes a specific word value to offset 240 of a6 depending on which match is found.
- `frag_subi_tst_bne_move_rts_movem_movea`: Short code fragment that subtracts 86 from d0, then tests the memory at an offset from a2, then branches if the last result was not zero, then copies d0 to the memory at an offset from a2, then returns, then saves registers on the stack, then copies an address to a6, then copies 1 to a fixed memory address, then copies 15 to the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `dispatch_disk_command_by_type`: Clears fields at offsets 2, 3, 14, 18 (to 65535) and 20 of the structure in a5, saves the ADKCON register value at offset 22, then dispatches on a command number in d1 using cascading decrements to one of several handlers that select a disk drive, verify data, search a name table, or pulse control bits.
- `load_four_blocks_with_error_checks`: Sets bit 2 in a hardware register at a fixed address, clears the 16-bit field at offset 18 of the structure in a5, then calls a setup routine and an error-check routine.
- `select_disk_drive_and_verify_2`: If d0 is non-negative it adds 3 to d0, stores the result at offset 4 of the structure in a5, calls two subroutines, and returns.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `scan_buffer_for_position_match_2`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error_2`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `sum_word_array_elements`: Saves d7 and a1, loads 511 into d7 as a loop counter, then accumulates 512 word-sized values from memory pointed to by a1 (post-incrementing) into d1.
- `frag_move_btst_beq_rts_7`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_4`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_8`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_with_pattern_fill`: Writes hardware register values through a6, fills 80 words with the pattern 43690 into a buffer from a5 offset 10 followed by one word of 17545, then loops five times calling two subroutines while checking for the longword an address at the buffer position; on failure it writes 65531 to a5 offset 20.
- `step_counter_toward_target_via_gates`: Compares d0 against a word at offset 0 of the structure in a5 and returns if equal; otherwise, while the counter is below the target it pulses CIAB port B bits 1, 0, and 0 with delay calls between each step and increments the counter, or when above it pulses bits 1, 0, and 0 and decrements the counter, looping back until they match.
- `frag_bsr_move_moveq_rts_4`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_12`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal_2`: Calls a helper routine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_4`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit_2`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `merge_odd_even_bit_words_3`: Loops over pairs of source words from the buffer in a0, taking even-bit data from the first word shifted left by one and odd-bit data from the second word using masks 43690 and 21845, then writes one merged word per pair to the destination in a1.
- `frag_move_moveq_bsr_rts_10`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_11`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_4`: Reads the high byte of the vertical beam position from offset 6 of the structure in a6 in a tight loop, counting how many times it changes until the count reaches d0, providing a timing delay tied to display scanlines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `perform_bitwise_arithmetic_transform`: Decrements a longword at an absolute address by 6, clears two other global longwords, then performs a sequence of bitwise operations: shifts d0 into d4 and masks with d1, ORs d1 with a constant pattern, subtracts with extend from d3, XORs d3 into d1, shifts d0 right by 3 and ANDs with another mask into d3, adds d5 with extend to d2, and writes a constant longword onto the stack.
- `verify_disk_and_configure_timer`: Verifies chip identification by calling a configuration routine with parameters 35092 and count 50, then subtracts eight long values from a table against the result.
- `verify_chip_identification_sequence`: Calls a configuration routine with parameters 35092 and count 50, then subtracts eight long values from a table against the result and checks for a specific magic constant.
- `frag_sub_bmi_mulu_divu_cmp_blt_moveq_rt`: Short code fragment that subtracts d1 from d0, then branches if the last result was negative, then multiplies d0 by 100 (unsigned), then divides d0 by d1 (unsigned), then compares d0 with 2, then branches if the comparison was less, then loads 0 into d0, then returns, then shifts d5 left by d4.
- `frag_lea_move_mulu_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 25 to d1, then copies an address to d0, then multiplies d0 by 17 (unsigned), then adds 1 to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `read_disk_and_adjust_pointer`: Calls two subroutines in sequence, saving the second result in d5 and incrementing it.
- `frag_move_bmi_bsr_tst_beq`: Short code fragment that copies d5 to d0, then branches if the last result was negative, then calls another routine, then tests d6, then branches if the last result was zero, then tests d3, then branches if the last result was zero, then branches if the last result was negative.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then clears bit 7 of d0, then calls another routine, then loads 30 into d0, then jumps to another point in the code, then loads 255 into d0.
- `pulse_ciab_prb_bit_via_d2`: Writes d0 to CIAB port B, clears then sets the bit indexed by d2 plus 3 in d0, rewriting port B each time, then decrements d2 and returns.
- `configure_disk_parameters_and_wait`: Calls a subroutine then shifts d1 right by 1 and ORs it with 32768, storing the result twice at offset 36 of the structure in a1.
- `push_code_block_and_execute`: Copies a0 to a3, calls a setup routine, sets d1 to 32768, pushes 44 bytes of embedded code data onto the stack, writes that value twice to offset 36 of a structure in a1, adjusts the stack pointer past the block, calls an execution routine, and returns with d1 in d0.
- `push_alternate_code_block_and_execute`: Calls a setup routine, sets d1 to 32768, pushes 40 bytes of a different embedded code block onto the stack, writes that value twice to offset 36 of a structure in a1, adjusts the stack pointer past the block, calls an execution routine, and returns with d1 in d0.
- `write_hardware_registers`: Writes multiple constant values to specific offsets of a structure pointed to by a register, including values for disk length, pointer, sync word, DMA control, audio control, and interrupt request registers.
- `set_short_values`: Writes three constant short values to specific offsets of a structure pointed to by a register, setting values at offsets 156, 36, and 158 respectively.
- `frag_move_bsr_btst_beq_lea_moveq_rts`: Short code fragment that copies 3000 to d0, then calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then copies a1 to the memory at a2, then loads the address of the memory at an offset from a7 into a0, then copies the memory at a0 to the memory just below a0 (moving a0 down), then loads 0 into d0, then returns.
- `frag_move_lsr_moveq_sub_bpl_bsr_bra`: Short code fragment that copies d0 to the stack, then shifts d4 right by 1, then shifts d0 right by 1, then loads 0 into d1, then subtracts d4 from d0, then branches if the last result was not negative, then loads 227 into d7, then calls another routine, then copies the top of the stack to d4, then jumps to another point in the code.
- `read_disk_while_ready_pulsing`: Sets d1 to 85 and loops while bit 4 of CIAA_PRA is set, calling a read routine each iteration that pulses CIAB port B bits; after the loop it calls another routine, then returns the value computed as (85 minus remaining count) doubled in d0.
- `pulse_ciab_port_b_bit_zero`: Loops over d0 bytes, calls a read routine, clears bits zero and one of the returned value, writes it to CIAB port B, sets bit zero, rewrites it and delays four units.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_ori_addq_bclr_subq_clr_btst_b`: Short code fragment that copies a fixed memory address to d0, then merges 127 into d0, then adds 3 to d2, then clears bit d2 of d0, then subtracts 3 from d2, then clears a fixed memory address, then tests bit 0 of d4, then branches if the last result was zero, then clears bit 2 of d0, then returns.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `set_timer_and_return`: Writes 8 to CIAB control register A, then writes 204 to the timer low byte and 2 to the timer high byte, configuring a timer interval, and returns immediately.
- `push_data_on_stack`: Adjusts the global stack pointer variable by adding 44, adds 80 to the hardware stack pointer, then pushes a sequence of immediate long-word values onto the stack.
