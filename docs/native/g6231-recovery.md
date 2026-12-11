# Game 6231 (future bike simulator (1990)(hitec software)[cr pdx][t +4 pdx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06231). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910240 top-level bytes in 29 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 23 of 23 units identical (bytes and relocations), 1274 raw-word lines |
| Functions named and described | pass, 145 of 145 named (0 author symbols), 145 of 145 described (54 by rule, 86 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 342 of 342 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 4810 of 4810 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 386568 |
| code | 19364 |
| data | 341802 |
| padding | 7882 |
| unused | 154624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:01 | 1 | 244 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:02 | 1 | 2 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:04 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:05 | 1 | 260 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:06 | 1 | 2 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:08 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:09 | 1 | 244 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:10 | 1 | 4 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:12 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:13 | 1 | 244 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:14 | 1 | 4 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:16 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:17 | 1 | 240 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:18 | 1 | 2 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:20 | 1 | 154 | 1 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro | 2 | 165 | 3 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:future_bike | 2 | 717 | 56 |
| Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 112 | 7 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1512 | 43 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 17 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 233 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 2 |

## Cases handled

- runtime segment an address (play-lgpwide): 83 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 79 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 17 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 134 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpwide): 21 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- future bike simulator (1990)(hitec software)[cr pdx][t +4 pdx]/Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro: emu (own depacker stub) stream found by ancient scan (22544 -> 65605 bytes) but only 1 of 16 sampled windows are in reference RAM: not used
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 3 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address, 1 immediate, 1 jump target
- future bike simulator (1990)(hitec software)[cr pdx][t +4 pdx]/Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro

## Copy protection found

- none found

## Functions


### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:01

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:02

- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:04

- `contains_non_executable_data`: This region is not valid executable code; it consists of raw data bytes that the disassembler misinterprets as repeated ori.b instructions writing to registers a3 and a4 and performing no-op ORs on data registers d0 through d7.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:05

- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:06

- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:08

- `or_immediate_to_pointers`: ORs the value 10 into bytes pointed to by a3 and a4 in repeated groups, then ORs zero into data registers d0 through d7 in descending order.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:09

- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:10

- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:12

- `or_immediate_to_pointers_2`: ORs the value 10 into bytes pointed to by a3 and a4 in repeated groups, then ORs zero into data registers d0 through d7 in descending order.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:13

- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:14

- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:16

- `or_immediate_into_memory_targets`: ORs the value 10 into a byte pointed to by a3 eight times, then into a byte pointed to by a4 eight times, and again into the a3-target eight times.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:17

- `undecodable_bytes_9`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:18

- `undecodable_bytes_10`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:20

- `or_immediate_into_memory_targets_2`: ORs the value 10 into a byte pointed to by a3 eight times, then into a byte pointed to by a4 eight times, and again into the a3-target eight times.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:intro

- `decode_run_length_bitstream`: Copies a block of bytes forward from a global source table into chip RAM, then decodes a run-length bitstream by repeatedly reading bits (calling a helper routine to refill when exhausted) and selecting offsets from the source table with constants 0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 14, 72, 136 and 272.
- `shift_and_copy_single_word`: Pops a long from the stack into d0, copies its low byte to d7, stores that word at the address in a5, sets bit 4 of the condition code register, rotates d0 right by one bit through the extend flag, and returns.
- `shift_count_and_copy_bytes`: Loops over a count in d1, shifting d0 right by one bit each iteration and calling another routine when the shifted value reaches zero.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:future_bike

