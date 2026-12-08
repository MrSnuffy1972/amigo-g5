# Game 4933 (Shadow Warriors (1990-06-26)(Ocean)[cr PDX][f AGA NOMAD][t PDX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04933). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (912134 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 17 of 17 units identical (bytes and relocations), 9 raw-word lines |
| Functions named and described | pass, 53 of 53 named (0 author symbols), 53 of 53 described (19 by rule, 19 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1837 of 1840 (99.84%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2302 of 2302 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 14153 |
| code | 8680 |
| data | 889245 |
| padding | 56 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf:bootblock | 1 | 18 | 1 |
| logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf boot-block load | 1 | 116 | 2 |
| logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf boot-block load | 1 | 171 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 88 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 270 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1323 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 135 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 1 |

## Cases handled

- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][f AGA NOMAD][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- 4 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][f AGA NOMAD][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf: the boot block reads 5632 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][f AGA NOMAD][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf: the boot block reads 11264 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 84 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 208 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1324 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 123 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 4 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 8 unexecuted gap bytes taken from the RAM snapshot; 3 not decodable
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][f AGA NOMAD][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf: 2 logged loads cover 16896 bytes of the image
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][f AGA NOMAD][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf: blocks 24-1748 (bytes 12288-895488) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.11)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf:bootblock

- `load_and_decompress_boot_image`: Saves all registers, then issues two disk read commands via DoIO: first reads a block into chip memory at address an address, calls that loaded routine, then reads another block into fast memory at address an address.

### logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf boot-block load

- `select_half_or_input_word`: Returns half of a second word when a flag equals one, otherwise returns the input word unchanged.
- `mask_shifted_register_value`: Shifts the 32-bit value in d6 right by the count in d1, then conditionally adjusts a counter in d7 and rotates d6 accordingly.

### logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][f AGA NOMAD][t PDX].adf boot-block load

- `fetch_byte_and_set_carry`: Pops a long from the stack pointed to by a0, extracts the low byte into d7, stores that word at the address in a5, sets the extend flag in the condition code register, then rotates d0 left through extend to produce a carry bit before returning.
- `read_bits_from_source_stream`: Decrements the count in d1 by one, then loops shifting d0 right one bit at a time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_and_check_bounds`: Decrements the word at offset 0 of the structure in a0 and increments the word at offset 2; if the value at offset 0 is greater than -4 and the value at offset 2 is less than 14, it returns; otherwise it reloads offset 0 from offset 22 and offset 2 from offset 24 of the same structure.
- `frag_or_jmp`: Short code fragment that merges d0 into d0, then jumps to another point in the code.
- `frag_and_jmp`: Short code fragment that masks d0 with d0, then jumps to another point in the code.
- `frag_move_add_jmp`: Short code fragment that copies 65535 to the memory at an offset from a0, then copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `advance_timer_and_set_flag`: Increments the word at offset 24 of the structure in a0 and compares it against 27; if still below or equal it returns, otherwise it clears that word and sets the word at offset 22 to 1.
- `frag_move_add_jmp_2`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `toggle_flag_and_advance_phase`: Inverts the 16-bit value at offset 24 of the structure in a0 and returns if the result is nonzero.
- `decrement_counter_and_check_limit`: Clears the word at offset 16 of the structure in a0, then inverts the word at offset 24 and returns if the result is nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_clr_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then clears an indexed entry from a0, then returns.
- `manipulate_globals_call_helpers`: Tests bit 7 of a global variable and conditionally replaces it with 64, then sets it to -1 and tests the shifted result's bit 7 to zero it if set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_beq_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was zero, then jumps to another point in the code, then returns.
- `frag_tst_bne_st_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then sets a fixed memory address to all ones, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_bne_jmp_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then tests a fixed memory address, then branches if the last result was not zero, then jumps to another point in the code, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_3`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `toggle_flag_with_periodic_reset`: Sets the word at offset 16 of the structure in a0 to one, increments the word at offset 24 and masks it with fifteen.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_jmp_4`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `decrement_counters_and_set_flag`: Inverts the word at offset 24 of the structure in a0 and returns if nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `init_dma_copy_and_jump`: Writes 32767 to DMACON, INTENA, and INTREQ to disable DMA and clear interrupts, then writes 33296 to DMACON to enable specific channels.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 57 into d2, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `tick_audio_channels_and_effects`: Increments a global frame counter that wraps at 5; on each wrap it triggers a DMA-driven audio sample playback sequence across all four channels (writing AUD0LCH through AUD3LCH and their length registers) followed by a delay loop.
- `apply_channel_effect_command`: Reads a command nibble at offset 2 of the structure in a6; commands 1 and 2 adjust a pitch parameter at offset 22 by subtracting or adding the byte at offset 3 with clamping to 113 and 1336, writing the result to offset 6 of the register block in a5.
- `decode_channel_note_and_effect`: Reads a packed note into channel state, selects sample data, programs audio pointer, length and period, accumulates DMA bits, and handles effect commands.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_word_through_byte_offset`: Adds the value in d0 OR'd with 32 to the address in a0 to form an effective address, then reads a 16-bit word from that address and writes it back to the same location.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_chip_memory_block`: Enables interrupts by writing bit 15 set in the interrupt-enable register, clears bit 7 of CIA-B port B, then copies a block of longwords from chip RAM at address a fixed address to a destination buffer whose size is derived from a global byte value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_pia_and_poll_port`: Sets bit 6 in a byte at offset 256 of the structure pointed to by a1, calls another routine ten times as a delay, then polls bit 4 of a byte read through a2 until it clears.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_interrupts_and_reset_disk`: Writes d0 to offset 256 of the structure in a1, calls another routine ten times with value 35796, then polls bit 4 at the byte pointed to by a2 in a loop.
- `advance_boot_phase_counter`: Calls another routine ten times while incrementing a byte at offset 0 of the structure in a6 until it reaches 11, then increments a word at offset 6.
- `configure_disk_io_and_wait`: Modifies a byte in the CIA partner data register based on bit 0 of a word at offset 6 of the structure in a6, sets several custom chip registers including disk path, sync, and length, then enters a nested loop that polls bit 1 of the interrupt request register up to five times; if the bit is never set it clears the interrupt and resets the disk length register before returning.
- `scan_marker_and_copy_words`: Scans a table starting at offset 512 in a global data area for consecutive 17545 (17545) markers, calling a helper routine to read and mask data at each match.
- `frag_move_and_asl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then shifts d0 left by 1, then masks d1 with d7, then merges d1 into d0, then returns.
- `toggle_bit_zero_cia_register`: Loads two base addresses into address registers, reads a byte at offset 256 from the first, clears bit 0 by ANDing with 254 and writes it back, then increments the value by 1 (setting bit 0) and writes it back.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_five_wait_loop`: Loads -1 into d2 as a 256-iteration counter, then repeatedly tests bit 5 of the byte at the address in a2 using dbeq; if the bit is clear it exits early via the branch, otherwise it decrements the counter and loops back until all 256 iterations are exhausted before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `empty_nop_sequence`: Contains only no-operation instructions that leave all registers unchanged, followed by a single word move of register d0 into d4, then more no-operations before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_five_wait_loop_2`: Loads -1 into d2 as a loop counter, then repeatedly tests bit 5 of the byte at the address in a2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_ori`: Short code fragment that copies d0 to d6, then merges 0 into d0 (5 times in a row).
