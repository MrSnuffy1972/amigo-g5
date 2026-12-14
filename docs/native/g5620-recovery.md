# Game 5620 (Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05620). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (2715280 top-level bytes in 10 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 124 of 124 named (0 author symbols), 124 of 124 described (34 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1125 of 1125 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2555 of 2555 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 5406 |
| code | 10150 |
| data | 2481591 |
| padding | 21 |
| unused | 218112 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf:bootblock | 1 | 49 | 2 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf boot-block load | 1 | 93 | 3 |
| logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf boot-block load | 1 | 155 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1681 | 80 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 90 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 144 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 12 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 227 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 99 | 5 |

## Cases handled

- Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf: custom-format (non-DOS) disk, 1753 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)(disk 2 of 3)[cr sr]/Leander (1991)(Psygnosis)(Disk 2 of 3)[cr SR].adf: custom-format (non-DOS) disk, 1695 non-empty blocks: matched against track-loaded segments
- leander (1991)(psygnosis)(disk 3 of 3)[cr sr]/Leander (1991)(Psygnosis)(Disk 3 of 3)[cr SR].adf: custom-format (non-DOS) disk, 1400 non-empty blocks: matched against track-loaded segments
- Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf: the boot block reads 2048 bytes from disk offset 899072 to an address (found statically); recovered as a unit
- Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf: the boot block reads 2560 bytes from disk offset 1536 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500-unpk00): 812 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 82 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 50 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 28 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf: 2 logged loads cover 4608 bytes of the image
- Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- Leander (1991)(Psygnosis)[cr SR][f NTSC - crack][t +15 DC]/Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf: blocks 2-2 (bytes 1024-1536) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.95)
- leander (1991)(psygnosis)(disk 2 of 3)[cr sr]/Leander (1991)(Psygnosis)(Disk 2 of 3)[cr SR].adf: blocks 2-4 (bytes 1024-2560) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.37)
- leander (1991)(psygnosis)(disk 3 of 3)[cr sr]/Leander (1991)(Psygnosis)(Disk 3 of 3)[cr SR].adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.000, entropy 2.67)
- 4 packed track region(s), 2473472 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf:bootblock

- `allocate_chip_memory_and_exit`: Sets up fields in the boot block structure pointed to by a1 (type 2, length 2048 bytes at chip address an address, load segment at an address) and calls a library routine via the jump table.
- `set_request_fields_call_library`: Stores fixed values into four fields of a request structure pointed to by a1, makes one library call via the jump table at offset minus 456 from a6, then saves all registers and calls code at address a fixed address before restoring them.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf boot-block load

- `frag_move_dbra_moveq_rts`: Short code fragment that copies 65535 to d0, then copies d0 to a fixed memory address, then loops back while counting down d0, then loads 255 into d0, then returns.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Leander (1991)(Psygnosis)(Disk 1 of 3)[cr SR][f NTSC - crack][t +15 DC].adf boot-block load

