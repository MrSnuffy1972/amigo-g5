# Game 5615 (Leander (1991)(Psygnosis)[cr Flashtro][a bootblock]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05615). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2711344 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 138 of 138 named (0 author symbols), 138 of 138 described (40 by rule, 53 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 331 of 331 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2275 of 2286 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3269 |
| code | 10542 |
| data | 2524974 |
| padding | 15 |
| unused | 172544 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf:bootblock | 1 | 37 | 1 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf boot-block load | 1 | 431 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1818 | 110 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 0 | 0 |

## Cases handled

- Leander (1991)(Psygnosis)[cr Flashtro]/Leander (1991)(Psygnosis)(Disk 2 of 3)[cr Flashtro].adf: custom-format (non-DOS) disk, 1729 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Flashtro]/Leander (1991)(Psygnosis)(Disk 3 of 3)[cr Flashtro].adf: custom-format (non-DOS) disk, 1480 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Flashtro][a bootblock]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf: custom-format (non-DOS) disk, 1723 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr Flashtro][a bootblock]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 331 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Leander (1991)(Psygnosis)[cr Flashtro][a bootblock]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf: 1 logged loads cover 4608 bytes of the image
- Leander (1991)(Psygnosis)[cr Flashtro][a bootblock]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf: 3 track-loaded blocks found in recovered runtime segments and classified through them
- 4 packed track region(s), 2521600 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf:bootblock

- `bootblock_load_and_launch`: Sets up an IORequest for a disk read command with length 4608 bytes, issues it via DoIO, then attempts to allocate memory in three decreasing sizes (an address, an address, and an address bytes) using AllocMem with clear semantics.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr Flashtro][a bootblock].adf boot-block load

