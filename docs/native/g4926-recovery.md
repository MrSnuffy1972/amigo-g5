# Game 4926 (Shadow Warriors (1990-07-17)(Ocean)[0830]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04926). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (9238671 top-level bytes in 79 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 1 raw-word lines |
| Functions named and described | pass, 59 of 59 named (0 author symbols), 59 of 59 described (31 by rule, 19 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 370 of 370 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 756 of 756 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3763114 |
| code | 2816 |
| data | 5460405 |
| padding | 48 |
| unused | 12288 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).adf:bootblock | 1 | 156 | 14 |
| Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).ipf#adf:bootblock | 1 | 156 | 14 |
| Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).adf:bootblock | 1 | 8 | 2 |
| Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).ipf#adf:bootblock | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 84 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 35 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 262 | 3 |

## Cases handled

- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).ipf#adf: custom-format (non-DOS) disk, 1756 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-0.1: AmigaDOS; T1.0-69.1: Unformatted*; T70.0-79.1: Unformatted)
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).ipf#adf: custom-format (non-DOS) disk, 1748 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 687 of the 806 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- prefix run f150 ignored: it logged 121175 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 121175 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 84 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 35 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 204 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).adf: blocks 2-387 (bytes 1024-198656) outside the filesystem hold data, not code (opcode density 0.019, entropy 5.05)
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).adf: blocks 390-1759 (bytes 199680-901120) hold 32 packed streams (BK: ByteKiller) found by scanning, 94% of the bytes
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).ipf#adf: blocks 2-387 (bytes 1024-198656) outside the filesystem hold data, not code (opcode density 0.019, entropy 5.05)
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).ipf#adf: blocks 390-1759 (bytes 199680-901120) hold 32 packed streams (BK: ByteKiller) found by scanning, 94% of the bytes
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).adf: blocks 2-11 (bytes 1024-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.44)
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).adf: blocks 22-1759 (bytes 11264-901120) hold ASCII text
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).ipf#adf: blocks 2-11 (bytes 1024-6144) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.44)
- Shadow Warriors (1990-07-17)(Ocean)[0830]/Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).ipf#adf: blocks 22-1759 (bytes 11264-901120) hold ASCII text

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).adf:bootblock