- `push_word_and_shift_longword`: Pops a longword from the stack pointed to by a0, stores its low byte into d7 and writes that word to the address in a5, then sets the CCR extend flag to 16 (bit 4) and rotates d0 right through X by one bit before returning.
- `shift_bits_and_copy_bytes`: Shifts a longword in d0 right one bit at a time, calling another routine when it reaches zero to refill the value, accumulating shifted-out bits into d2 over a loop of d1 iterations.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_vposr_poll_fire_button`: Waits for the vertical beam position register to reach specific values, then polls the fire button bit in the CIA port A register while decrementing a counter with DBRA. Calls several subroutines between waits and checks a global variable against zero and 19200 before branching.
- `initialize_disk_and_delay`: Saves registers, loads a chip base address into a6 and a data structure pointer into a5, clears several fields in that structure, saves the value at offset 16 of the chip registers (CIAA interrupt requests) into offset 22 of the structure, then executes a fixed sequence of subq and nop instructions as a delay.
- `check_tag_and_clear_port`: Calls subroutines and writes a full byte of ones to the CIA B port register, then runs a further subroutine if the first longword at a pointer reads as the text PP20.
- `scan_table_and_toggle_port_bit`: Stores two pointers into a structure, calls another routine with constants 1024 and 4096, then loops up to 128 times comparing a result against table entries; on match it clears a word at offset 20 of the structure and toggles bit 3 of CIAB_PRB, or on exhausting the loop it sets that word to -1.
- `match_case_insensitive_record`: Compares a null-terminated string from a2 against successive 32-byte records pointed to by a1, converting lowercase letters to uppercase for comparison; on a full match it reads two longwords from offsets 24 and 28 of the matched record, storing one into a global variable.
- `swap_code_block_around_call`: Copies a 60-byte saved block over its own code, moves a source range into a working area, and calls a subroutine.
- `decompress_lz77_block`: Checks for a magic tag at the source buffer; if absent, copies raw bytes to the destination.
- `frag_lsr_beq_rts_move_roxr`: Short code fragment that shifts d5 right by 1, then branches if the last result was zero, then returns, then copies the memory just below a0 (moving a0 down) to d5, then rotates d5 right through the extend flag by 1, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (subq.w) and then falls through into the code that follows, with no return of its own.
- `shift_longword_with_refill`: Shifts a longword in d5 right by one bit for d0+1 iterations, collecting the shifted-out bits into d1 via rotate-exchange.
- `split_offset_and_iterate_range`: Stores start and end addresses, divides a byte offset by 5632 into quotient and remainder, then calls subroutines in a loop until the address reaches the end.
- `frag_move_btst_bne_bclr_nop_bset_bsr_rt`: Short code fragment that copies the memory at an offset from a4 to d0, then tests bit 0 of d0, then branches if the last result was not zero, then clears bit 1 of the memory at a5, then clears bit 0 of the memory at a5, then pauses for one no-operation step, then sets bit 0 of the memory at a5, then calls another routine, then returns.
- `toggle_control_register_bit_zero`: Writes value 127 to a hardware register via a5, clears bit 3 then sets bit 1 of the same register, tests bit 4 at offset 3841 from a5, and in a loop toggles bit 0 while calling another routine each iteration.
- `pulse_bit0_for_half_count`: Clears bit one of a control byte, halves a word value, then repeatedly clears and sets bit zero while calling a subroutine, until the count is zero.
- `write_control_bytes_wait_bit0`: Writes four control values to bytes at fixed offsets from an address register, then polls one of those bytes until bit zero is set.
- `copy_sectors_from_offset`: Sets or clears bit two of a control byte from a flag, calls a subroutine, then splits a byte offset into 512-byte sector and remainder values to copy data from a buffer into a destination.
- `decode_disk_sectors_with_checksum`: Arms disk DMA with sync word 17545 via the custom chip registers, then scans a read buffer for sync-marked sectors; for each sector it decodes 128 longwords of MFM data into an output area and checks an XOR checksum, restarting the outer loop when the checksum fails.
- `validate_block_data`: Advances a pointer by 1024 bytes and calls another routine three times with d1 values of 0, 2, and 3, checking after each call whether a word at offset 20 of a structure is nonzero and branching to an error path if so.
- `compare_value_and_mark_error`: Calls two helpers and, when the D7 argument equals the expected block size, compares the second helper result with an argument.
- `interleave_and_set_status_byte`: Loads a pointer from a structure, multiplies d1 by 2052 to index into it, calls two subroutines to interleave data, then tests bits 0 and 6 of the result byte; if both are clear it sets bit 7, otherwise it clears bit 7.
- `frag_bclr_movem_rts`: Short code fragment that clears bit 7 of the memory at a0, then restores saved registers from the stack, then returns.
- `fill_memory_with_pattern`: Fills a memory block pointed to by a structure field with 80 words of 43690, followed by a sync word 17545 and a longword a fixed address, then fills 6156 more words of 43690 in a second loop.
- `store_values_and_wait`: Writes several values into a structure, copies a longword from one location to another, and then calls a routine that waits for a bit to be set.
- `interleave_bits_from_source`: Iterates through a source table to perform bitwise manipulations and stores the results into a destination buffer.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `frag_bsr_btst_bne_rts`: Short code fragment that calls another routine, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies a fixed memory address to d7 (2 times in a row), then tests bit 4 of d7, then branches if the last result was zero, then copies the top of the stack to d7, then returns.
- `fill_buffer_and_wait_for_sync`: Fills a buffer with 80 words of 43690 plus a sync word, enables DMA via custom chip registers, then loops up to 5 times calling two subroutines and checking for the longword a fixed address; if not found after all attempts it writes an error code to a structure field.
- `frag_cmp_bne_rts`: Short code fragment that compares d0 with the memory at an offset from a5, then branches if the last result was not zero, then returns.
- `frag_bgt_bset_bsr_bclr_subq_bra`: Short code fragment that branches if the comparison was greater, then sets bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then subtracts 1 from the memory at an offset from a5, then jumps to another point in the code.
- `frag_bclr_bsr_bset_addq_bra`: Short code fragment that clears bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_move_moveq_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 5 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_bsr_btst_beq_bset_bclr_bra`: Short code fragment that calls another routine, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_clr_rts`: Short code fragment that clears the memory at an offset from a5, then returns.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `rearrange_bits_in_buffer`: Takes pairs of 16-bit words from a source buffer in a0, interleaves their bits by shifting the first word left and masking with 21845 and 43690 masks, then stores the combined result into a destination buffer in a1 for a count derived from d7.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 16 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 99 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_register_change`: Repeats a bounded number of times a spin that waits for a byte in a structure pointed to by an address register to change, using the input word as the repetition count.
- `decode_compressed_bitstream`: Reads bits from a compressed bitstream using variable-length Huffman codes decoded via two lookup tables, then either copies literal bytes backward or performs LZ-style length-distance back-references into the output buffer pointed to by a1.
- `frag_moveq_jsr_rts`: Short code fragment that loads 0 into d1, then calls another routine, then returns.
- `call_another_routine_repeatedly`: Calls another routine six times in sequence and then returns.
- `frag_move_lea_jsr_tst_bne_rts`: Short code fragment that copies 0 to d2, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then returns.
- `retry_call_then_set_globals`: Calls another routine with two chip-memory pointers in a0 and a1, retrying until it returns zero.
- `poll_until_zero_then_calls`: Calls a routine repeatedly until it returns zero, then calls another routine and four more routines before returning.
- `load_data_with_polling`: Loads zero into d2, sets up two address pointers to fixed memory locations, calls a routine that polls until zero then performs additional operations, tests the result and branches if nonzero, otherwise loads different addresses and calls another routine before returning.
- `load_data_variant_two`: Identical structure to the previous routine but uses a different source address offset for the first pointer setup; loads zero into d2, polls via a called routine until it returns zero, then conditionally branches or calls a second routine with updated pointers.
- `load_data_variant_three`: Same pattern as the prior two variants with yet another distinct source address; initializes d2 to zero, sets up pointer pairs, calls a polling routine, tests and branches on nonzero result, otherwise calls a final routine with adjusted addresses before returning.
- `poll_and_call_with_nops`: Loads zero into d2, sets up two fixed memory addresses in a0 and a1, calls a polling routine, tests the result and loops back if nonzero; on success calls another routine then a third, followed by eight nop instructions before returning.
- `wait_and_call_in_loops`: Sets a global counter to 63, then for each count waits until a hardware register reads minus one, calls a subroutine 32 times using a nested loop, decrements the counter and repeats until it reaches minus one before returning.
- `count_up_waiting_and_calling`: Sets a counter to zero and counts up to 64, and each pass waits until a global variable reads minus one, then calls a subroutine 32 times.
- `wait_for_global_then_spin`: Waits until a global variable equals minus two, then spins forever in an empty loop.
- `lookup_nibbles_into_word`: Uses three fields of a source word as indices into a byte table at a computed base, combines the looked-up bytes with carries into one word, and stores it through a destination pointer.
- `initialize_blitter_and_memory`: Copies eight longwords from a fixed source into a fixed destination, clears 10000 longwords of memory, advances a counter with wrap-around, and writes a set of constants to blitter registers.
- `frag_cmpi_bne_move_lea_clr_rts`: Short code fragment that compares a fixed memory address with 144, then branches if the last result was not zero, then copies 992 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then clears a fixed memory address, then copies 33792 to a fixed memory address, then copies 33760 to a fixed memory address, then returns.
- `install_vector_and_enable_interrupts`: Stores a routine address into a global variable and then writes a constant value to another global variable.
- `handle_interrupt_request_flags`: Checks bit five of a global byte to call gated subroutines, otherwise writes bit six or bit four to the global variable while touching interrupt and custom registers.
- `perform_table_operations`: Clears a block of memory, copies a series of values from one table to another, calls another routine repeatedly, and then writes several zeroed longwords to a series of memory locations.
- `initialize_audio_channels`: Clears audio volume registers for all four channels and resets several global variables related to audio state and timing; searches through a table of bytes to find a threshold, computes an offset into a data structure, clears 30 entries in that structure, sets bit 1 of a CIA register, and stores a state value of 4.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `dispatch_audio_command_sequence`: Advances through a state machine controlled by a global variable, dispatching audio commands for four channels by writing period, length, volume, and control values to the Amiga custom audio registers AUD0 through AUD3.
- `process_audio_command_entry`: Reads a 32-bit command word from a table indexed by a counter, extracts a channel index from the high nibble of offset 2 to look up audio parameters (length, period, sample pointer) from two tables via a computed stride, and writes DMACON at a fixed address to start or stop DMA playback for one of four channels.
- `update_limit_status`: Compares a value from a pointer against a threshold and updates a byte in a structure to indicate if the value is less than that threshold.
- `dispatch_command_type_nibble`: Reads the command type from the low nibble at offset 2 of the structure in a6 and branches to one of several handlers: decrement or increment a position word at offset 16, adjust a value at offset 18 with clamping to 64, set a byte at offset 8, write a byte through pointer a4, toggle a byte at offset 5 of a4, or copy the command byte from offset 3 into output.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `store_pointer_and_delay`: Stores the long value in address register a0 into a global variable at offset 29528, executes ten NOP instructions for timing delay, then branches unconditionally to another location further in memory.
- `frag_move_ori_rts`: Short code fragment that copies a fixed memory address to a fixed memory address (4 times in a row), then copies 16 to a fixed memory address, then copies 2 to a fixed memory address, then copies 32767 to a fixed memory address, then copies 33024 to a fixed memory address, then merges 120 into a fixed memory address, then returns.
- `frag_bclr_moveq_dbra_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then loads 100 into d0, then clears bit 3 of a fixed memory address, then loops back while counting down d0, then calls another routine, then returns.
- `frag_move_dbra_btst_bne_rts`: Short code fragment that copies 3000 to d6, then loops back while counting down d6, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bclr_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_beq_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `toggle_bits_and_loop`: Initializes d2 to zero and immediately tests it, branching if equal; otherwise enters a loop that clears bit 1 then bit 0 of a hardware port register, sets bit 0, calls another routine, decrements d2 and branches back to the test.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `configure_dma_and_poll_status`: Calls a setup routine, clears bit 2 of a port register, writes specific values to DMA control and disk length registers, calls two more routines, then enters a loop that polls an interrupt request register while decrementing a counter from an address; if bit 1 is set it writes to the interrupt request register and returns.
- `frag_move_btst_beq_rts_3`: Short code fragment that copies a fixed memory address to d6 (2 times in a row), then tests bit 4 of d6, then branches if the last result was zero, then returns.
- `setup_hardware_and_interrupts`: Sets bits 7 and 3 then clears bit 3 of a port register, loads three values from global variables with bit 15 set into interrupt enable, DMA control, and audio DMA control registers respectively, then returns; dead code after the return sets d5 to 256 and clears d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_intro_tables_and_interrupts`: Fills a 127-entry longword table with an increasing sequence, finds the largest value in a byte table to derive a scale, and builds thirty records from a source table.
- `initialize_dma_and_audio`: Stores a value from a memory location into a global variable and writes several values to DMA and audio volume registers.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `initialize_coprocessor_and_dma_channels`: Loads the constant 8 into d2 and calls a data-loading routine with a table pointer in a3, then stores the resulting address from a2 into two global word variables at offsets 29084 and 29080.
- `clear_dma_memory`: Clears a 719-byte memory block starting at a fixed address, configures DMA control registers and coprocessor pointers using fixed addresses and values, then enables interrupts and DMA channels.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies 49208 to a fixed memory address, then returns.
- `frag_btst_bne_move_rte`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_movem_jsr_rte`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_btst_bne_move_rte_2`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then tests bit 4 of a fixed memory address, then branches if the last result was not zero, then copies 64 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 16 to a fixed memory address, then returns from the exception.
- `frag_move_movem_jsr_rte_2`: Short code fragment that copies 32 to a fixed memory address, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `setup_display_dma`: Writes the same value to multiple memory locations in a display-related structure, then configures DMA channels and interrupt settings for video processing using fixed addresses and values.
- `load_data_table`: Loops 40 times, reading a control byte from a table indexed by a value in d2 multiplied by 40.
- `wait_for_variable`: Polls a global variable in a loop until it equals negative one, then writes two values to a global variable.
- `frag_move`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0 (5 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_nop_jmp`: Short code fragment that pauses for one no-operation step (4 times in a row), then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `reset_global_values`: Calls another routine and then performs a series of writes to a global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decode_packed_string_table`: Reads a bit-packed table of codes and copies the matching text string into a destination buffer, decoding one packed byte at a time.
- `wait_for_disk_ready`: Loops while a global flag is not set to 1, calling another routine and then polling bit 7 of the CIAA_PRA register in a tight loop until it clears.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_adda_move_rts`: Short code fragment that loads the address of a fixed memory address into a1, then adds a fixed memory address to a1, then copies a1 to a fixed memory address, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a1, then copies a1 to a fixed memory address, then returns.
- `frag_cmpi_bne_jsr_move_lea_moveq_rts`: Short code fragment that compares a fixed memory address with 2, then branches if the last result was not zero, then calls another routine, then copies 200 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 1 into d1, then calls another routine, then returns.
- `frag_jsr_lea_moveq_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then loads 0 into d1, then calls another routine, then returns.
- `frag_movem_moveq_jsr_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then loads 0 into d1, then calls another routine, then restores saved registers from the stack, then tests d0, then branches if the last result was not zero, then copies 628 to d4, then returns.
- `initialize_and_load_data`: Checks a global variable; if not equal to 1, calls two subroutines then a third routine with d2 set to 0 and a3 loaded with an address.
- `frag_movea_bra`: Short code fragment that copies a fixed memory address to a0, then jumps to another point in the code.
- `initialize_and_load_data_alt`: Similar to the previous routine but sets d2 to 21 instead of 0 before calling the third subroutine.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_jsr_lea_rts`: Short code fragment that calls another routine (2 times in a row), then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then calls another routine (2 times in a row), then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_run_frame`: Disables interrupts, installs vertical blank and horizontal beam interrupt handlers, enables DMA and specific interrupt sources, then initializes joysticks.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `handle_vertical_blank_interrupt`: An interrupt handler that first checks bit 5 of the custom interrupt request register; if set, it acknowledges the interrupt, saves all registers, reads a global state variable, and dispatches to one of three subroutines based on whether the state is 0, 4, or another value (with an additional check on a separate flag for the zero case).
- `frag_lea_bclr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears bit 1 of the memory at a0, then copies 127 to the memory at an offset from a0, then copies 136 to the memory at an offset from a0, then copies 0 to the memory at an offset from a0, then returns.