- `frag_lea_movea_adda_move_cmpa_bne_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a2, then adds an address to a0, then loads the address of a fixed memory address into a1, then copies the memory just below a0 (moving a0 down) to the memory just below a1 (moving a1 down), then compares a2 with a0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movem_bsr_addq_move_rte`: Short code fragment that saves registers on the stack, then calls another routine, then adds 1 to a fixed memory address, then copies 1 to a fixed memory address, then calls another routine (2 times in a row), then adds 1 to a fixed memory address, then copies 16 to a fixed memory address, then restores saved registers from the stack, then returns from the exception.
- `handle_keyboard_interrupt`: Checks CIAA interrupt request bit 3 for a keyboard event, reads and inverts the serial data register into a global variable, toggles bit 6 of the command register to latch data, restores the command register, disables CIA keyboard interrupts by clearing bit 7 of the control register then re-enabling it with bits 3 and 7 set, and writes 8 to the disk command register.
- `read_joystick_directions`: Reads the CIAA parallel register, extracts and cross-swaps bits from two joystick ports (bits 0/1 and 8/9) into a combined value in d1, then stores one into each of four consecutive global bytes starting at offset 5cb84 if the corresponding bit is set; finally reads bit 7 of the disk status register into a fifth global byte.
- `copy_block_from_chip_ram`: Reads a 16-bit value from a global variable, multiplies it by 6144, and uses the result as an offset into chip RAM starting at address an address.
- `decrease_coordinate_tables`: Subtracts 12 from two global words, then subtracts 12 from each of nine longwords at offsets 0 through 32 of a table starting at 5de6a, four longwords at a second table starting at 5def8, and eight from four longwords at a third table starting at 5df42; if a global word equals 3, it loops 31 times subtracting 8 from each successive longword at a fourth table starting at 5e00c.
- `increase_coordinate_tables`: Adds 12 to two global words, then adds 12 to each of nine longwords at offsets 0 through 32 of a table starting at 5de6a, four longwords at a second table starting at 5def8, and subtracts 8 from four longwords at a third table starting at 5df42; if a global word equals 3, it loops 31 times subtracting 8 from each successive longword at a fourth table starting at 5e00c.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_display_entries_in_loop`: Increments a counter and compares it against a limit; if below the limit it jumps ahead, otherwise it calls another routine, clears two global words, loads three into d7, sets a5 to a data table and a6 to chip memory at address an address.
- `advance_display_entry_pointer`: Compares the word at offset 28 of the structure in a5 against negative one; if equal it returns immediately.
- `parse_display_command_header`: Reads a byte from the data stream pointed to by offset 12 of a5, sign-extends it and stores it as a word at offset 26; reads another byte and if it equals 255 branches elsewhere, otherwise masks it to a word and stores at offset 28, updates the pointer at offset 12, then branches back into the calling fragment.
- `frag_move_rts`: Short code fragment that copies 65535 to the memory at an offset from a5, then copies a4 to the memory at an offset from a5, then returns.
- `rotate_word_and_call_loop`: Loads a word from a PC-relative location into a global variable at offset 5afc2, sets d7 to 3, loads two pointers (a5 and a6) from PC-relative addresses, then enters a loop that rotates the global word right by one bit; if carry is clear it branches forward past a subroutine call, otherwise it calls another routine via bsr.
- `frag_subq_bmi_rts`: Short code fragment that subtracts 1 from the memory at an offset from a5, then branches if the last result was negative, then returns.
- `read_byte_from_stream`: Reads a byte from the stream pointed to by offset 30 in a5, masks it to 8 bits, looks up a word in a table via doubled index, and stores the result at offset 4 of a5.
- `frag_neg_subq_andi_lea_asl_movea_jmp`: Short code fragment that negates d0, then subtracts 1 from d0, then masks d0 with 255, then loads the address of a location in the code into a0, then shifts d0 left by 2, then copies an indexed entry from a0 to a0, then jumps to the address in a0.
- `hash_and_match_display_data`: Saves registers d2-d3 and a0-a1, stores parameters from d0, a0, and a1 into global variables, then clears an accumulator.
- `frag_move_bra`: Short code fragment that copies 496 to d3, then jumps to another point in the code.
- `copy_bytes_to_output_buffer`: Checks that the long at offset 508 of a structure in a0 equals negative three, then loads a byte count from offset 16 and calls another routine.
- `frag_moveq_move_btst_nop_movem_rts`: Short code fragment that loads 0 into d0, then copies 253 to a fixed memory address, then copies 245 to a fixed memory address, then tests bit 5 of a fixed memory address, then pauses for one no-operation step, then copies a location in the code to d1, then restores saved registers from the stack, then returns.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_cmpi_bcs_bhi_subi_rts`: Short code fragment that compares d0 with 97, then branches if the carry flag is set, then compares d0 with 122, then branches if the comparison was higher (unsigned), then subtracts 32 from d0, then returns.
- `save_registers_configure_hardware`: Saves all data and address registers on the stack, then divides an unsigned value by 11 and compares the quotient against a byte from a table, branching to another routine if they match.
- `frag_clr_move_bclr_cmp_beq_bcs_bsr_addq`: Short code fragment that clears the memory at a1, then copies d0 to d1, then clears bit 0 of d1, then clears bit 0 of the memory at a1, then compares d1 with the memory at a1, then branches if the last result was zero, then branches if the carry flag is set, then calls another routine, then adds 2 to the memory at a1, then jumps to another point in the code.
- `frag_bsr_subq_bra`: Short code fragment that calls another routine, then subtracts 2 from the memory at a1, then jumps to another point in the code.
- `check_bit_set_return`: Tests bit 0 of d0, returning if clear; otherwise increments a byte at (a1), clears bit 2 at (a5), sets d3 to 11, and tests bit 5 of (a4).
- `frag_bsr_move_swap_cmp_beq_st_bra`: Short code fragment that calls another routine, then copies d5 to d4, then swaps the halves of d4, then compares d4 with the memory at a1, then branches if the last result was zero, then sets the memory at a1 to all ones, then jumps to another point in the code.
- `process_display_data_blocks`: Shifts and scales a value in d5, checks it against 44, then calls another routine and stores a pointer into a table indexed by that value.
- `frag_swap_lsl_movea_moveq_move_dbra_mov`: Short code fragment that swaps the halves of d0, then shifts d0 left by 2, then copies an indexed entry from a2 to a2, then loads 127 into d0, then copies the memory at a2 (advancing a2) to the memory at a0 (advancing a0), then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a3 (advancing a3) to d4, then copies the memory at a3 (advancing a3) to d5, then masks d4 with d2, then masks d5 with d2, then shifts d4 left by 1, then merges d4 into d5, then returns.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a5, then jumps to another point in the code.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then sets bit 0 of the memory at a5, then copies 3328 to d3, then loops back while counting down d3, then returns.
- `initialize_chip_memory_and_wait`: Disables DMA, zeroes chip RAM regions at an address and an address, fills a 64-entry table via random-number calls, installs a custom coprocessor list, saves the original vector and handler pointer, then polls CIAA port A bit 6 in a loop while checking vertical blank.
- `reset_coprocessor_and_decrement_counter`: Loads the Exec base from absolute location 4, follows offset 156 to get a library pointer, writes the value at offset 38 of that structure to the COP1JMP hardware register.
- `update_bitmask_entries_from_table`: Loops 64 times over records of six words each at chip RAM offset an address, dividing the first two values by a scale factor read from the third word and adding fixed offsets to produce screen coordinates clamped to a 320-by-256 range.
- `frag_move_mulu_not_rts`: Short code fragment that copies a fixed memory address to d0, then multiplies d0 by 0 (unsigned), then inverts d0, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies d0 to the memory at an offset from a4, then calls another routine, then copies d0 to the memory at an offset from a4, then copies 768 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_lea_bset_bra`: Short code fragment that loads the address of a fixed memory address into a1, then sets bit d7 of an indexed entry from a1, then jumps to another point in the code.
- `frag_lea_tst_beq_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_2`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_3`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_lea_bra`: Short code fragment that copies 1 to the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_clr_lea_bra`: Short code fragment that clears the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_cmpi_bne_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 5, then branches if the last result was not zero, then returns.
- `frag_addq_cmpi_bne_move_lea_bra`: Short code fragment that adds 1 to a fixed memory address (2 times in a row), then compares a fixed memory address with 58, then branches if the last result was not zero, then copies 48 to a fixed memory address, then adds 1 to a fixed memory address, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_cmpi_bne_rts_2`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `decrement_timer_and_refresh_sprites`: Decrements a 16-bit global counter at an absolute address.
- `poll_keyboard_scancode_dispatch`: Saves all registers, calls a helper routine, reads one byte from the CIA-A serial data register (keyboard), and increments a global byte counter; when that counter reaches 10 it resets to zero and dispatches to one of five sub-handlers based on the scancode value (95, 93, 91, 233, or 231).
- `increment_counter_and_check_limit`: Increments a word counter at an absolute address by one and compares it to four; if equal, clears the counter and checks a signed byte at a table pointed to by a0, branching forward when positive or storing the constant decimal 1678 into a word at offset 462 of the structure in a4.
- `configure_blitter_for_sprite_copy`: Calls another routine with a3 pointing to offset 2140 of the structure in a5.
- `clear_sprite_slot_rows_in_loop`: Clears d0 and loads a character data pointer into a0, then runs a nested loop: the outer loop counts five rows and the inner loop runs 32 iterations per row.
- `copy_char_row_to_sprite_slots`: Reads a single byte from the pointer in a0, subtracts 32 to form an index, and uses it to locate one of eight-byte rows in a global character table (each row spaced 8 bytes apart).
- `copy_block_and_patch_vectors`: Copies a block of bytes backward from chip RAM down to address 30000 into a destination buffer starting at 7D0A6, then conditionally patches several trap and jump vectors in the low memory area with NOP or RTS opcodes based on flags at 7FE00 through 7FE02, copies a word from 7FE04 to offset 59ACA, installs an exception handler address into vector 20, and transfers control to another routine.
- `frag_move_lea_cmpa_bne_jmp`: Short code fragment that copies 9984 to the status register, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then compares a0 with an address, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_code_to_chip_memory`: Copies three blocks of bytes from chip RAM source addresses into destination areas starting at offsets an address, an address and an address respectively, calling a routine at the first destination after the first block finishes and jumping to the third destination after the last block finishes.

