# Game 5516 (Super Cars (1990)(Gremlin)[cr Melnok][t +1 Melnok]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05516). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1815344 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 28 raw-word lines |
| Functions named and described | pass, 61 of 61 named (0 author symbols), 61 of 61 described (16 by rule, 30 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 623 of 623 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1522 of 1522 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 8722 |
| code | 3084 |
| data | 904466 |
| unused | 899072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf:bootblock | 1 | 35 | 3 |
| logged disk load from Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf boot-block load | 1 | 338 | 22 |
| logged disk load from Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf boot-block load | 1 | 338 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 463 | 12 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 16 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 332 | 17 |

## Cases handled

- Super Cars (1990)(Gremlin)[cr Melnok][t +1 Melnok]/Super Cars (1990)(Gremlin)(Disk 2 of 2)[cr Melnok][t +1 Melnok].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Super Cars (1990)(Gremlin)[cr Melnok][t +1 Melnok]/Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf: the boot block reads 2048 bytes from disk offset 338944 to an address (found statically); recovered as a unit
- Super Cars (1990)(Gremlin)[cr Melnok][t +1 Melnok]/Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf: the boot block reads 20992 bytes from disk offset 512000 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 416 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 204 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Super Cars (1990)(Gremlin)[cr Melnok][t +1 Melnok]/Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf: 2 logged loads cover 0 bytes of the image
- 1 packed track region(s), 900096 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf:bootblock

- `load_and_jump_bootblock_code`: Calls DoIO to load a disk sector into chip memory at address an address, copies 2048 bytes from the loaded data to address 256 in a loop, disables interrupts by writing 32767 to the interrupt-enable register, raises supervisor state, sets the stack pointer, and jumps to the copied code at address 256.
- `initialize_bootblock_environment`: Raises the interrupt priority to supervisor level, loads a chip-memory address into a0, writes 32767 to the interrupt-request register, then branches forward.
- `frag_move_nop_bra`: Short code fragment that copies 9984 to the status register (2 times in a row), then pauses for one no-operation step, then jumps to another point in the code.

### logged disk load from Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf boot-block load

- `frag_rts_cmpi_nop_bne_move_jmp`: Short code fragment that returns, then compares a fixed memory address with 1, then pauses for one no-operation step, then branches if the last result was not zero, then copies 24578 to a fixed memory address, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_disk_drives`: Stores the passed pointer into a global structure, then loops over three drive slots from index 3 down to 0, clearing each drive's motor-enable bit in CIAB_PRB and checking CIAA_PRA bit 5 for disk presence.
- `unpack_disk_sector_header`: Multiplies an index in d0 by 6 to address a table entry, reads a 32-bit value from the table and stores it at offset minus 4 from a4.
- `frag_move_moveq_cmp_beq_dbra_rts`: Short code fragment that copies the memory at an offset from a4 to d4, then loads 3 into d1, then compares d4 with an indexed entry from a4, then branches if the last result was zero, then loops back while counting down d1, then loads 255 into d1, then returns, then copies d1 to the memory at an offset from a4, then loads 0 into d1, then returns.
- `initialize_drive_slot_entries`: Loops over three drive slots indexed from 3 down to 0, storing each index at offset 20 of a structure in a4.
- `poll_hardware_register_with_retry`: Saves the byte at offset 27 of the structure in a4, then enters a loop that clears bit 1 of the byte pointed to by a6, sends value 61440 via a subroutine call twice, and tests bit 7 of that byte; if bit 7 is set it sets bit 1, sends the value again twice, and retries using d1 as a countdown.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a6, then branches if the last result was not zero, then returns.
- `frag_move_and_ori_rts`: Short code fragment that copies a fixed memory address to d4, then masks d4 with 192, then merges 8 into d4, then copies d4 to a fixed memory address, then copies 127 to a fixed memory address, then returns.
- `frag_move_moveq_addq_bclr_ori_andi_and`: Short code fragment that copies the memory at an offset from a4 to d4, then loads 255 into d1, then adds 3 to d4, then clears bit d4 of d1, then merges 249 into the memory at a5, then masks the memory at a5 with 135, then merges 120 into the memory at a5, then masks the memory at a5 with 127, then masks the memory at a5 with d1, then returns.
- `frag_bsr_tst_bne_move_rts`: Short code fragment that calls another routine, then tests the memory at an offset from a4, then branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then calls another routine (3 times in a row), then returns.
- `frag_move_and_lsr_btst_beq_rts`: Short code fragment that copies d7 to d6, then masks d7 with 255, then copies d7 to a fixed memory address, then shifts d6 right by 8, then copies d6 to a fixed memory address, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_move_bsr_btst_beq_bra_rts`: Short code fragment that copies 2863 to d7, then calls another routine, then tests bit 4 of the memory at a6, then branches if the last result was zero, then calls another routine, then jumps to another point in the code, then copies 0 to an indexed entry from a0, then returns.
- `frag_ori_bra`: Short code fragment that merges 2 into the memory at a5, then jumps to another point in the code.
- `frag_andi_bclr_nop_bset_move_bsr_rts`: Short code fragment that masks the memory at a5 with 253, then clears bit 0 of the memory at a5, then pauses for one no-operation step (2 times in a row), then sets bit 0 of the memory at a5, then copies 2863 to d7, then calls another routine, then returns.
- `compute_track_and_sector_index`: Divides a position counter by eleven to get a track value, sets a flag when the track has not changed since last time, and stores the remainder as the current sector and the following index as the next sector.
- `seek_track_to_target`: Steps the disk head toward a target track one position at a time by repeatedly calling subroutines in the direction that reduces the difference between the current and target track, both halved.
- `configure_disk_dma_transfer`: Writes to Amiga custom chip registers to set up a disk DMA transfer: configures DSKLEN with length and sync values, loads DSKPTH from offset 12 of the structure in a4, programs ADKCON twice for drive motor timing, enables DMA read-audio in DMACON, sets INTREQ to request interrupt 2, writes DSKLEN twice more, then calls another routine.
- `frag_move_btst_beq_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then tests bit 1 of d1, then branches if the last result was zero, then copies 2 to the memory at an offset from a0, then copies 16384 to the memory at an offset from a0, then returns.
- `decode_mfm_sector_from_track`: Scans a raw MFM track buffer for sync words, decodes the odd and even bit streams of each sector header, and when the sector falls in the wanted range copies its data block into the destination buffer.
- `copy_sector_bytes_with_count`: Copies bytes one at a time from the source buffer pointed to by offset 8 of a structure in a4 to the destination buffer at offset 16, until either the remaining count at offset minus 4 reaches zero or 512 bytes have been copied.
- `frag_ori_andi_rts`: Short code fragment that merges 248 into the memory at a5, then masks the memory at a5 with 135, then merges 248 into the memory at a5, then returns.

### logged disk load from Super Cars (1990)(Gremlin)(Disk 1 of 2)[cr Melnok][t +1 Melnok].adf boot-block load

- `decode_sprite_data_stream`: Reads bytes from a source buffer in a1; a zero byte advances the destination pointer by 720 and loops, while 255 terminates.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (nop) and then falls through into the code that follows, with no return of its own.
- `animate_color_palette`: Loops over sixteen bytes of a global table, decrementing each non-zero entry by one and counting how many were changed; if any were decremented, copies sixteen words from the table into the Amiga hardware color registers starting at COLOR00, then branches back to repeat.
- `pulse_sprite_position_registers`: Loops 10 times, each iteration incrementing two byte-sized global variables at addresses 40201 and 40249 by one, running a delay loop of 2304 iterations, then decrementing both variables back by one, running another identical delay loop.
- `shift_sprite_position_registers`: Loops 7 times, each iteration decrementing two global bytes at addresses 40201 and 40249 by one while incrementing four other global bytes at addresses 40200, 40202, 40248, and 4024a by two, then running a delay loop of 2304 iterations.
- `reverse_sprite_position_shift`: Loops 7 times, each iteration incrementing two global bytes at addresses 40201 and 40249 by one while decrementing four other global bytes at addresses 40200, 40202, 40248, and 4024a by two, then running a delay loop of 2304 iterations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_clr_move_rts`: Short code fragment that clears the memory at an offset from a1, then copies the memory at a3 to the memory at an offset from a6, then clears the memory at an offset from a3 (2 times in a row), then returns.
- `frag_cmp_ble_move_add_rts`: Short code fragment that compares d0 with a location in the code, then branches if the comparison was less or equal, then copies a location in the code to d0, then copies d0 to the memory at an offset from a1, then copies the memory at an offset from a3 to d0, then adds the memory at an offset from a3 to d0 (2 times in a row), then copies d0 to the memory at an offset from a1, then returns.
- `decrement_timer_emit_word`: Decrements a 16-bit countdown at offset 3 of the structure in a3; if the result is nonzero, reads the word at offset 0 of that structure and stores it ORed with 32768 into the global word at offset 150 of a6.
- `decrement_counters_and_flip_sign`: Decrements two counters in a channel structure and accumulates other fields into a running total; it returns early while the first counter is still nonzero, and when the second counter expires it reloads it from another structure and flips the sign of a field.
- `mask_interrupt_status_bits`: Masks a global value with a fixed bit pattern, shifts it right seven bits and stores the result, then returns the input word unchanged; the listed facts also name the DMA and interrupt enable and request registers as touched.
- `decrement_counters_and_clear_flag`: Loads a word from a global variable, decrements a second global word at the next offset, then decrements a third global word at an earlier offset; if that third value is still non-negative it branches back to reload the first word.
- `initialize_race_track_segments`: Calls another routine, sets bit 1 of the CIAA PRA register (joystick fire button), stores timing values at offsets 154 and 156 in the structure pointed to by a6, then uses a byte from D0 as an index into a table of word-sized offsets to compute four base addresses for track segments spaced 68 bytes apart.
- `clear_object_state_and_call_command`: Clears a 16-bit field at offset 10 of the object structure in a1, writes a word from the table pointed to by a3 into offset 150 of the structure in a6, zeroes a word at offset 6 of that table entry, then calls the command stream processor for the object.
- `process_object_command_stream`: Processes a command stream for an object structure in a4: decrements a delay counter at offset 9, and when it reaches zero parses bytes from a buffer pointer at offset 1, handling opcodes 254 (store byte to offset 19), 255 (clear active flag at offset 11 and return), 253 (store signed byte to a global), negative opcodes below -16 (reset delay counter), and other values as indexed lookups into a global table.
- `dispatch_object_command_byte`: Reads a command byte from the buffer in a3 and branches on its value: values below 128 are masked to three bits and used as an index into two lookup tables to compute and store a pointer at offset 14 of the structure in a4; value 255 stores itself at offset 20; values below 192 store a four-bit mask at offset 56.
- `update_timer_counter`: When a timer flag is set, updates a slope value from a 16-bit delta when its sign bit is set and clears that bit; then either accumulates the value into an output short and decrements a byte counter, or decrements a second counter while it is nonzero.
- `update_countdown_timer_state`: Checks that two flag bytes at offsets 48 and 51 of the structure in a4 are both nonzero, then decrements a counter at offset 50; when it reaches zero, it reloads it from offset 49, decrements the flag at offset 51, adds a word at offset 52 to an accumulator at offset 54, and tests whether the sum exceeds a value from a pointer at offset 26.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `poll_interrupts_copy_sprite_data`: Calls another routine six times, then reads a value from a helper and polls two interrupt request bits (bit 6 and bit 4) in the custom chip's interrupt request register, clearing each pending flag.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_interrupt_and_copy_block`: Reads the interrupt-request register, acknowledges bit 6 if set and bit 16 if set (calling a sub-routine for the latter), then adds a global counter to an accumulator; when the low nibble of the accumulator reaches zero it clears the counter and copies fifteen words from a computed source offset into a destination buffer using a loop.
- `dispatch_function_pointers_by_value`: Saves all registers, loads a global pointer table into a1 and calls through its first entry; if a global word at offset 1190 is non-negative it either copies that value to another global at offset 1192 and calls the table's first function (when not equal to 999) or sets the second global to -1 and calls the table's seventh entry (when equal to 999).
- `assemble_longword_from_stack_words`: Pops two 16-bit values from the stack, adds constants to each, extracts and shifts individual bits to compose a single longword stored at a global variable; then increments a global counter and when its low two bits equal three it increments again and calls a sub-routine before restoring registers and returning via RTE.
- `frag_move_rts`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_2`: Short code fragment that copies d0 to a fixed memory address, then returns.
- `frag_move_rts_3`: Short code fragment that copies 999 to a fixed memory address, then returns.
- `frag_move_bsr_movea_rts`: Short code fragment that copies 96 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `or_merge_four_blocks_into_one`: Stores the value 112 into a global variable, calls two sub-routines, then loops 256 times reading one longword from each of four source regions offset by 0, 1024, 2048, and 3072 bytes from a base pointer, OR-ing them together and storing the result sequentially into the destination region at the base address.
- `frag_move_bsr_movea_rts_2`: Short code fragment that copies 113 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `combine_five_buffers_by_or_ing`: Loads a global base pointer into six registers spaced 8032, 16064, 24000, 32000, and 40096 bytes apart, then loops 2000 times OR-ing the longwords at those five offsets together and storing the result at the base.
- `or_merge_six_blocks_into_one`: Stores the value 161 into a global variable, calls two sub-routines, then loops 138 times reading one longword from each of six source regions spaced 552 bytes apart from a base pointer, OR-ing all six together and storing the result sequentially into the destination region at the base address.
- `frag_move_bsr_movea_rts_3`: Short code fragment that copies 162 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `frag_move_bsr_movea_rts_4`: Short code fragment that copies 163 to a fixed memory address, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then returns.
- `process_color_command_table_entries`: Loads three tables into a0, a1, and a2, reads a longword from each of two tables into d0 and d1, then reads a byte from the third table; if that byte is 255 it enables interrupts by writing 32767 to INTENA and increments a word in COLOR00.
- `decompress_bitstream_data`: Searches a table pointed to by a global variable for a pair of magic markers, then reads a length word and a destination offset from the preceding header.
- `frag_subq_clr_add_bne_move_addx_dbra_rt`: Short code fragment that subtracts 1 from d1, then clears d2, then adds d0 to d0, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d0, then copies 255 to the condition codes, then adds d0 and the extend flag to d0, then adds d2 and the extend flag to d2, then loops back while counting down d1, then returns.
- `frag_movea_move_dbra_rts`: Short code fragment that copies an address to a0, then copies an address to a1, then copies 31 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then returns.
