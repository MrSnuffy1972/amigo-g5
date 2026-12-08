# Game 4934 (Shadow Warriors (1990-06-26)(Ocean)[cr PDX][m empty sectors][t PDX]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04934). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (919016 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 16 of 16 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 55 of 55 named (0 author symbols), 55 of 55 described (19 by rule, 18 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3551 of 3565 (99.61%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3903 of 3913 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9335 |
| code | 15282 |
| data | 877441 |
| padding | 62 |
| unused | 16896 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf:bootblock | 1 | 7 | 1 |
| logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf boot-block load | 1 | 171 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 88 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 37 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 4 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 19 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 270 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1632 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 24 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 135 | 9 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 8 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1435 | 5 |

## Cases handled

- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][m empty sectors][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf: custom-format (non-DOS) disk, 1725 non-empty blocks: matched against track-loaded segments
- 10 first-execution byte records contradict the logged opcode word (first an address): bad captures, the opcode word is used
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][m empty sectors][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf: the boot block reads 11264 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 84 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 19 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 12 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 208 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1620 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 8 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 123 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- 1431 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 1 first-run image unit(s) in 1 version group(s); 24 unexecuted gap bytes taken from the RAM snapshot; 4 not decodable
- self-modifying code at an address (32 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (47 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (40 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (56 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][m empty sectors][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf: 1 logged loads cover 11264 bytes of the image
- Shadow Warriors (1990-06-26)(Ocean)[cr PDX][m empty sectors][t PDX]/Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf: blocks 24-1726 (bytes 12288-884224) outside the filesystem hold data, not code (opcode density 0.010, entropy 7.12)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `configure_disk_io_and_wait` (runtime segment an address (play-rs-m1500)): Modifies a byte in the CIA partner data register based on bit 0 of a word at offset 6 of the structure in a6, sets several custom chip registers including disk path, sync, and length, then enters a nested loop that polls bit 1 of the interrupt request register up to five times; if the bit is never set it clears the interrupt and resets the disk length register before returning. Kind: disk track sync check. Pass path: The routine waits for a specific disk interrupt (DSKINT) to occur, and if it times out (sVar4 != -1), it returns early. A successful check would proceed past the timeout and return normally after setting up the disk registers and waiting fo.

## Functions


### Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf:bootblock

- `frag_bra_movea_move_jsr_jmp`: Short code fragment that jumps to another point in the code, then copies a fixed memory address to a6, then copies an address to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Shadow Warriors (1990-06-26)(Ocean)(Disk 1 of 2)[cr PDX][m empty sectors][t PDX].adf boot-block load

- `load_and_process_word`: Loads data from memory locations, processes it through bit manipulation operations, and stores results back to memory.
- `shift_and_loop`: Shifts a value in a register right by one bit and loops until the register becomes zero, calling another routine when the shift operation results in zero.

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
- `set_flag_and_exit`: Stores the value -1 into the word at offset 4 of the structure in a0, then returns.
- `frag_move_add_jmp_2`: Short code fragment that copies the memory at an offset from a0 to d0, then adds d0 to d0 (2 times in a row), then jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `toggle_flag_and_advance_phase`: Inverts the 16-bit value at offset 24 of the structure in a0 and returns if the result is nonzero.
- `decrement_counter_and_check_limit`: Clears the word at offset 16 of the structure in a0, then inverts the word at offset 24 and returns if the result is nonzero.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_add_clr_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then clears an indexed entry from a0, then returns.
- `clear_interrupts`: Clears interrupt request flags in the hardware control registers and sets up the interrupt enable register with a specific value to disable all interrupts.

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

- `initialize_dma`: Initializes direct memory access by configuring control registers, copies a block of data from one memory location to another using a loop, and then jumps to the copied code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_ori_rts`: Small routine of 2 instructions that merges 57 into d2, then returns.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels`: Updates audio channel parameters for four sound channels based on command data, adjusting pitch and volume settings.
- `apply_channel_effect_command`: Reads a command nibble at offset 2 of the structure in a6; commands 1 and 2 adjust a pitch parameter at offset 22 by subtracting or adding the byte at offset 3 with clamping to 113 and 1336, writing the result to offset 6 of the register block in a5.
- `decode_channel_note_and_effect`: Reads a packed note into channel state, selects sample data, programs audio pointer, length and period, accumulates DMA bits, and handles effect commands.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_input_data`: Reads bytes from a buffer and processes them based on specific conditions, storing results in memory locations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_hardware`: Enables interrupts by setting the high bit of the interrupt enable register, writes a byte to the CIA B port, reads from CIA A port, and performs several operations on global variables while looping.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `data_table_stub`: Contains only data words that are decoded as code instructions with no effect, likely serving as a data table referenced by other routines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_and_execute`: Initializes variables and executes a sequence of operations including input processing, conditional checks, and hardware register modifications.
- `increment_and_test`: Increments a byte variable and loops until it reaches a specific value, then performs bit manipulation on a hardware register and waits for a bit to be set in another memory location.
- `configure_disk_io_and_wait`: Modifies a byte in the CIA partner data register based on bit 0 of a word at offset 6 of the structure in a6, sets several custom chip registers including disk path, sync, and length, then enters a nested loop that polls bit 1 of the interrupt request register up to five times; if the bit is never set it clears the interrupt and resets the disk length register before returning.
- `scan_marker_and_copy_words`: Scans a table for consecutive 17545 markers, then copies 128 words from a source buffer into a global pointer list via a helper routine.
- `frag_move_and_asl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then shifts d0 left by 1, then masks d1 with d7, then merges d1 into d0, then returns.
- `update_display_buffer`: Loads addresses from fixed locations into registers, reads a byte from a memory location, masks it with 254, writes it back, increments the value, and performs a subroutine call before storing a word value.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_five_wait_loop`: Loads -1 into d2 as a loop counter, then repeatedly tests bit 5 of the byte at the address in a2; if the bit is clear it exits early via dbeq, otherwise it decrements the counter and loops back until all 256 iterations are exhausted before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `load_zero_data`: Loads zero data into multiple data registers without modifying any memory or calling other routines.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `poll_bit_five_wait_loop_2`: Loads -1 into d2 as a loop counter, then repeatedly tests bit 5 of the byte at the address in a2; if the bit is clear it exits early via dbeq, otherwise it decrements the counter and loops back until all 256 iterations are exhausted before returning.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_data_table`: Populates a data table with zero values using byte-wide OR operations with immediate zero, effectively initializing memory without altering contents.
- `data_table_with_operations`: Contains only data words that are decoded as code instructions with no effect, but includes bit set, test and change operations on registers, likely serving as a data table referenced by other routines.
- `load_data_table`: Loads a table of data bytes into memory, with each byte being zero-extended and stored in a data register.
- `data_table_with_operations_2`: Contains only data words that are decoded as code instructions with no effect, but includes bit set, test and change operations on registers, likely serving as a data table referenced by other routines.
- `initialize_data_table_2`: Initializes a data table with zero values by performing a series of bitwise OR operations with zero on each data register, effectively clearing the table entries.
