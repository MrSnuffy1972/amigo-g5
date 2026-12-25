# Game 5651 (Lemmings (1991)(Psygnosis)[Book Club][2238]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05651). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9637463 top-level bytes in 16 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 33 raw-word lines |
| Functions named and described | pass, 328 of 328 named (0 author symbols), 328 of 328 described (117 by rule, 72 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2581 of 2583 (99.92%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5129 of 5151 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 4013276 |
| code | 18336 |
| data | 5604155 |
| padding | 1696 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf:bootblock | 1 | 37 | 1 |
| Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf:bootblock | 1 | 37 | 1 |
| logged disk load from Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf boot-block load | 1 | 412 | 21 |
| logged disk load from Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf boot-block load | 1 | 412 | 21 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 119 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 879 | 37 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 568 | 76 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 598 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1467 | 116 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 622 | 24 |

## Cases handled

- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0: AmigaDOS; T0.1-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: Unformatted; T1.0-79.1: Unformatted*)
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[Book Club][2238]/Lemmings (1991)(Psygnosis)[Book Club][2238](Disk 1 of 2).ipf#adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-deep-lemclick): 96 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 444 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 272 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 389 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-lemclick): 793 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 590 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 174 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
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

- `advance_scroll_and_update_counter`: Increments a 16-bit counter at offset 144 of the structure in a5, computes a table address from the quotient shifted left by four bits plus a base offset, and writes that address along with several fixed values into a hardware register block pointed to by a6, waiting on bit 6 of byte 2 of that block between each write.
- `increment_cycle_counter`: Increments a cycle counter in a global variable and calls another routine twice to perform additional processing.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words`: Stores its two 16-bit inputs into a pair of global variables.
- `initialize_copper_display_list`: Computes grid dimensions from the level data structure in a5, stores them at offsets 14 and 16 of that structure, then builds a Motorola 68000-style copper display list in chip memory starting at offset 64 of the structure in a6.
- `compute_grid_position_offset`: Counts how many steps of 16 fit between a coordinate and the boundaries stored at offsets 4, 6, and 2 of the structure in a5, storing the result as a word count at offset 18.
- `save_registers_and_jump_forward`: Writes the constant 33296 as a word to offset 150 of the structure in a6, saves registers d2-d4 and d6-a3 from a table on the stack, zeroes d0 and d1, pushes a code address onto the stack, pops it into offset 16 of the stack, then executes an illegal instruction that transfers control to subsequent code.
- `frag_movem_pea_move_movea`: Short code fragment that saves registers on the stack, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then copies a7 to a0.
- `build_stack_frame_for_trap`: Copies the stack pointer from a0, restores all data and address registers from a table, pushes ten long-word constants onto the new stack including an rts opcode and parameter values, masks d6 with 42783, stores the final stack pointer into a global variable, raises the processor interrupt priority via ori on sr, advances the global by 6, and loads -123 into d1.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_neg_bvs`: Short code fragment that negates d4, then branches if the overflow flag is set.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `dispatch_disk_command_switch`: Clears fields at offsets 20, 18, 14, 3, and 2 of the structure in a5, saves the ADKCON register value into offset 22, then dispatches on d1 via a chain of subq-and-branch comparisons to one of several command handlers.
- `initialize_disk_and_read_four_tracks`: Saves registers, calls a setup subroutine, sets bit 2 of CIAB port B, clears the word at offset 18 of the structure in a5, then calls another subroutine.
- `run_joystick_selection_loop`: If the input value in d0 is non-negative, adds 3 to it, stores the result as a byte at offset 4 of the structure in a5, calls two subroutines, and returns.
- `compare_strings_in_entry_table`: Compares up to 12 bytes from the buffer in a0 against each entry of a table pointed to by offset 6 of the structure in a5, where entries are spaced 16 bytes apart and there are 191 entries.
- `scan_buffer_for_position_match`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_3`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_3`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_6`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_display_and_verify_pattern`: Writes initial values to hardware registers at offsets 158, 126, and 150 of the structure in a6, fills 80 words with 43690 followed by one word of 17545 into the buffer from offset 10 of the structure in a5, then loops up to 5 times calling two subroutines while writing 16384 and 39015 to offset 36.
- `step_counter_toward_target_with_pulses`: Compares d0 against the word at offset 0 of the structure in a5 and returns if equal.
- `frag_bsr_move_moveq_rts_3`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_7`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal`: Calls a helper routine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_3`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `interleave_bit_halves_of_word_pairs`: Reads pairs of 16-bit words from the buffer in a0, shifts the first word left by 1 and masks it with 43690, masks the second word with 21845, combines them with a bitwise OR, and writes the result as one word to the output buffer in a1.
- `frag_move_moveq_bsr_rts_8`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_9`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_3`: Waits until the high byte of the word at offset 6 of the structure in a6 changes, counting each change as one raster line.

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
- `initialize_hardware_audio_registers`: Saves all data and address registers, sets a6 to the custom chip base address a fixed address, loads a table address into a5 and calls an initialization subroutine, then calls two more subroutines with d0 set to 0 (with a2 pointing to another table) and 15 respectively.
- `frag_lea_clr_cmpa_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of the memory at an offset from a5 into a4, then clears the memory at a3 (advancing a3), then compares a4 with a3, then branches if the last result was not zero, then returns.
- `frag_move_bsr_moveq_rts`: Short code fragment that copies d0 to the stack, then calls another routine, then loads 1 into d0, then calls another routine (2 times in a row), then copies the top of the stack to d0, then returns.
- `update_slot_size_and_pointers`: Looks up a slot, calls one routine and stores halved width and height values from a record into the slot together with a pointer and a second pointer offset by a size value.
- `search_for_four_byte_pattern`: Scans forward from the pointer in a0 comparing four bytes of d0 (rotated left by 8) against consecutive memory locations.
- `frag_suba_movem_rts`: Short code fragment that subtracts a0 from a0, then restores saved registers from the stack, then returns.
- `frag_movem_movea_tst_beq_bsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a1, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `store_data_to_offsets`: Stores byte values to specific offsets in memory locations, calculates an offset based on input parameters, and updates multiple memory locations with the same pointer value.
- `frag_movem_movea_tst_beq_bsr_addq_bra_2`: Short code fragment that saves registers on the stack, then copies the memory at a0 to a2, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then calls another routine, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `call_routine_four_times`: Calls another routine four times with different memory addresses using calculated offsets from input parameters to determine which routine to call each time.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a3 to the memory at an offset from a3, then copies 255 to the memory at an offset from a3, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `update_cia_timer_registers`: Copies four groups of bytes from a record into four destination buffers by calling another routine, then writes the low and high bytes at offsets 56 and 57 of the record to the CIAA timer low and high registers if the byte at offset 56 is not -1.
- `frag_btst_beq_move_sf_ror_rts`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then clears the memory at an offset from a2, then rotates d0 right by 1, then returns.
- `process_four_records_and_finalize`: Sets a6 to the custom chip base, saves d0 into d1, then calls another routine four times with destination addresses at offsets 140, 172, 204, and 236 from a table in a5, and finally calls one more routine before returning.
- `store_record_bytes_when_flagged`: When bit zero of the flag argument is set, stores two bytes of the value into a record, also stores a third byte when a status byte is clear, and clears one more byte.
- `configure_dma_audio_channels`: Tests bits 0 through 3 of d0; for each set bit it sets the corresponding bit in a byte at offset 58 of a record and writes values 1, 2, 4, or 8 to the DMACON register at offset 150 from the custom chip base, then calls another routine with d0 zeroed.
- `update_four_record_flags`: Calls another routine four times in succession, each time passing a different destination address computed as offsets 140, 172, 204, and 236 from a table base in a5.
- `frag_btst_beq_move_st_ror_rts`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag`: Loads a word value from a table through a pointer, uses it as an offset to load a byte from another table, then clears that byte and returns.
- `frag_movem_lea_subq_andi_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `run_main_update_sequence`: Calls three routines in sequence, then tests a word at offset 268 of a global structure; if that word is zero it calls four more routines, otherwise it skips them and returns after restoring registers.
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

- `run_lem_click_intro_sequence`: Initializes display registers and copies sprite data from a table, then enters a repeating sequence of timed waits polling the fire button on CIAA_PRA while decrementing a countdown at offset 60 of the structure in a5.
- `accumulate_bounding_box_coordinates`: Loops eight times over entries spaced 10 bytes apart in a table starting at a fixed address; for each entry with a positive count, it reads two 16-bit values from a pointer's target at offsets 2 and 4, adds them to running totals at offsets 0 and 2 of the current entry, advances the pointer by 8, and calls another routine.
- `accumulate_displacement_into_totals`: Reads a 32-bit value from a pointer stored at offset 48 of the structure in a5; if nonzero and not -1, it adds the low and high 16-bit halves to the values at offsets 44 and 46 respectively, then increments the pointer by 4 and stores the updated totals back.
- `reset_sprite_on_frame_wrap`: Increments a frame counter at offset 62 of the structure in a5; when it reaches 15 it clears the counter, then loops over eight sprite slots searching for one whose active flag is not 1 and initializes it with fixed position values 230 and 83, a pointer to a data table, and an active flag of 1.
- `reset_sprite_with_beam_position`: Increments a frame counter at offset 62; when it reaches 23 it clears the counter, then loops over eight sprite slots finding one whose active flag is not 1 and initializes it with an x-position derived from a hardware register masked to 7 bits plus 140, a y-position of -76, a pointer to a data table, and an active flag of 1.
- `toggle_sprite_pattern_on_frame_wrap`: Increments a frame counter at offset 62; when it reaches 23 and a byte at offset 34 is zero, it clears the counter, toggles a byte at offset 35, then loops over eight sprite slots finding one whose active flag is not 1 and initializes it with position values 320 and 62, a pointer selected based on the toggled byte, and an active flag of 1; if the toggle wraps to zero it also sets the byte at offset 34 to -1.
- `check_flag_and_set_display_parameters`: Tests a byte at offset 35 of the structure in a5 and branches away if nonzero; otherwise stores zero into that byte, then writes specific word values (205, 220, and 1) into offsets 0, 2, and 4 of a structure pointed to by a0, and stores a pointer from a1 into offset 6 of the same structure.
- `init_gameplay_mode`: Initializes display parameters, sets up bitplane pointers via helper routines, checks CIAA_PRA for fire button input, and configures game mode state variables accordingly.
- `handle_cia_interrupt_request`: Saves registers d0-d1 and a4-a6, reads the CIA-A interrupt control register at address a fixed address, tests bit 0, and if set calls another routine through a jump table at offset 64 of a base in a4; then writes the value 8 to the custom chip interrupt request register at offset 156 of the hardware base in a6 before restoring registers and returning from exception.
- `swap_bitplane_buffer_pointers`: Toggles a state byte between two frame buffer addresses and writes five buffer pointers into the display list, each stored as a high and a low word and spaced 8800 bytes apart.
- `set_bitplane_pointers_five`: Writes five buffer pointers, stored as high and low words and spaced 8800 bytes apart, into the display list from a fixed start address.
- `set_bitplane_pointers_four`: Writes four buffer pointers, stored as high and low words and spaced 16000 bytes apart, into the display list from a fixed start address.
- `initialize_display_control_registers`: Writes specific values into offsets 80, 84, 66, 64, 100, 102, and 88 of the structure in a6, copying a long word from offset 64 of the structure in a5 to offset 84; then tests bit 6 of the byte at offset 2 of the structure in a6 and branches back if set, otherwise returns.
- `wait_beam_and_clear_screen_region`: Saves d1 into d2, calls a routine that busy-waits on the video beam position, and if the result is zero branches away; otherwise writes 5000 to offset 384 of the structure in a6, calls the beam wait routine again, writes 0 to the same offset, then loops 31 times decrementing d0 while calling the beam wait routine each iteration before restoring d1 from d2 and branching back.
- `frag_move_bsr_andi_lsr_cmp_bge_dbra_bra`: Short code fragment that copies 1000 to d0, then calls another routine, then copies the memory at an offset from a6 to d1, then masks d1 with an address, then shifts d1 right by 8, then compares d1 with 300, then branches if the comparison was greater or equal, then loops back while counting down d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `busy_wait_on_beam_position`: Busy-waits on the video beam's vertical position word until a fixed comparison of its high byte is met.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a location in the code into a1, then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then copies an address to the memory at a1 (advancing a1), then jumps to another point in the code.
- `unpack_iff_body_packbits_variant`: Decompresses the BODY chunk of an IFF file using run-length packing, with a different set of destination pointers and a four-entry table.
- `decode_lemming_compressed_chunk`: Decodes one compressed chunk of data by reading control bits from the bit-buffer stream: a zero control bit means copy a literal byte (with a count read as 3 or 8 bits), while a one control bit triggers an LZ77-style back-reference whose offset and length are read via variable-width bit fields, copying bytes backward from earlier in the output buffer.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `shift_bit_buffer_by_count`: Shifts a 32-bit bit buffer right by a count of bits, pulling in the previous longword from memory whenever the buffer empties and setting its top bit.
- `fill_block_rows_with_word`: Runs sixteen passes and on each pass writes a word value repeatedly across a count of words into a destination buffer, calling routines to produce each value.
- `approach_word_by_nibble`: Compares two 16-bit values nibble by nibble from the least significant to the most significant, adjusting the value in d1 toward the target in d0 by adding or subtracting one at each nibble level.
- `frag_movem_lea_st_move_addq_rte`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then sets the memory at an offset from a5 to all ones, then copies 32 to a fixed memory address, then adds 1 to the memory at an offset from a5, then restores saved registers from the stack, then returns from the exception.
- `frag_clr_tst_beq_rts`: Short code fragment that clears the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `frag_bsr_cmpi_blt_clr_rts`: Short code fragment that calls frag_clr_tst_beq_rts, then compares the memory at an offset from a5 with 2, then branches if the comparison was less, then clears the memory at an offset from a5, then returns.
- `frag_move_bsr_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 250 to d0, then calls another routine, then loops back while counting down d0, then copies the top of the stack to d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_row_geometry_fields_2`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words_2`: Stores its two 16-bit inputs into a pair of global variables.
- `setup_blitter_for_layer`: Computes tile dimensions from a level descriptor table in a5, stores them at offsets 14 and 16 of that table, then configures a hardware blitter state block pointed to by a6 with source and destination addresses, dimensions, and control words.
- `compute_scroll_offset_and_bounds`: Counts how many 16-pixel steps a horizontal coordinate can move within bounds stored at offsets 4 and 6 of a structure in a5, storing the result at offset 18.
- `initialize_structure_and_dispatch_command`: Calls another routine via a function pointer stored in a global variable, then writes the value 32767 as two 16-bit words at offsets 150 and 154 of the structure pointed to by a6.
- `update_pointer_table`: Flips a bit in a byte at an offset from a5, then if that bit is not zero, sets two longwords in a structure, and loops a certain number of times to write a value and an incremented pointer into a table.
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
- `initialize_dma_and_cia_registers`: Saves registers, sets a6 to the custom chip base and a5 to a data table, then calls several subroutines in sequence.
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
- `copy_records_and_update_cia_timer`: Indexes into a table by shifting d0 left by one, then calls a copy routine four times to transfer data from four source offsets into destination records.
- `frag_btst_beq_move_sf_ror_rts_2`: Short code fragment that tests bit 0 of d0, then branches if the last result was zero, then copies a3 to the memory at an offset from a2, then copies 0 to the memory at an offset from a2, then clears the memory at an offset from a2, then rotates d0 right by 1, then returns.
- `process_four_records_then_finalize`: Sets a6 to the custom chip base address and calls a subroutine four times in sequence, each time passing a different offset from a table in a5 as the source pointer in a1.
- `store_record_bytes_when_flagged_2`: When bit zero of the flag argument is set, stores two bytes of the value into a record, also stores a third byte when a status byte is clear, and clears one more byte.
- `configure_dma_channels_from_bits`: Tests bits 0 through 3 of d0 and for each set bit, sets the corresponding bit in a byte at offset 58 of a record and writes the matching value (1, 2, 4, or 8) to the DMACON register at offset 150.
- `update_four_vertex_flag_entries`: Calls a subroutine four times in sequence, each time passing a different offset from a table in a5 as the pointer in a4.
- `frag_btst_beq_move_st_ror_rts_2`: Short code fragment that tests bit 0 of d1, then branches if the last result was zero, then copies 1 to the memory at an offset from a4, then copies d0 to the memory at an offset from a4 (2 times in a row), then sets the memory at an offset from a4 to all ones, then rotates d1 right by 1, then returns.
- `load_and_clear_flag_2`: Loads a word value from a table through a pointer, uses it as an offset to load a byte from another table, then clears that byte and returns.
- `frag_movem_lea_subq_andi_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then copies an indexed entry from a4 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_st_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then sets an indexed entry from a4 to all ones, then restores saved registers from the stack, then returns.
- `frag_movem_lea_subq_andi_sf_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then subtracts 1 from d0, then masks d0 with 255, then clears an indexed entry from a4, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_clr_dbra_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a5, then loads the address of the memory at an offset from a5 into a4, then copies 4 to d0, then clears the memory at a4 (advancing a4), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `run_frame_update_pipeline`: Sets up the custom chip base in a6 and a data table in a5, then calls several subroutines in sequence.
- `decrement_counter_or_reload_five_2`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times_2`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts_2`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `decrement_count_advance_pointer`: Follows a pointer from offset 10 of a2, then checks a byte at offset 13 of that pointed-to structure.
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
- `dispatch_disk_command_by_type_2`: Clears fields at offsets 2, 3, 14, 18, and 20 of the structure in a5, saves the ADKCONR register value into offset 22, then dispatches on a command number in d1 using a chain of decrements.
- `load_four_disk_track_banks`: Calls a setup routine, sets bit 2 in CIAB port B data, clears the 16-bit field at offset 18 of the structure in a5, then calls another routine and checks the error flag at offset 20.
- `pulse_disk_motor_and_poll_drive`: If d0 is non-negative, adds 3 to it, stores the result as a byte at offset 4 of the structure in a5, calls two subroutines, and returns.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `scan_buffer_for_position_match_2`: Looks up a table entry from a nibble of the argument, then scans a large buffer for the low byte of that argument.
- `compare_value_and_mark_error_2`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts_4`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_7`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_4`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_8`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `initialize_display_and_verify_pattern_2`: Writes several values to custom chip registers, fills a buffer pointed to by offset 10 of a5 with the pattern 43690 repeated 80 times followed by 17545, then loops five times calling two subroutines while checking whether the buffer contains the longword a fixed address.
- `step_counter_toward_target_via_gia`: Loops comparing a word at offset 0 of a structure in a5 against d0, toggling bits 0 and 1 of the CIAIB port B data register at a fixed address and calling helper routines between each toggle to step the counter up or down by one until it matches the target.
- `frag_bsr_move_moveq_rts_4`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_12`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_disk_ready_signal_2`: Calls a helper routine, then tests bit 4 of CIAA_PRA; if that bit is clear it zeroes the word at offset 0 of the structure in a5 and returns.
- `frag_bclr_move_bsr_rts_4`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `pulse_selected_control_bit_2`: Sets bit seven and a bit selected by a frame byte's low three bits in a global control value, calls a helper, clears the selected bit, calls another helper, then sets it again.
- `merge_odd_even_bit_words_3`: Loops over pairs of source words pointed to by a0, taking the even bits from the first word shifted left by one and combining them with the even bits of the second word using masks 5555 and AAAA, then writes one merged word per pair to the destination in a1.
- `frag_move_moveq_bsr_rts_10`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_11`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_4`: Waits until the high byte of the video beam vertical position register at offset 6 of the structure in a6 changes, counting each change as one raster line.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `manipulate_registers_with_masks`: Decrements a longword at an absolute address by 6, clears two other global longwords, adds d0 to a4, shifts d4 left by d0 bits and masks into d1.
- `verify_disk_and_configure_timer`: Calls a chip identification verification routine with parameters 35092 and count 50, then reads the disk through two subroutines saving and incrementing a result in d5.
- `verify_chip_identification_sequence`: Calls a configuration routine with parameters 35092 and count 50, then subtracts eight long values from a table against the result and checks for a specific magic constant.
- `frag_sub_bmi_mulu_divu_cmp_blt_moveq_rt`: Short code fragment that subtracts d1 from d0, then branches if the last result was negative, then multiplies d0 by 100 (unsigned), then divides d0 by d1 (unsigned), then compares d0 with 2, then branches if the comparison was less, then loads 0 into d0, then returns, then shifts d5 left by d4.
- `frag_lea_move_mulu_addq_dbra_rts`: Short code fragment that loads the address of a location in the code into a0, then copies 25 to d1, then copies an address to d0, then multiplies d0 by 17 (unsigned), then adds 1 to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `read_disk_and_adjust_pointer`: Calls two subroutines in sequence, saving the second result in d5 and incrementing it.
- `frag_move_bmi_bsr_tst_beq`: Short code fragment that copies d5 to d0, then branches if the last result was negative, then calls another routine, then tests d6, then branches if the last result was zero, then tests d3, then branches if the last result was zero, then branches if the last result was negative.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then clears bit 7 of d0, then calls another routine, then loads 30 into d0, then jumps to another point in the code, then loads 255 into d0.
- `pulse_ciab_prb_bit_via_d2`: Writes d0 to CIAB port B, clears then sets the bit indexed by d2 plus 3 in d0, rewriting port B each time, then decrements d2 and returns.
- `configure_disk_parameters_and_wait`: Calls a subroutine then shifts d1 right by 1 and ORs it with 32768, storing the result twice at offset 36 of the structure in a1.
- `push_code_block_and_execute`: Copies a0 to a3, calls a setup routine, sets d1 to 32768, pushes 44 bytes of embedded code data onto the stack, writes that value twice to offset 36 of a structure in a1, adjusts the stack pointer past the block by 44 bytes, calls an execution routine with a2 pointing to the pushed code, and returns with d1 in d0.
- `push_alternate_code_block_and_execute`: Calls a setup routine, sets d1 to 32768, pushes 40 bytes of a different embedded code block onto the stack, writes that value twice to offset 36 of a structure in a1, adjusts the stack pointer past the block by 40 bytes, calls an execution routine with a2 pointing to the pushed code, and returns with d1 in d0.
- `write_hardware_registers`: Writes multiple constant values to specific offsets of a structure pointed to by a register, including values for disk length, pointer, sync word, DMA control, audio control, and interrupt request registers.
- `set_short_values`: Writes three constant short values to specific offsets of a structure pointed to by a register, setting values at offsets 156, 36, and 158 respectively.
- `frag_move_bsr_btst_beq_lea_moveq_rts`: Short code fragment that copies 3000 to d0, then calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was zero, then copies a1 to the memory at a2, then loads the address of the memory at an offset from a7 into a0, then copies the memory at a0 to the memory just below a0 (moving a0 down), then loads 0 into d0, then returns.
- `frag_move_lsr_moveq_sub_bpl_bsr_bra`: Short code fragment that copies d0 to the stack, then shifts d4 right by 1, then shifts d0 right by 1, then loads 0 into d1, then subtracts d4 from d0, then branches if the last result was not negative, then loads 227 into d7, then calls another routine, then copies the top of the stack to d4, then jumps to another point in the code.
- `read_disk_while_ready_pulsing`: Sets d1 to 85 and loops while bit 4 of CIAA_PRA is set, calling a read routine each iteration that pulses CIAB port B bits zero and one.
- `pulse_ciab_port_b_bit_zero`: Loops over d0 bytes, calls a read routine, clears bits zero and one of the returned value, writes it to CIAB port B, sets bit zero, rewrites it and delays four units.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `frag_move_ori_addq_bclr_subq_clr_btst_b`: Short code fragment that copies a fixed memory address to d0, then merges 127 into d0, then adds 3 to d2, then clears bit d2 of d0, then subtracts 3 from d2, then clears a fixed memory address, then tests bit 0 of d4, then branches if the last result was zero, then clears bit 2 of d0, then returns.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `initialize_timer_and_process_table`: Writes 8 to CIAB_CRA, 204 to CIAB_TAHI, and 2 to CIAB_TALO to configure the timer, then returns.
- `push_large_code_block_setup`: Adds 68 to a global longword, advances the stack pointer by 80 bytes, then pushes 84 bytes of embedded code data onto the stack.