### Future Bike Simulator (1990)(HiTEC Software)[cr PDX][t +4 PDX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_not_bra`: Short code fragment that inverts a fixed memory address, then jumps to another point in the code.
- `clears_memory_and_sets_globals`: Clears a block of memory from address 128 up to address 90081 by writing zero in longword steps, then sets several global variables to constants including 65535, 14304, 34815, and 16.
- `frag_move_not_add_rts`: Short code fragment that copies a fixed memory address to d0, then copies d0 to a fixed memory address, then inverts d0, then adds a fixed memory address to d0, then copies d0 to a fixed memory address, then returns.
- `compute_random_offset_values`: Reads two global words, applies rotate-right operations and arithmetic mixing with a third global value, then stores the computed results into two consecutive global variables.
- `initialize_audio_channels`: Sets up two audio channel structures in chip memory by storing buffer pointers derived from a0, writing period values of 8 at offsets 100 and 102, setting volume/length fields to 2304, and writing a control value of 15892 to the audio control register.
- `populate_coordinate_entries`: Writes coordinate data into a table of 8-byte entries based on conditional checks against global variables.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_handler_by_mode_index`: Reads a global mode index, shifts it left by 2 to compute an offset into a jump table, and calls the handler function found at that address.
- `update_bike_simulation_parameters`: Updates bike simulation parameters by reading from multiple global variables, performing conditional arithmetic operations on counters, and calling various subroutines based on comparison results.
- `populate_lookup_table_slots`: Iterates through a count of entries, reads index values from a source table, shifts them left by 4 to compute offsets into a second table, scans for a zero word at that offset, then writes incrementing values (starting at 4, stepping by 4) into the found slot.
- `update_object_state_timers`: Adjusts a global state variable by adding or subtracting small constants based on conditional checks, then iterates over two tables of four entries each to clamp values and reset flags, calling a shared helper routine when a cooldown counter reaches zero.
- `increment_memory_array_values`: Adds 12 to two global counters and subtracts 12 from nine longwords in one array and four in another.
- `decrement_memory_array_values`: Adds 12 to two global counters and subtracts 12 from nine longwords in one array and four in another.
- `process_object_list_entries`: Walks a linked list of object records, comparing position values against a threshold.
- `update_rendering_buffer_pointers`: Advances write pointers into four parallel arrays based on a current count, conditionally appends entries with fixed offsets of 29 and 25 or -28 and 25 depending on two flag variables, then copies up to 8 entries from source arrays into the destination arrays using indexed addressing.
- `update_counter_array_thresholds`: Loops through 8 word entries in an array, incrementing each non-negative value by 4 and setting it to -1 (255 as unsigned byte) if it exceeds 63.
- `initialize_buffers`: Initializes multiple memory buffers with specific patterns and copies data from lookup tables based on a global index value.
- `frag_bsr_move_lea_clr_dbra_rts`: Short code fragment that calls another routine, then copies 64 to a fixed memory address, then copies 3 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 7 to d7, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d7, then returns.
- `frag_move_cmp_bcs_bsr_bcc_rts`: Short code fragment that copies a fixed memory address to d1, then compares d1 with a fixed memory address, then branches if the carry flag is set, then calls another routine, then copies 2 to a fixed memory address, then compares d1 with a fixed memory address, then branches if the carry flag is clear, then calls another routine, then copies 0 to a fixed memory address, then returns.
- `iterate_objects_check_type_dispatch`: Loops over a range of object slots indexed by a global counter, reading each slot's type flag and associated data from parallel tables at offsets in a shared base.
- `set_flag_and_branch_on_register`: Stores the value one into a global variable, then compares it with the value in register d6.
- `set_flag_and_branch_on_pointer`: Stores the value two into a global variable, then compares it with the longword pointed to by a0.
- `add_bcd_bytes`: Stores the value 2 into a global word, then performs binary-coded decimal addition on four byte pairs from two memory locations using abcd instructions, storing results back to the second location while clearing the first.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `subtract_bcd_bytes`: Performs binary-coded decimal subtraction on four byte pairs from two memory locations using sbcd instructions, storing results back to the second location while clearing the first.
- `frag_lea_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_lea_bra_3`: Short code fragment that loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `add_bcd_words`: Performs binary-coded decimal addition on two byte pairs from two memory locations using abcd instructions, storing results back to the second location while clearing a word at the first location.
- `subtract_bcd_words`: Performs binary-coded decimal subtraction on two byte pairs from two memory locations using sbcd instructions, storing results back to the second location while clearing a word at the first location.
- `update_and_copy_entity_data`: Iterates through four entries of a source table, copying data into a destination buffer while checking values at specific offsets.
- `update_bike_positions`: Loops four times subtracting a global speed value from positive entries in a table of short integers, then searches for a negative entry and calls another routine to generate new position data, storing computed coordinates and state values into memory locations at offsets 34 and 3 of a structure.
- `calculate_deltas`: Loops four times reading word pairs from a source table via pointer, adds one global offset and subtracts another to compute delta values, storing results into two separate output buffers while comparing consecutive entries for equality.
- `update_track_segment_positions`: Loops over up to four track segments, advancing each segment's position toward a target computed from a base offset plus a direction constant of 80 or -180 depending on a flag, and copying updated position, type, and state data into a parallel output buffer.
- `update_position_coordinates`: Loops four times subtracting a global speed value from positive entries in a table of shorts, then searches for a negative entry and calls another routine to generate new data, storing computed coordinates and state values into memory locations at offsets 34 and 3 of a structure.
- `advance_frame_counter_and_reset`: Reads a word counter from a global variable, and if non-negative computes an index into a table at offset a fixed address to store a long value into a global variable and conditionally into two slots of a structure pointed to by another global pointer.
- `check_point_inside_rectangle`: Loads two coordinate values from global variables and tests them against four boundary words (min-x, min-y, max-x, max-y) of a rectangle in a table at a fixed address.
- `advance_pointer_and_loop_counter`: Advances the pointer in a0 by 8 bytes, decrements d7, and loops back if still non-negative.
- `compute_bounded_coordinate_pairs`: Loops 8 times over two parallel arrays of structures.
- `validate_and_process`: Loops four times checking each entry's type field against a value in d2 and its offset-34 field against 19, then tests whether coordinate pairs from d0 and d1 fall within bounds derived from a lookup table; on match it adds a global value to a byte at offset 32 of the structure, writes -1 to an output pointer, and decrements a global counter.
- `validate_and_update`: Loops four times checking each entry's type field against a value in d2 and its offset-34 field against 17, then tests whether coordinate pairs from d0 and d1 fall within bounds derived from a lookup table; on match it adds a global value to a byte at offset 32 of the structure, writes -1 to an output pointer, and decrements a global counter.
- `copy_bytes_with_run_expansion`: Reads a 32-bit count from four bytes at (a0), then a fill byte and a literal byte from the source buffer.
- `expand_run_length_encoded_bytes`: Reads a fill byte and a repeat count from the source buffer pointed to by a0, then writes the fill byte repeatedly into the destination buffer at a1 for the specified count.
- `frag_tst_bne_addq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `frag_subq_bmi_tst_bne_addq_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the last result was negative, then tests a fixed memory address, then branches if the last result was not zero, then adds 1 to a fixed memory address, then returns.
- `reset_state_and_dispatch_handler`: Sets two global variables to -1 and clears a third global variable, then returns.
- `adjust_positions_within_bounds`: Loops 3 times reading a word from one array; if non-negative, shifts right by 3 and masks to get an index into two bound tables.
- `frag_clr_st_move_bsr_addq_cmpi_bcs_rts`: Short code fragment that clears a fixed memory address (2 times in a row), then sets a fixed memory address to all ones, then copies 1 to a fixed memory address, then calls another routine, then adds 8 to a fixed memory address, then compares a fixed memory address with 63, then branches if the carry flag is set, then adds 1 to a fixed memory address, then returns.
- `store_processed_data`: Loops 31 times calling another routine four times per iteration, applying bit masking (low byte with sign handling, mask 63, mask 30) to each result and storing the processed values sequentially into multiple memory locations.
- `initialize_audio_channels_2`: Clears long-word fields at offsets 160, 176, 192, and 208 of the chip memory structure at a fixed address and sets corresponding word fields at offsets 164, 180, 196, and 212 to 1.
- `initialize_structure`: Initializes a data structure pointed to by a0 by setting fields at various offsets, including two constants (an address and an address), copying a long value from the table pointed to by a1 into offset 44 and duplicating it at offset 40, and clearing several fields.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_code_to_chip_ram`: Copies three blocks of code byte-by-byte from chip RAM source addresses into destination addresses at a fixed address, a fixed address, and a fixed address, calling the first copied block via JSR after it finishes loading.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_chip_memory_and_coprocessor`: Disables DMA via DMACON, clears a large block of chip memory at address a fixed address (8192 words), fills 64 records at chip memory a fixed address by calling a helper routine three times per record to store two coordinate words and a masked value, then clears another block at a fixed address.
- `transform_and_set_bitplane_bits`: Loops 64 times over records at chip memory a fixed address, dividing each record's two coordinates by a scale factor from the third field (decremented by 8), adding offsets of 160 and 128, bounds-checking against maxima 319 and 255, then computing a bitplane offset as row times 40 plus column divided by 8.
- `read_vposr_and_scale_result`: Reads the vertical beam position word from the VHPOSR hardware register, multiplies it by a constant factor, negates the product with a bitwise NOT, and stores the result into a global variable.
- `frag_lea_tst_beq_bra_4`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_5`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_lea_tst_beq_bra_6`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then loads the address of a fixed memory address into a2, then tests the memory at a2, then branches if the last result was zero, then jumps to another point in the code.
- `frag_move_lea_bra_2`: Short code fragment that copies 1 to the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_clr_lea_bra_2`: Short code fragment that clears the memory at a2, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `frag_lea_cmpi_bne_rts_3`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 5, then branches if the last result was not zero, then returns.
- `increment_counters_and_reset_digit`: Increments a 16-bit global counter at one address and a byte counter at another, then compares that byte against decimal 58.
- `frag_lea_cmpi_bne_rts_4`: Short code fragment that loads the address of the memory at an offset from a5 into a3, then compares a fixed memory address with 1, then branches if the last result was not zero, then returns.
- `decrement_timer_and_copy_char_rows`: Decrements a 16-bit global counter, then decrements a byte at offset 2 of the same structure; if that byte reaches decimal 48 it is reset to decimal 58 and the byte at offset 3 is also decremented.
- `poll_keyboard_scancode_periodically`: Saves all registers, calls a helper routine, reads one byte from the CIAA keyboard serial data register, and increments a global byte counter.
- `increment_timer_and_check_limit`: Increments a 16-bit global counter and compares it against decimal 4.
- `initialize_blt_after_dma_check`: Calls another routine with a source structure at offset 2140 of the frame base, then tests bit 6 of the DMA configuration read register and returns if set.
- `fill_grid_of_char_records`: Clears a data register, loads a character source pointer from a local table and a destination pointer at offset 87 of the frame base, then uses nested loops to call another routine in an inner loop of decimal 32 iterations repeated decimal 5 times.
- `copy_seven_byte_records_from_table`: Reads a character code from the byte at a0, subtracts 32, multiplies by 8 to index into a global table at base plus that offset, then copies seven consecutive bytes from that table entry into the buffer pointed to by a3, advancing the destination pointer by 42 bytes between each of the seven copies.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `patch_vectors_and_run_main_loop`: Copies bytes backward from a source table at absolute address an address down to address an address, then conditionally patches several trap and jump vectors in the chip RAM with an RTS opcode or a branch opcode based on three flag bytes.
- `copy_table_and_jump`: Sets the status register to supervisor mode with mask 9984, then copies longwords from a source table at absolute address a fixed address to a destination buffer at a fixed address in a loop until the source pointer reaches a fixed address.
