# Game 4929 (Shadow Warriors (1990-06-26)(Ocean)[cr PDX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04929). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1813062 top-level bytes in 14 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 51 of 51 named (0 author symbols), 51 of 51 described (26 by rule, 16 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1820 of 1823 (99.84%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2120 of 2120 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9181 |
| code | 8172 |
| data | 1791047 |
| padding | 54 |
| unused | 4608 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf:bootblock | 1 | 7 | 1 |
| Shadow Warriors (1990-06-26)(Ocean)(Disk 2 of 2)[cr PDX].adf:bootblock | 1 | 8 | 2 |
| logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf boot-block load | 1 | 154 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 88 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 270 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1306 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 144 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |

## Cases handled

- Shadow Warriors (1990-06-26)(Ocean)[cr PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 2 of 2)[cr PDX].adf: custom-format (non-DOS) disk, 1749 non-empty blocks: matched against track-loaded segments
- 4 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf: the boot block reads 11264 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 84 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 208 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1307 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 132 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 4 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 8 unexecuted gap bytes taken from the RAM snapshot; 3 not decodable
- self-modifying code at an address (40 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf: 1 logged loads cover 11264 bytes of the image
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf: blocks 24-1759 (bytes 12288-901120) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.10)
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 2 of 2)[cr PDX].adf: blocks 2-11 (bytes 1024-6144) hold ASCII text
- 1 packed track region(s), 890368 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf:bootblock

- `frag_bra_movea_move_jsr_jmp`: Short code fragment that jumps to another point in the code, then copies a fixed memory address to a6, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### Shadow Warriors (1990-06-26)(Ocean)(Disk 2 of 2)[cr PDX].adf:bootblock

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_lea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then loads the address of a location in the code into a0, then copies 255 to d0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.

### logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX].adf boot-block load

- `read_byte_with_parity_shift`: Pops a long word from the stack into d0, extracts the low byte into d7, stores that word at the address in a5, sets the eXtend bit in CCR to 16, then rotates d0 right through extend by one bit and returns.
- `shift_register_with_carry_refill`: Decrements a counter in d1, then repeatedly shifts d0 right by one bit, calling another routine to fetch a new byte into d0 whenever d0 becomes zero, accumulating the carry bit into d2 via addx.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_and_check_bounds`: Decrements the word at offset 0 of the structure in a0 and increments the word at offset 2; if the value at offset 0 is greater than -4 and the value at offset 2 is less than 14, it returns; otherwise it reloads offset 0 from offset 22 and offset 2 from offset 24 of the same structure.
- `frag_or_jmp`: Short code fragment that merges d0 into d0, then jumps to another point in the code.
- `frag_and_jmp`: Short code fragment that masks d0 with d0, then jumps to another point in the code.
- `frag_move_add_jmp`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `advance_timer_and_set_flag`: Increments the word at offset 24 of the structure in a0 and compares it against 27; if still below or equal it returns, otherwise it clears that word and sets the word at offset 22 to 1.
- `frag_move_add_jmp_2`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `toggle_flag_and_advance_phase`: Inverts the 16-bit value at offset 24 of the structure in a0 and returns if the result is nonzero.
- `decrement_counter_and_check_limit`: Clears the word at offset 16 of the structure in a0, then inverts the word at offset 24 and returns if the result is nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_clr_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then clears an indexed entry from a0, then returns.
- `process_global_flags_and_call`: Tests bit 7 of a global variable and conditionally replaces it with 64, then sets the variable to -1 and tests its shifted value for bit 7.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code, then returns.
- `frag_tst_bne_st_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_bne_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_3`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `toggle_flag_with_periodic_reset`: Sets the word at offset 16 of the structure in a0 to one, increments the word at offset 24 and masks it with fifteen.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_4`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `decrement_counters_and_set_flag`: Inverts the word at offset 24 of the structure in a0 and returns if nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_chip_and_copy_code_block`: Disables all DMA channels and interrupts by writing 32767 to DMACON, INTENA, and INTREQ, then re-enables a subset via DMACON with value 33040.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 57 into d2, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `tick_audio_channel_effects`: Increments a global tick counter and, when it reaches 5, resets it and processes audio channel effects.
- `apply_channel_effect_command`: Reads a command nibble at offset 2 of the structure in a6; commands 1 and 2 adjust a pitch parameter at offset 22 by subtracting or adding the byte at offset 3 with clamping to 113 and 1336, writing the result to offset 6 of the register block in a5.
- `decode_channel_note_and_effect`: Reads a packed note into channel state, selects sample data, programs audio pointer, length and period, accumulates DMA bits, and handles effect commands.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware_and_run_main_loop`: Enables interrupts by writing 32767 to INTENA, configures CIAA port B bits at offset 256, calls a delay routine ten times with value 35796, waits for bit 4 of CIAB_PRA to clear, then enters a main loop that increments a counter at offset 6 of a global structure until it reaches 36, calling helper routines each iteration.
- `advance_frame_counter_and_poll_cia`: Loops calling another routine while incrementing a byte at offset 0 of the structure in a6 until it reaches 11.
- `configure_disk_io_and_wait`: Modifies a byte in the CIA partner data register based on bit 0 of a word at offset 6 of the structure in a6, sets several custom chip registers including disk path, sync, and length, then enters a nested loop that polls bit 1 of the interrupt request register up to five times; if the bit is never set it clears the interrupt and resets the disk length register before returning.
- `scan_marker_and_copy_words`: Scans a table for consecutive 17545 markers, then copies 128 words from a source buffer into a global pointer list via a helper routine.
- `frag_move_and_asl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then shifts d0 left by 1, then masks d1 with d7, then merges d1 into d0, then returns.
- `toggle_cia_bit_and_call`: Reads the byte at offset 256 of CIAA, clears bit 0, writes it back, then increments the value by one and writes it again to the same register, calls another routine via bsr, and loads a word constant into d0 before falling through.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_five_wait_loop`: Loads -1 into d2 as a loop counter, then repeatedly tests bit 5 of the byte at the address in a2; if the bit is clear it exits early via dbeq, otherwise it decrements the counter and loops back until all 256 iterations are exhausted before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_not_code`: Contains sixteen identical ori.b #0,d0 instructions that are zero-valued data words misinterpreted as code; this region is a data table referenced by address elsewhere and performs no meaningful operations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_five_wait_loop_2`: Loads -1 into d2 as a loop counter, then repeatedly tests bit 5 of the byte at the address in a2; if the bit is clear it exits early via dbeq, otherwise it decrements the counter and loops back until all 256 iterations are exhausted before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_ori`: Short code fragment that copies d0 to d6, then merges 0 into d0 (5 times in a row).
