# Game 5651 (Lemmings (1991)(Psygnosis)[Book Club][2238]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05651). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9614257 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 2 raw-word lines |
| Functions named and described | pass, 149 of 149 named (0 author symbols), 149 of 149 described (36 by rule, 34 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 320 of 320 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2238 of 2260 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4002223 |
| code | 8204 |
| data | 5602134 |
| padding | 1696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 273 | 41 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 367 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 361 | 21 |

## Cases handled

- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 81 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 141 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 56 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 42 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf: 1 logged loads cover 4608 bytes of the image
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf: blocks 11-1759 (bytes 5632-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).ipf#adf: blocks 2-1759 (bytes 1024-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf:bootblock

- `load_chip_segments_via_io`: Sets up an IO request structure in a1 with chip memory parameters (length 1024 at address 4608, segment type 2), calls AllocMem to allocate a DMA-safe buffer, then attempts DoIO three times with different chip memory addresses and lengths.

### Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf:bootblock

- `load_boot_block_modules`: Allocates memory for the boot block, then attempts to load three modules from specific addresses into it using DoIO. If successful, execution jumps to the loaded code at address a fixed address.

### logged disk load from Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf boot-block load

- `dispatch_disk_command_by_type`: Clears fields at offsets 0, 1, 12, 16 (set to -1) and 20 of the disk structure in a5, saves the ADKCON register value into offset 22, then dispatches on a command number in d1 via a chain of comparisons.
- `read_four_disk_blocks`: Calls a reset routine, sets bit 2 of the disk drive enable register at CIAB port B, clears the error field at offset 16 of the structure in a5, then calls a seek routine and checks the error flag at offset 20.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_track_via_direction_pulses`: Loops comparing a target track number in d0 against a 16-bit counter at offset 18 of the structure in a5, stepping the drive head one track at a time by toggling direction and step bits in CIAB_PRB with delay calls between each pulse.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_pulses_while_motor_active`: Loops calling a delay routine, then tests bit 4 of CIAA_PRA (the drive motor-on flag); while that bit is set it issues one step pulse by toggling direction and step bits in CIAB_PRB with delays between each.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf boot-block load

- `dispatch_disk_command`: Clears fields at offsets 0, 1, 12, 16 and 20 of the structure in a5, saves the ADKCON register value into offset 22, then dispatches on a command number in d1 (values 1 through 9) by calling various sub-routines for disk reset, track seeking, sector reading, or name-table searching.
- `read_four_blocks_verify_boot_block`: Calls a setup routine, sets bit 2 of the CIAB Port B register, clears the word at offset 16 of the disk structure in a5, and calls another routine.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `search_name_table_for_match_2`: Compares a 12-character name with up to 192 sixteen-byte table entries, stopping at the first match or at the end of the table.
- `read_sector_blocks_from_track_2`: Looks up the record for a track, scans a 12-slot sector map for the requested sector, updates the sector and half-track flags when they change and then reads blocks of 1024 bytes until the requested amount is used up.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `write_gap_and_sync_header_2`: Writes a block of alternating gap words and the disk sync word into a buffer, sets the disk controller for write mode, then tries up to six times to read back a header longword that matches an expected pattern, recording an error when none matches.
- `seek_track_via_direction_pulses_2`: Loops comparing a target track number in d0 against a 16-bit counter at offset 18 of the structure in a5, stepping the drive head one track at a time by toggling direction and step bits in CIAB_PRB with delay calls between each pulse.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `step_pulses_while_motor_active_2`: Loops calling a delay routine, then tests bit 4 of CIAA_PRA (the drive motor-on flag); while that bit is set it issues one step pulse by toggling direction and step bits in CIAB_PRB with delays between each.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words_2`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `configure_disk_drive_and_init`: Clears fields at offsets 2, 3, 14, 18 and 20 of the structure in a5, saves the ADKCONR register value into offset 22, then dispatches on a command number in d1 (values 1 through 10) to perform drive selection, disk data loading, or control-bit pulsing via helper routines.
- `load_disk_data_banks`: Calls a setup routine, sets bit 2 of CIAB port B, clears offset 18 of a structure in a5, then calls an initialization routine.
- `select_disk_drive_and_verify`: If d0 is non-negative it adds 3 to d0, stores the result at offset 4 of a structure in a5, calls two subroutines, and returns.
- `search_table_for_matching_string`: Searches a table of 191 entries, each 16 bytes apart, for a null-terminated string from a0 by comparing up to 12 bytes per entry against the corresponding table entry.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_disk_track_buffer`: Writes initial values to hardware registers at offsets 158, 126, 150 and 36 of a global structure in a6, fills 80 words with the value 43690 followed by one word 17545 into a buffer from a5+10, then retries up to five times calling two subroutines and checking whether the long at the buffer pointer equals a fixed address.
- `step_motor_to_target_track`: Compares a word at offset 0 of a structure in a5 against d0 and returns if equal.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Calls a subroutine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `interleave_bit_planes_from_words`: Reads pairs of 16-bit words from a source buffer in a0, shifts the first word left by one bit, masks it with 43690, masks the second word with 21845, ORs them together, and writes the result as a single word to the destination buffer in a1.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the video beam position at offset 6 of the structure in a6 changes, incrementing a counter each time it does.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bset_bra`: Short code fragment that sets bit d1 of d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `clear_four_longword_block`: Clears a block of 4 longwords (zeroes them) starting at offset 270 of the structure pointed to by a5, using a dbra loop that decrements d0 from 4 and writes zero through a4 after each store.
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

- `initialize_display_and_load_resources`: Calls several setup subroutines to configure bitplane pointers and display parameters, writes initial values into hardware registers through a6 and a global variable, checks for the presence of the Exec base, reads CIAA_PRA for bit 6, and if set calls four function pointers from fixed memory addresses while updating display configuration values.
- `handle_cia_interrupt_request`: Saves registers, reads the CIA-A interrupt control register at offset a fixed address, and tests bit 0; if set it calls a routine through a pointer in a table.
- `swap_bitplane_display_pointers`: Toggles a state byte at offset 32 of the structure in a5 by complementing it, then selects one of two chip memory addresses based on the result.
- `set_bitplane_pointers_five`: Writes five buffer pointers, stored as high and low words and spaced 8800 bytes apart, into the display list from a fixed start address.
- `set_bitplane_pointers_four`: Writes four buffer pointers, stored as high and low words and spaced 16000 bytes apart, into the display list from a fixed start address.
- `initialize_custom_coprocessor_registers`: Writes a fixed value to the coprocessor wait register at offset 80 of the custom chip base in a6, copies a long from offset 64 of the structure in a5 into offset 84, and sets several other custom registers including offsets 64, 66, 88, 100, and 102 to specific constants.
- `wait_for_beam_sync_loop`: Saves d1 into d2, calls a routine that busy-waits on the video beam vertical position, and checks the result; if zero it skips ahead.
- `frag_move_bsr_andi_lsr_cmp_bge_dbra_bra`: Short code fragment that copies 1000 to d0, then calls another routine, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 300, then branches if the comparison was greater or equal, then loops back while counting down d0, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `busy_wait_on_beam_position`: Busy-waits on the video beam's vertical position word until a fixed comparison of its high byte is met.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `unpack_iff_body_packbits_variant`: Decompresses the BODY chunk of an IFF file using run-length packing, with a different set of destination pointers and a four-entry table.
- `unpack_lz77_compressed_block`: Decodes an LZ77-compressed block by reading tokens from the bit-packed stream via the depacker helpers, emitting literal bytes or back-references to previously decoded data into the output buffer pointed to by a2.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.
- `fill_block_rows_with_word`: Runs sixteen passes and on each pass writes a word value repeatedly across a count of words into a destination buffer, calling routines to produce each value.
- `approach_word_by_nibble_steps`: Compares two 16-bit values nibble by nibble, adjusting the first value toward the second by adding or subtracting one at the low nibble level, then ten at the mid-nibble level, then one hundred at the high-nibble level, stopping early when all three nibbles match.
- `frag_movem_lea_st_move_addq_rte`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then sets the memory at an offset from a5 to all ones, then copies 32 to a fixed memory address, then adds 1 to the memory at an offset from a5, then restores saved registers from the stack, then returns from the exception.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_blt_clr_rts`: Short code fragment that calls frag_clr_tst_beq_rts, then compares the memory at an offset from a5 with 2, then branches if the comparison was less, then clears the memory at an offset from a5, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 250 to d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_disk_command_by_type_2`: Saves registers, clears fields at offsets 2, 3, 14, and 20 of the structure in a5, saves ADKCONR to offset 22, then dispatches on a command number in d1 via sequential decrement tests.
- `load_four_bitplane_chunks_from_disk`: Calls an initialization routine, sets bit 2 of CIAB_PRB to stop the disk motor, calls a hardware setup routine, then loads four consecutive 1024-byte chunks from disk by calling a read subroutine with incrementing chunk indices and destination offsets, checking after each chunk whether an error flag at a5 offset 20 is set.
- `handle_disk_drive_eject_sequence`: If d0 is non-negative it stores a frame byte and calls two subroutines; otherwise it enters a loop that clears motor and selected drive bits in CIAB_PRB, waits up to 400 iterations polling bit 5 of CIAA_PRA for the ready signal, advances through drive positions 3 to 5, and sets a status word at a5 offset 20 to 65528 on timeout or clears it when a matching longword is found in a data structure.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `scan_buffer_for_position_match_2`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error_2`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_4`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_7`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_4`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_8`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_chip_memory_pattern`: Writes hardware register values through a6, fills 80 words with the pattern 43690 followed by one word of 17545 into a buffer from a5 offset 10, then loops five times calling two subroutines while checking for the longword a fixed address at the buffer position; on failure it writes 65531 to a5 offset 20.
- `step_bit_via_cia_shift_register`: Loops comparing a word at a5 offset 0 against d0, clocking one bit through the CIA parallel register by toggling bits 1 and 0 of CIAB_PRB with delay calls between each toggle, then incrementing or decrementing the counter at a5 offset 0 depending on direction, until the two values match.
- `frag_bsr_move_moveq_rts_4`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_12`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `clock_bits_while_fire_held`: Loops calling a helper and testing bit 4 of CIAA_PRA; while that bit is set it clocks one data bit through CIAB_PRB by setting bit 1, clearing bit 0, then setting bit 0 with delay calls between each step; when the fire button is released it clears the word at a5 offset 0 and returns.
- `frag_bclr_move_bsr_rts_4`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit_2`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `merge_odd_even_bit_words_3`: Loops over pairs of source words from a0, shifting the first word left by one bit and masking with 43690 to extract odd-position bits, masking the second word with 21845 for even-position bits, then OR-ing them together and writing the merged result as one word to the destination in a1.
- `frag_move_moveq_bsr_rts_10`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_11`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_4`: Reads the high byte of a 16-bit video beam position word at a6 offset 6 repeatedly, counting each time that value changes, and returns once the count reaches the number given in d0.