- `frag_bra_lea_movea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then loads the address of a fixed memory address into a1, then copies a1 to a2, then copies 255 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to the address in a2.
- `initialize_boot_load_disk`: Sets supervisor state, clears DMA control, configures custom chip registers, modifies CIA register 256 with specific bit patterns, and calls a delay routine ten times.
- `frag_movea_move_cmpi_bne_clr_jmp_2`: Short code fragment that copies 740 to a5, then copies a5 to a7, then copies a5 to the memory at an offset from a6, then compares the memory at an offset from a6 with 80, then branches if the last result was not zero, then copies 32767 to a fixed memory address, then clears a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_bsr_clr_bra_2`: Short code fragment that calls configure_disk_io_and_wait, then clears the memory at an offset from a6, then calls iterate_disk_side_counter, then jumps to another point in the code.
- `iterate_disk_side_counter`: Calls a marker-scanning routine, increments a byte at offset 0 of the structure in a6, and loops back until it reaches 11.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `configure_disk_io_and_wait`: Modifies a byte in the CIA partner data register based on bit 0 of a word at offset 6 of the structure in a6, sets several custom chip registers including disk path, sync, and length, then enters a nested loop that polls bit 1 of the interrupt request register up to five times; if the bit is never set it clears the interrupt and resets the disk length register before returning.
- `scan_marker_and_copy_words`: Scans a table for consecutive 17545 markers, then copies 128 words from a source buffer into a global pointer list via a helper routine.
- `frag_lea_bsr_ror_move_cmp_beq_bra_2`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then calls frag_move_and_add_or_rts, then rotates d0 right by 8, then copies the memory at an offset from a6 to d1, then compares d0 with d1, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `fill_pointer_table_from_routine`: Calls another routine 128 times, storing each returned long value into consecutive slots of a table whose write pointer is held in a global variable at offset 2.
- `frag_move_and_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then adds d0 to d0, then masks d1 with d7, then merges d1 into d0, then returns.
- `pulse_cia_port_bit`: Loads the CIA chip base addresses, reads a byte at offset 256 of the first CIA register block into d0, clears bit 0 and writes it back, then increments d0 by 1 and writes the result back to the same offset.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.

### Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 1 of 2).ipf#adf:bootblock

- `copy_boot_block_to_ram`: Branches over a short setup block that loads addresses, then enters a loop that copies 256 longwords (1024 bytes) from the source address in a0 to the destination at 7c000 in a1 using dbra.
- `initialize_boot_and_poll_drive`: Sets the supervisor state, clears DMA control, configures interrupt priority and enable registers in the custom chip, then modifies CIA register 256 by clearing bits and setting specific flags.
- `frag_movea_move_cmpi_bne_clr_jmp`: Short code fragment that copies 740 to a5, then copies a5 to a7, then copies a5 to the memory at an offset from a6, then compares the memory at an offset from a6 with 80, then branches if the last result was not zero, then copies 32767 to a fixed memory address, then clears a fixed memory address (3 times in a row), then jumps to another point in the code.
- `frag_bsr_clr_bra`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_bne_move_btst_bra`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a6, then compares the memory at an offset from a6 with 11, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then tests bit 0 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `configure_disk_io_and_wait_2`: Modifies a byte in the second CIA data register based on bit 0 of a word at offset 6 of the structure in a6, sets several custom chip registers including DSKSYNC to 17545, ADKCON, and DSKLEN, then enters nested loops that poll bit 1 of the interrupt request register up to 30 times total.
- `verify_disk_sync_markers`: Loads a table address into a0, sets d7 to an address, loads another address into a6, then compares two consecutive words at offsets from a0 against the value 17545.
- `frag_lea_bsr_ror_move_cmp_beq_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then calls another routine, then rotates d0 right by 8, then copies the memory at an offset from a6 to d1, then compares d0 with d1, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_lea_movea_moveq_bsr_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a6 to a5, then loads 127 into d6, then calls another routine, then copies d0 to the memory at a5 (advancing a5), then loops back while counting down d6, then copies a5 to the memory at an offset from a6, then returns.
- `frag_move_and_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then adds d0 to d0, then masks d1 with d7, then merges d1 into d0, then returns.
- `toggle_cia_port_bit_low`: Loads CIA chip base addresses, reads the byte at offset 256 of the first CIA register block into d0, clears bit 0 and writes it back, then increments d0 by 1 and stores the result to the same offset.
- `frag_move_lsr_btst_beq_rts_2`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts_2`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.

### Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).adf:bootblock

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### Shadow Warriors (1990-07-17)(Ocean)[0830](Disk 2 of 2).ipf#adf:bootblock

- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp_2`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_timer_reload_counter`: Decrements the word at offset 0 of the structure in a0 and increments the word at offset 2.
- `frag_move_add_jmp`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `advance_timer_set_state_flag`: Increments a counter at offset 24 of the structure in a0; when it exceeds 27, clears it and sets the word at offset 22 to one.
- `frag_move_add_jmp_2`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `toggle_flag_advance_phase_counter`: Inverts the word at offset 24 of the structure in a0; if the result is nonzero it returns.
- `clear_flag_decrement_timer_check_limit`: Clears the word at offset 16 of the structure in a0, then inverts the word at offset 24; if the result is nonzero it returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_3`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `toggle_flag_cycle_counter_trigger_event`: Inverts the word at offset 24 of the structure in a0; if nonzero it returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_4`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `toggle_flag_decrement_counters_set_state`: Inverts the word at offset 24 of the structure in a0; if nonzero it returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_5`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `advance_timer_manage_phase_transitions`: Increments a counter at offset 24 of the structure in a0; if it is below 23 it increments offset 22 and returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_audio_channels_and_effects`: Increments a global frame counter; every fifth invocation it triggers DMA audio playback with a delay loop, then updates AUD0 through AUD3 length registers from pending values.
- `process_sprite_command`: Extracts a nibble from a byte at offset 2 of the structure in a6 and branches based on its value; processes movement and table lookup operations depending on the nibble value, storing results at offsets 6 and 8 of another structure pointed to by a5.
- `process_script_command_entry`: Reads a 4-byte command entry, decodes a high-nibble sprite index to fetch position and frame data from a table into the structure, writes DMA control and Blitter coordinates, then dispatches on the low nibble: toggling a global flag, setting a sprite property byte, toggling a CIAA fire-button bit, or writing a value to an SMC operand.
