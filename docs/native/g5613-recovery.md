# Game 5613 (Leander (1991)(Psygnosis)(Boot)[cr CPY]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05613). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3604480 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 63 of 63 named (0 author symbols), 63 of 63 described (17 by rule, 11 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 91 of 91 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1522 of 1522 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 214 |
| data | 2620428 |
| padding | 798 |
| unused | 983040 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf:bootblock | 1 | 47 | 2 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf boot-block load | 1 | 409 | 26 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf boot-block load | 1 | 1066 | 35 |

## Cases handled

- leander (1991)(psygnosis)(disk 2 of 4)(1)[cr cpy]/Leander (1991)(Psygnosis)(Disk 2 of 4)(1)[cr CPY].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)(disk 3 of 4)(2)[cr cpy]/Leander (1991)(Psygnosis)(Disk 3 of 4)(2)[cr CPY].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)(disk 4 of 4)(3)[cr cpy]/Leander (1991)(Psygnosis)(Disk 4 of 4)(3)[cr CPY].adf: custom-format (non-DOS) disk, 1594 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)(Boot)[cr CPY]/Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf: the boot block reads 4608 bytes from disk offset 209920 to an address (found statically); recovered as a unit
- Leander (1991)(Psygnosis)(Boot)[cr CPY]/Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf: the boot block reads 118272 bytes from disk offset 214528 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 15 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 12 immediate, 3 immediate+address
- Leander (1991)(Psygnosis)(Boot)[cr CPY]/Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf: 2 logged loads cover 0 bytes of the image
- 3 packed track region(s), 2616320 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf:bootblock

- `allocate_chip_memory_fallback`: Calls another routine via branch-to-subroutine, sets fields at offsets 28, 36, 40, and 44 of a structure pointed to by a1 with chip memory type, size, and load address values, then calls AllocMem through the exec library.
- `frag_movem_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf boot-block load

- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a6, then jumps to another point in the code.
- `check_boot_and_load_disk_driver`: Reads the disk status register and tests bit 7 of the custom chip flag at offset 4097; if set, it jumps to a cold-start path that sets up the stack pointer at chip RAM top, disables all DMA and interrupts by writing to three custom registers, clears a region starting at address 1024, loads two driver code blocks from chip RAM into memory via a copy helper, and jumps to the loaded code.
- `dispatch_disk_command`: Saves registers, initializes a driver state block at offset 20 of a global structure (clearing fields, storing the current ADKCON value from offset 16 of the custom chip area into offset 22, setting a timeout to 65535), then dispatches on a command number in d1 via a chain of decrements and branches.
- `frag_movem_bsr_movea_move_moveq_pea_bra`: Short code fragment that saves registers on the stack, then calls another routine, then copies the memory at an offset from a5 to a0, then copies 4096 to d7, then loads 0 into d0, then pushes the address of a fixed memory address onto the stack, then saves registers on the stack, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `set_bit_and_poll_status`: Sets a specific bit in the byte at offset minus one of the structure in a4, using the low three bits of d0 as the bit index.
- `poll_drive_for_matching_status`: If the argument in d0 is non-negative, it stores the argument plus three in a control byte at offset 4 of a structure in a5 and calls two other routines.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `read_disk_track_data`: Locates a track entry from a table via a shifted index in d1, reads its data pointer into the structure at offset 14, then scans for a matching byte to compute a sector count stored as a byte in a global variable.
- `frag_bne_moveq_move_addq_bra_movem_rts`: Short code fragment that branches if the last result was not zero, then loads 0 into d0, then copies a location in the code to d0, then adds 1 to d0, then jumps to another point in the code, then restores saved registers from the stack, then returns.
- `unpack_bit_interleaved_chunks`: Iterates up to 11 entries from a linked list pointed to by offset 10 of a5, skipping nodes whose first word equals the value 17545.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_cmpi_bne_bra`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns, then compares the memory at a0 (advancing a0) with 17545, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_lea_bset_btst_beq_bclr_lsr_b`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then sets bit 2 of the memory at a1, then tests bit 0 of d0, then branches if the last result was zero, then clears bit 2 of the memory at a1, then shifts d0 right by 1, then calls another routine, then restores saved registers from the stack, then returns.
- `step_motor_toward_target`: Compares d0 against a 16-bit counter at offset 0 of a5 and returns if equal.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `pulse_drive_control_bits`: Calls a routine, then tests bit 4 of CIAA_PRA; while that bit is set it sets bit 1 of CIAB port B, calls a delay routine, clears bit 0, calls the delay again, sets bit 0, calls another routine, and loops back.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_register_change`: Repeats a bounded number of times a spin that waits for a byte in a structure pointed to by an address register to change, using the input word as the repetition count.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 4)(Boot)[cr CPY].adf boot-block load