- `process_file_table_and_seek_disk`: Dispatches on a command value in d1: for command 5 it saves a pointer and sets a size to 4096; otherwise it calls a helper routine, then loops through a table of 16-byte entries summing sizes from offset 12 until the entry count matches d1.
- `search_name_table_for_string`: Compares a zero-terminated string with up to 192 fixed-length entries of sixteen bytes, comparing up to twelve characters in each.
- `seek_track_and_read_sector`: Computes a target track number by dividing a combined position value by 5632, stores it in a global variable, then steps the disk head direction using CIA port B bits until the track index register matches.
- `frag_clr_move_btst_beq_bclr_rts`: Short code fragment that clears the memory at an offset from a4, then copies 25 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then tests bit 0 of the memory at an offset from a4, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a4, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a5, then branches if the last result was not zero, then returns.
- `frag_bclr_bsr_bset_rts`: Short code fragment that clears bit 0 of the memory at a4, then calls another routine, then sets bit 0 of the memory at a4, then calls another routine, then returns.
- `read_disk_block_chunk`: Computes a chunk size as 1024 bytes or the remaining byte count if less, then calls a disk read routine with that size.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `prepare_track_sync_and_verify`: Sets disk control registers and fills a buffer with eighty words of alternating-bit padding followed by the disk sync word.
- `frag_cmp_bne_rts`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_bgt_bset_bsr_bclr_subq_bra`: Short code fragment that branches if the comparison was greater, then sets bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_bclr_bsr_bset_addq_bra`: Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_bsr_btst_beq_bset_bclr_bra`: Short code fragment that calls another routine, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_register_change`: Repeats a bounded number of times a spin that waits for a byte in a structure pointed to by an address register to change, using the input word as the repetition count.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `vbi_frame_sync_and_dispatch`: Waits for vertical blank on VHPOSR, checks CIAA_PRA bit 7 for a fire button press, and after a delay counter expires calls several subroutines in sequence with delay values of 100, 10, and 100.
- `frag_nop_lea_jsr_rts`: Short code fragment that pauses for one no-operation step (2 times in a row), then loads the address of a location in the code into a5, then calls another routine, then returns.
- `dispatch_disk_command_by_type`: Clears fields at offsets 20, 3, 2, 14, and 18 of the structure in a5, saves the value from offset 16 of the structure in a6 into offset 22, then dispatches to one of ten sub-handlers based on a command number in d1 by repeatedly decrementing and testing for negative.
- `frag_bsr_tst_beq_move_bra`: Short code fragment that calls another routine (2 times in a row), then tests d1, then branches if the last result was zero, then calls another routine, then copies the memory at an offset from a5 to d1, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 65535 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_btst_bne_move_bra`: Short code fragment that calls another routine, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then copies 65529 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_tst_beq_bra`: Short code fragment that calls another routine, then tests d1, then branches if the last result was zero, then calls another routine (2 times in a row), then tests d1, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 65533 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_btst_bne_move_bra_2`: Short code fragment that calls another routine, then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then copies 65529 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_tst_beq_bra_2`: Short code fragment that calls another routine, then tests d1, then branches if the last result was zero, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_btst_bne_move_bra_3`: Short code fragment that calls another routine (2 times in a row), then tests bit 3 of a fixed memory address, then branches if the last result was not zero, then copies 65529 to the memory at an offset from a5, then jumps to another point in the code.
- `retry_disk_seek_operation`: Loops up to 80 times, each iteration setting bit 2 of the CIAB port B register and clearing the word at offset 18 of the structure in a5, calling another routine, then clearing bit 2 and writing 1 to that same offset and calling another routine again.
- `initialize_four_track_buffers_and_set`: Calls another routine four times with indices 0 through 3, advancing the pointer in a1 by 1024 bytes each time to prepare four track buffer slots.
- `toggle_ciab_bit2_loop`: Calls three subroutines (the last with d0 set to 1), then sets bit 2 of CIAB port B, clears the word at offset 18 of the structure in a5, calls another routine, clears bit 2 of CIAB port B, stores 1 into that same word, and calls again.
- `read_six_blocks_with_error_check`: Calls another routine, then loops up to six times reading blocks of size 1024 bytes into successive 1024-byte offsets from the pointer at offset 6 of a5.
- `toggle_disk_motor_and_check_track_zero`: Writes 3 to the byte at offset 4 of a5, calls two subroutines, then sets bit 3 of CIAB port B. Writes 4 to the same byte, calls two more subroutines, then tests bit 3 of CIAA port A; if set it branches away, otherwise stores -7 into the word at offset 20 from a5 and branches onward.
- `seek_track_with_motor_off`: Clears bits 4 and 3 of the CIAB port B register, then loops up to 80 times toggling bit 2 while writing 0 then 1 to the word at offset 18 of the structure in a5, calling another routine after each toggle and checking the word at offset 20 for early exit.
- `toggle_drive_bits_and_retry`: Sets bit 4 and clears bit 3 of the CIAB port B register, calls another routine, then checks a word at offset 20 of the structure in a5 for nonzero.
- `verify_disk_data_integrity`: Repeatedly writes data blocks to two disk tracks selected by offset 4, reads them back into a secondary buffer at an offset of 81920 bytes from the primary buffer, and compares the contents for errors.
- `frag_move_bra_3`: Short code fragment that copies 65527 to the memory at an offset from a5, then copies a1 to a fixed memory address, then copies a2 to a fixed memory address, then jumps to another point in the code.
- `read_six_blocks_advancing_buffer_pointer`: Calls another routine, then loops up to six times reading blocks of size 1024 bytes, advancing the pointer in a1 by 1024 each iteration.
- `frag_moveq_bset_clr_bsr_tst_bne_rts`: Short code fragment that loads 1 into d0, then sets bit 2 of a fixed memory address, then clears the memory at an offset from a5, then calls another routine (2 times in a row), then tests the memory at an offset from a5, then branches if the last result was not zero, then calls another routine, then returns.
- `initialize_memory_block`: Fills a block of memory with ones by writing the value a fixed address repeatedly in a loop, then writes the ASCII string 'Reserved' followed by a zero longword and the value 16384 at the start of the block.
- `frag_bsr_bra`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `set_motor_clear_flag_read_four_blocks`: Saves registers, calls another routine, sets bit 2 of CIAB port B, clears the word at offset 18 from a5, then calls yet another routine.
- `frag_move_bsr_bra`: Short code fragment that copies a0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `frag_tst_bmi_addq_move_bsr_rts`: Short code fragment that tests d0, then branches if the last result was negative, then adds 3 to d0, then copies d0 to the memory at an offset from a5, then calls another routine (2 times in a row), then returns.
- `reset_drive_and_wait_for_fire_button`: Clears the word at offset 20 of the structure in a5 and stores 3 as a byte at offset 4, then clears bit 7 and bit 3 of the CIA B port register to reset the disk drive signals.
- `validate_track_and_clear_counter`: Calls two subroutines, then checks whether the word at offset 20 of the structure in a5 is zero; if not, it branches away.
- `compare_strings_in_table`: Compares up to 12 bytes from two pointers, advancing through a table with 16-byte stride for up to 191 entries.
- `frag_addq_movem_lea_dbra_moveq_rts`: Short code fragment that adds 1 to d1, then restores saved registers from the stack, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d7, then loads 0 into d1, then restores saved registers from the stack, then returns.
- `fill_and_mark_data`: Writes four longwords of a fixed address at an offset computed by shifting d1 left by 4 and adding to a base pointer from a global variable.
- `check_signed_bytes`: Iterates through 191 entries spaced 16 bytes apart from a base pointer, checking if each entry's first byte is negative.
- `copy_sector_data_and_scan_for_marker`: Clears byte 3 of the structure in a5, computes a destination pointer from the buffer base at offset 6 of a5 indexed by d1 shifted left by 4, copies up to 12 bytes from a0 into that slot stopping early on a null terminator, then stores a long value from d0 at offset 12 within the slot.
- `write_sectors_with_track_matching`: Copies a byte from offset 2 of the structure in a5 into the buffer pointed to by a2, then divides d2 by 12 to compute a track number and side flag.
- `write_sectors_with_motor_control_loop`: Checks a byte flag at offset 3 from a5 and conditionally calls another routine.
- `write_remaining_data_blocks_with_loop_2`: Loads a pointer from offset 6 of a5, shifts d1 left by 4 to index into it, reads a longword at offset 12 of the indexed entry and stores it at offset 14 of a5.
- `write_remaining_data_blocks_with_loop`: Sets bit 2 of CIAB port B, clears the word at offset 18 from a5, optionally clears bit 2 based on a register value, and calls two subroutines.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `compare_value_and_mark_error_2`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `process_and_set_flag_bits`: Computes an address by multiplying d1 by 2052 and adding to a base pointer at offset 166, then calls two subroutines with different parameters.
- `frag_bclr_movem_rts`: Short code fragment that clears bit 7 of the memory at a0, then restores saved registers from the stack, then returns.
- `fill_memory_with_pattern`: Fills a memory block starting at a pointer from offset 10 of a global variable with the pattern 43690 repeated 79 times, then writes 17545 and a fixed address.
- `store_values_and_wait`: Writes several values into a structure, copies a longword from one location to another, and then calls a routine that waits for a bit to be set.
- `interleave_bits_from_source`: Iterates through a source table to perform bitwise manipulations and stores the results into a destination buffer.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts_2`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_4`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `fill_buffer_and_wait`: Writes several values to offsets in a structure at a6, then fills memory with 43690 repeated 79 times followed by 17545.
- `frag_cmp_bne_rts_2`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `toggle_motor_bits_and_decrement_counter`: Branches forward if a condition is met, otherwise sets bit 1 of CIAB port B, calls a delay routine, clears bit 0 of CIAB port B, calls the delay again, then sets bit 0.
- `toggle_bits_and_compare`: Clears bit 1 then bit 0 of CIAB port B, calling a delay routine between each change, then sets bit 0 and calls another routine.
- `frag_bsr_move_moveq_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `check_button_and_toggle`: Calls a delay routine, then tests bit 4 of CIAA port A; if clear it exits.
- `frag_clr_rts_2`: Short code fragment that clears the memory at an offset from a5, then returns.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `rearrange_bits_in_buffer`: Processes pairs of words from a source buffer in a loop, shifting the first word left by 1 and masking it with 43690, masking the second word with 21845, then OR-ing them together and storing the result to a destination buffer.
- `frag_move_moveq_bsr_rts_5`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_6`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_register_change_2`: Repeats a bounded number of times a spin that waits for a byte in a structure pointed to by an address register to change, using the input word as the repetition count.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `decode_arithmetic_bitstream_tokens`: Decodes one or more tokens from an MSB-first bitstream pointed to by a0 (decrementing), writing decoded bytes to a growing buffer at a1 (decrementing).
- `decode_arithmetic_bitstream_token`: Reads a bitstream from a0 (decrementing, MSB-first) to decode a token: if the first bit is clear it reads a 6-bit value and adds an offset of 64; if set it reads an 8-bit value.
- `return_immediately`: The routine consists of a single rts instruction and returns to the caller without performing any operation.
- `frag_moveq_jsr_rts`: Short code fragment that loads 0 into d1, then calls another routine, then returns.
- `call_another_routine_repeatedly`: Calls another routine six times in sequence and then returns.
- `frag_move_lea_jsr_tst_bne_rts`: Short code fragment that copies 0 to d2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `retry_load_then_update_globals`: Loops calling a subroutine with zero in d2, a chip RAM address in a0, and a fast RAM address in a1 until it returns zero.
- `retry_copy_then_initialize_subsystems`: Calls a subroutine with zero in d2, a source address at offset 23638 in chip RAM, and a destination at offset a fixed address in fast RAM, repeating until it returns zero.
- `retry_copy_then_transfer_data`: Calls a subroutine with zero in d2, a source address at offset 23598 in chip RAM, and a destination at offset 31968 in fast RAM, looping until it returns zero.
- `retry_load_chip_to_fast_buffer`: Calls a subroutine with zero in d2, a source address at offset 23598 in chip RAM, and a destination buffer in fast RAM, retrying if the result is nonzero.
- `retry_load_second_chip_source`: Calls a subroutine with zero in d2, a source address at offset 23614 in chip RAM (different from R2), and a destination buffer in fast RAM, retrying if the result is nonzero.
- `retry_load_third_chip_source`: Calls a subroutine with zero in d2, a source address at offset 23622 in chip RAM (different from R2 and R3), and a destination buffer in fast RAM, retrying if the result is nonzero.
- `retry_copy_then_call_helpers_and_transfer`: Calls a subroutine with zero in d2, a source at offset 23646 in chip RAM, and a destination at offset a fixed address in fast RAM, repeating until it returns zero.
- `wait_and_call_in_loops`: Sets a counter to 63, then for each count waits until a global variable reads minus one, calls a subroutine 32 times, and decrements the counter until it reaches minus one.
- `count_up_waiting_and_calling`: Sets a counter to zero and counts up to 64, and each pass waits until a global variable reads minus one, then calls a subroutine 32 times.
- `wait_for_global_then_spin`: Waits until a global variable equals minus two, then spins forever in an empty loop.
- `lookup_nibbles_into_word`: Uses three fields of a source word as indices into a byte table at a computed base, combines the looked-up bytes with carries into one word, and stores it through a destination pointer.
- `initialize_blitter_and_memory`: Copies eight longwords from a fixed source into a fixed destination, clears 10000 longwords of memory, advances a counter with wrap-around, and writes a set of constants to blitter registers.
- `frag_cmpi_bne_move_lea_clr_rts`: Short code fragment that compares a fixed memory address with 144, then branches if the last result was not zero, then copies 992 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 33792 to a fixed memory address, then copies 33760 to a fixed memory address, then returns.
- `install_vector_and_enable_interrupts`: Stores a routine address into a global variable and then writes a constant value to another global variable.
- `handle_interrupt_request_flags`: Checks bit five of a global byte to call gated subroutines, otherwise writes bit six or bit four to the global variable while touching interrupt and custom registers.
- `perform_table_operations`: Clears a block of memory, copies a series of values from one table to another, calls another routine repeatedly, and then writes several zeroed longwords to a series of memory locations.
- `find_max_entry_and_clear_audio_volumes`: Scans up to 128 byte entries at offset 952 of a structure pointed to by a global pointer, finding the largest value.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `process_audio_command_sequence`: Processes audio playback commands by reading command bytes from a table indexed by a counter, dispatching on a state variable to either start or stop DMA-driven audio output, configure four Amiga Paula audio channels (writing AUD0LCH through AUD3LCH and their length registers), look up sample positions in a 36-entry sorted table, or handle control nibbles that toggle playback flags and set volume.
- `process_display_command_entry`: Fetches a 4-byte command word from a table indexed by d1, looks up sprite position data from a secondary table using the upper nibble of byte 2, and writes DMA control to a fixed address when the lower 12 bits of the command are nonzero.
- `update_limit_status`: Compares a value from a pointer against a threshold and updates a byte in a structure to indicate if the value is less than that threshold.
- `process_command_nibble`: Dispatches on the low nibble of the command word at offset 2 in a6, adjusting position fields at offsets 16 and 18 of the structure or writing values to output pointers in a5 and a4.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `frag_move_bsr_bra_2`: Short code fragment that copies a0 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine (3 times in a row), then jumps to another point in the code.
- `frag_move_ori_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then copies 16 to a fixed memory address, then copies 2 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 33024 to a fixed memory address, then merges 120 into a fixed memory address, then returns.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `pulse_disk_control_lines_in_loop`: Initializes a counter in d2 to zero and tests it, branching immediately to an exit since the counter is already zero.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `configure_disk_dma_and_poll_interrupt`: Calls a setup routine, clears bit 2 of CIAB_PRB, writes 33296 to DMACON, stores a global pointer into DSKPTH, clears DSKLEN, calls another routine, then writes three values (16384 and two copies of 46968) to DSKLEN. It then polls INTREQR up to an address times checking for bit 1; if set it writes 2 to INTREQ and returns.
- `frag_move_btst_beq_rts_5`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `enable_interrupts_dma_and_adkcon`: Sets bits 7 and 3 and clears bit 3 of CIAB_PRB. Then loads three global word values, sets bit 15 on each (enabling DMA and interrupts), and writes them to INTENA, DMACON, and ADKCON respectively.
- `scan_word_table_for_tag`: Reads longwords from a table pointed to by a global pointer, advancing two bytes per entry, and shifts each value left by one bit up to 16 times while checking whether the upper 16 bits match the tag 17492.
- `search_longwords_for_magic_value`: Iterates over longwords pointed to by a0, advancing the pointer by 2 each time.
- `frag_subi_bmi_clr_rts`: Short code fragment that subtracts 6700 from d5, then branches if the last result was negative, then clears d0, then returns.
- `frag_move_divu_bra`: Short code fragment that copies 0 to d0, then divides d0 by 0 (unsigned), then jumps to another point in the code.