- `frag_addi_subi_cmpi_bne_move`: Short code fragment that adds 1 to a fixed memory address, then subtracts 15 from a fixed memory address, then compares a fixed memory address with 300, then branches if the last result was not zero, then copies an address to a fixed memory address.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_global_values`: Writes zero to a longword at a global variable, writes negative six hundred forty-four to another longword, then compares a third longword to five hundred three and, if not equal, returns; otherwise it writes twelve, negative eighteen, and twenty to three global variables and writes a longword to a fourth global variable before returning.
- `adjust_global_values_and_check`: Subtracts 2 from a word at one global address, adds 4 to the next word, adds 6 to the following word, then decrements a byte at another global address.
- `frag_move_rts`: Short code fragment that copies an address to a fixed memory address, then returns.
- `swap_buffers_and_reset_record`: Waits while a busy bit in a record is set, then resets several record fields and swaps three pairs of shared buffer pointers, writing the pointers back into the record.
- `initialize_level_geometry`: Initializes level data by computing 52 coordinate pairs using fixed-point arithmetic and trigonometric lookups, storing them into a buffer.
- `copy_word_pairs_from_table`: Copies a word pair from the input record into a shared pair and calls a routine.
- `compute_line_segment_step`: Orders two coordinate pairs, computes a screen offset from their absolute differences and the larger distance, and looks up a table value for the step.
- `store_record_values_when_idle`: When a shared counter is zero, waits until a busy bit in the record clears, then stores five longword values from shared globals into record fields.
- `init_audio_channels_and_tables`: Sets a shared flag, clears the four audio volume registers and writes a fixed value to the DMA control register.
- `advance_channels_and_wait_raster`: Advances two byte counters as its sibling routine does, calls a set of routines for each channel while a limit holds, then writes the DMA control register and waits on the raster position.
- `update_channel_records_each_frame`: Walks four channel records spaced 64 bytes apart, toggling a busy word, copying a table value into a record field and advancing a per-channel position.
- `load_animation_frame_fields`: Uses one byte of the caller's record as an index into three lookup tables, storing the looked-up frame values into the record's animation fields and clearing a flag byte.
- `apply_channel_slide_step`: Stores the result of a helper into the channel record and, while a slide counter is nonzero, adds the record's slide offset to a pitch word and advances the counter's fractional byte by a step value.
- `frag_moveq_move_tst_beq_subq_rts`: Short code fragment that loads 0 into d1, then copies d1 to the memory at an offset from a2 (2 times in a row), then tests the memory at an offset from a2, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then returns.
- `initialise_voice_and_write_entry`: When the record's trigger field is set, it clears the record's counters, sets its state to 4, looks up an entry in the sequence table and a starting value in a second table, then writes a longword and two words into the output buffer.
- `update_pitch_and_clamp`: Adds a slide value to a pitch counter, clamps the result between 95 and 5760, and writes the final pitch value to an output buffer.
- `step_repeat_counter`: While a table count is non-zero, it increments the record's counter until it reaches the table's limit, then adds the table count to the record's offset field.
- `dispatch_channel_effect_command`: Decodes the low nibble of a command word and applies one effect when the record's flags allow it: a table-driven pitch, a slide negate or copy, a volume ramp up or down, a level write, an output volume, or a flag change.
- `slide_pitch_toward_target`: Looks up a target pitch from a table using the record's command index, derives the signed step needed to reach it, and moves the current pitch toward the target by that step, stopping exactly on the target and returning the pitch.
- `set_pitch_from_command_table`: Computes a table index from the command word and a byte in the caller's data, then loads the pitch value at that index into the record.
- `frag_move_neg_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then negates d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `check_flags_and_clamp_counter`: Tests a 16-bit field at offset 18 of the structure in a2, exiting if nonzero, then checks a byte flag at offset 4 of a0 and a word at offset 48 of the structure.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `copy_byte_to_two_locations`: Copies a single byte from a table into two consecutive byte locations in another structure.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a0, then returns.
- `frag_move_add_cmp_blt_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies d0 to an indexed entry from a6, then adds d0 to d0 (2 times in a row), then compares d0 with 255, then branches if the comparison was less, then copies 255 to d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_move_andi_beq_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then masks d0 with 15, then branches if the last result was zero, then copies d0 to the memory at an offset from a0, then returns.
- `frag_movea_tst_beq_move_cmp_addq_rts`: Short code fragment that copies the memory at an offset from a2 to a4, then tests the memory at an offset from a4, then branches if the last result was zero, then copies the memory at an offset from a4 to d6, then compares d6 with the memory at an offset from a2, then branches if the last result was zero, then adds 1 to the memory at an offset from a2, then returns.
- `step_primary_envelope_pitch`: Advances the primary envelope counter using its own record fields, reloading the counter and adding a lookup-table value to the pitch when the segment ends, otherwise incrementing the counter.
- `advance_sample_envelope_segment`: Steps a sample envelope: when its counter reaches the limit it reloads the counter and, if the table rate byte is non-negative, writes a longword and word for the new sample into the output buffer; a negative rate just backs the counter off by one.
- `frag_bsr_move_lsr_rts`: Short code fragment that calls another routine, then copies the memory at an offset from a2 to d0, then shifts d0 right by 2, then copies d0 to an indexed entry from a6, then returns.
- `run_envelope_state_machine`: Advances the record's level envelope one step according to its state: a ramp up, a ramp down, a counted pause, or a timed hold, moving to the next state when each one finishes.
