# Game 4816 (Primal Rage (1995)(Time Warner)[cr TRSI]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04816). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (3610944 top-level bytes in 76 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 16 raw-word lines |
| Functions named and described | pass, 135 of 135 named (0 author symbols), 135 of 135 described (53 by rule, 45 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 108 of 108 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2537 of 2537 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 23713 |
| code | 8368 |
| data | 3230412 |
| padding | 1827 |
| unused | 346624 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf:bootblock | 1 | 41 | 1 |
| logged disk load from Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf boot-block load | 1 | 222 | 7 |
| logged disk load from Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf boot-block load | 1 | 347 | 28 |
| logged disk load from Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf boot-block load | 1 | 891 | 59 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1035 | 39 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf: custom-format (non-DOS) disk, 1750 non-empty blocks: matched against track-loaded segments
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 2 of 4)[cr TRSI].adf: custom-format (non-DOS) disk, 1521 non-empty blocks: matched against track-loaded segments
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 3 of 4)[cr TRSI].adf: custom-format (non-DOS) disk, 1716 non-empty blocks: matched against track-loaded segments
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 4 of 4)[cr TRSI].adf: custom-format (non-DOS) disk, 1367 non-empty blocks: matched against track-loaded segments
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf: the boot block reads 21504 bytes from disk offset 879616 to an address (found statically); recovered as a unit
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf: the boot block reads 2048 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 107 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf: 3 logged loads cover 28160 bytes of the image
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf: blocks 22-1717 (bytes 11264-879616) hold 32 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 99% of the bytes
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 2 of 4)[cr TRSI].adf: blocks 22-1496 (bytes 11264-766464) hold 16 packed streams (C: Compact, RNC1: Rob Northen RNC1 Compressor) found by scanning, 95% of the bytes
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 2 of 4)[cr TRSI].adf: blocks 1540-1541 (bytes 788480-789504) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.00)
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 2 of 4)[cr TRSI].adf: blocks 1548-1549 (bytes 792576-793600) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.43)
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 2 of 4)[cr TRSI].adf: blocks 1552-1553 (bytes 794624-795648) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.00)
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 3 of 4)[cr TRSI].adf: blocks 22-1737 (bytes 11264-889856) hold 11 packed streams (RNC1: Rob Northen RNC1 Compressor) found by scanning, 99% of the bytes
- Primal Rage (1995)(Time Warner)[cr TRSI]/Primal Rage (1995)(Time Warner)(Disk 4 of 4)[cr TRSI].adf: blocks 22-1388 (bytes 11264-711168) hold 11 packed streams (C: Compact, RNC1: Rob Northen RNC1 Compressor) found by scanning, 99% of the bytes
- 1 packed track region(s), 20480 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf:bootblock

- `initialize_boot_block`: Sets up I/O request structures with command and data values, calls DoIO twice to perform disk reads, then allocates memory of 4608 bytes.

### logged disk load from Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf boot-block load

- `check_magic_identifier_and_return`: Compares a global variable against the value a fixed address (the text 'CrM2'), and if it matches calls another routine.
- `decompress_bitpacked_data_block`: Copies a compressed block from a source buffer into a destination using longword transfers in a loop, then calls several sub-routines to fill lookup tables at offsets 1182 and 1214 of the structure in a6.
- `shift_bit_stream`: Shifts bits from a register and updates a value using a bitmask or a value from a table.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `fill_two_tables`: The routine calls another routine to obtain a count, then fills a short table with that many values returned by the same routine, accumulating the values.
- `deinterleave_bitpacked_words`: Loops 15 times reading 16-bit words from a source table pointed to by a3 and writing deinterleaved results into a buffer at a4.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### logged disk load from Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf boot-block load

- `frag_movem_cmpi_beq_bne_moveq_bra`: Short code fragment that saves registers on the stack, then compares d3 with 32768, then branches if the last result was zero, then compares d3 with 3, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `store_bitmap_scroll_parameters`: Stores the value in a1 into a global variable pointed to by a PC-relative address and sets a status byte at offset 6 of that structure to 255.
- `frag_move_pea_jmp`: Short code fragment that copies the memory at an offset from a4 to d1, then copies 20153 to a fixed memory address, then pushes the address of a location in the code onto the stack, then copies the top of the stack to a fixed memory address, then copies 2 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_bclr_cmpi_beq_bne_move_rts`: Short code fragment that clears bit 3 of a fixed memory address, then compares d0 with 783, then branches if the last result was zero, then compares d0 with 1039, then branches if the last result was not zero, then copies 543 to d0, then returns.
- `read_joystick_direction`: Writes 127 to CIAB PRB to select all joystick directions, then loops 9 times clearing individual direction bits while testing CIAA PRA bit 5 for fire.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_lea_move_addq_st_bclr`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then copies a location in the code to d0, then adds 3 to d0, then sets the memory at a0 to all ones, then clears bit d0 of the memory at a0, then sets the memory at a0 to all ones.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_bra`: Short code fragment that copies 2880 to the stack, then jumps to another point in the code.
- `initialize_timer`: Writes specific values to CIA registers to configure a timer, waits for a bit to be set in a global variable, then clears that bit before returning.
- `frag_moveq_bset_btst_beq_bclr_bsr_bra`: Short code fragment that loads 0 into d0, then sets bit 1 of the memory at a0, then tests bit 4 of the memory at an offset from a0, then branches if the last result was zero, then clears bit d0 of the memory at a0, then sets bit d0 of the memory at a0, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_direction_indicator`: Checks a global byte at a PC-relative address; if it equals 255, clears it and calls another routine.
- `frag_bclr_neg_bra`: Short code fragment that clears bit 1 of the memory at a0, then negates d1, then jumps to another point in the code.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a0, then jumps to another point in the code.
- `frag_bclr_bset_bsr_dbra_lea_st_movem_rt`: Short code fragment that clears bit d0 of the memory at a0, then sets bit d0 of the memory at a0, then calls another routine, then loops back while counting down d1, then loads the address of a location in the code into a0, then sets the memory at a0 to all ones, then restores saved registers from the stack, then returns.
- `poll_ciaa_fire_buttons`: Saves registers, loads a pointer from a global variable and points to the CIA-A peripheral data register, then checks bit 5 of the custom chip flag byte at base address an address.
- `configure_device_and_poll_status`: Writes several 16-bit configuration values through the pointer in a1 at offsets 0, 90, 114, 120, and 122, stores a0 into the word at offset -4 of a1, clears the word at a0, then calls another routine with 247 in d0.
- `frag_moveq_move_movem_rts`: Short code fragment that loads 0 into d0, then copies 16384 to the memory at a1, then restores saved registers from the stack, then returns.
- `verify_and_copy_data_blocks`: Scans a data table for a specific 16-bit marker, extracts an index to build a bitmask, and verifies a checksum derived from interleaved 32-bit values masked with a fixed address.
- `frag_moveq_bra`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `verify_and_store_direction_index`: Compares a byte argument in d2 against a global byte; if they differ it calls a verification routine, then loops up to 4 times calling another routine that returns a status, exiting early on a negative result.
- `frag_dbra_movem_rts`: Short code fragment that loops back while counting down d3, then restores saved registers from the stack, then returns.
- `scroll_display_bitmap_rows`: Optionally stores a mode value masked to 2 bits into a global word, calls a verification routine that may return negative to abort, divides a pixel offset by 5632 to compute a row index, calls another routine to resolve a source address, then copies rows of word data from a bitmap buffer at offset 7168 into a destination using a loop counted by half the remaining byte count.
- `frag_move_dbra_tst_ble_moveq_addq_bra`: Short code fragment that copies the memory at a2 (advancing a2) to the memory at a0 (advancing a0), then loops back while counting down d3, then tests d4, then branches if the comparison was less or equal, then loads 0 into d1, then adds 1 to d2, then copies 5632 to d3, then jumps to another point in the code.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `frag_ble_moveq_addq_move_bra`: Short code fragment that branches if the comparison was less or equal, then loads 0 into d1, then adds 1 to d2, then copies 5632 to d3, then jumps to another point in the code.
- `frag_bsr_movem_rts_2`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.

### logged disk load from Primal Rage (1995)(Time Warner)(Disk 1 of 4)[cr TRSI].adf boot-block load

- `initialize_boot_and_copy_code`: Calls an initialization routine that clears chip memory and sets up display registers; if it returns zero, a global flag is set to 70.
- `initialize_video_and_check_disk`: Clears 16128 bytes of chip memory at a fixed address, initializes custom registers for display and interrupts, calls a disk check routine, and branches based on the returned value to either load data or retry.
- `verify_diskok_checksum`: Prints a status message, then loops reading 12-byte records from chip memory at offset 1024 into fast memory at offset an address via a disk read routine, accumulating a checksum across all sectors up to an end offset of 1920.
- `print_disk_error_message`: Restores registers from the stack, prints three formatted strings (including one containing "ERROR" and "TRACK") via a string-printing helper, converts a saved value by dividing it by 10 using an unsigned division and prints the quotient as a number, then branches to a common exit path.
- `frag_lea_cmpi_blt_tst_bne_move_bra`: Short code fragment that loads the address of a location in the code into a0, then compares the memory at a0 (advancing a0) with 2, then branches if the comparison was less, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies 1608 to d0, then loads the address of a location in the code into a0, then jumps to another point in the code.
- `load_and_decompress_boot_data`: Calls a disk-read routine up to three times in a retry loop, computing chip-memory destination size from a value at offset 10 of a global structure and resetting an allocation counter if it exceeds a threshold.
- `decompress_and_jump_to_code`: Calls a decompression routine, then copies 255 longwords from a source address into chip RAM at offset 32858.
- `retry_disk_read_operation`: Loops up to three times, each iteration setting d0 to 0, d1 to 24, d2 to 1, d3 to 0, and d4 to 0, then loading two fixed addresses into a0 and a1 before calling another routine.
- `frag_lea_move_lsr_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to d1, then copies d1 to the memory at an offset from a0, then shifts d1 right by 8, then copies d1 to the memory at an offset from a0, then returns.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `check_input_status`: The routine reads a global variable to determine the state of specific bits, returning a byte that combines the results of these checks.
- `wait_dma_and_halt`: Polls a status value until a condition is met, writes constants to a global variable, calls a routine, and then enters an infinite loop.
- `frag_clr_lea_moveq_move_dbra_rts`: Short code fragment that clears d0, then loads the address of a fixed memory address into a6, then loads 31 into d1, then copies d0 to the memory at a6 (advancing a6), then loops back while counting down d1, then returns.
- `request_memory_block`: Requests a memory block through the memory allocation library stub and returns that stub's result unchanged.
- `frag_moveq_move_bsr_andi_rts`: Short code fragment that loads 0 into d1, then copies 12288 to d0, then calls call_alloc_mem, then masks d0 with an address, then copies d0 to the stack, then copies an address to d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `fill_screen_with_rle_data`: Calls a decompression routine to prepare source data, then run-length-decodes bytes from a table into chip RAM at address a fixed address.
- `fill_buffer_from_pattern`: Reads bytes from a source at a0 and fills them into a destination buffer at a1 using a run-length scheme.
- `increment_counter_set_constant`: Increments a global counter and sets another global variable to a fixed constant value.
- `infinite_loop_halt`: Contains only an endless loop with no data or hardware operations, so once entered it never returns.
- `generate_display_register_table`: Writes a sequence of hardware register values to chip memory at address a fixed address in a loop of outer iterations controlled by a byte counter starting at 133 up to 170.
- `frag_move_dbra_rts`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `parse_hex_digit_from_string`: Reads a byte from the buffer in a0, subtracts 48 to convert an ASCII character, and if the result is greater than 9 subtracts 7 more to handle letters A through F. It then branches into another routine at offset 1270 to process the resulting nibble value, using a base address loaded from chip memory offset a fixed address.
- `copy_memory_blocks`: If d0 is non-negative, adds it to a base address of a fixed address to form a source pointer, then copies 6 blocks of one byte each from that source to the destination at a1, advancing both pointers by 40 bytes per block.
- `frag_lsl_moveq_rol_movem_andi_bsr_dbra`: Short code fragment that shifts d0 left by 8, then loads 5 into d1, then rotates d0 left by 4, then saves registers on the stack, then masks d0 with 15, then calls another routine, then restores saved registers from the stack, then loops back while counting down d1, then jumps to another point in the code.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `store_transfer_request_and_copy_data`: Stores transfer parameters (a mode flag derived from bit 1 of d0, a start offset from d1, a length from d2, and source/destination pointers from a0/a1) into a structure pointed to by a6 at negative offsets.
- `calculate_offset_value`: Calls another routine, then calculates a value by shifting, multiplying, and adding several words from a structure in a6, stores the result in the stack, and returns.
- `clear_disk_buffers_and_retry`: Loops up to three times, each iteration loading a word from offset -12 of the structure in a6 into d0 and calling another routine, then testing bit 2 of the CIAA Parallel Register.
- `configure_disk_controller_registers`: Writes a sequence of values to the floppy disk controller: adjusts the control word, stores a buffer address in the disk pointer register, and writes the disk sync word and length registers.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 2500 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `frag_moveq_move_tst_rts`: Short code fragment that loads 0 into d0, then copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `decrypt_and_verify_disk_sectors`: Loops up to 12 times reading encrypted data through a pointer in a5, checking for a magic value at the current position and writing 1536 to ADKCON and 0 to DSKSYNC on retry.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `frag_move_bsr_beq_tst_rts`: Short code fragment that copies 3000 to d0, then calls another routine (2 times in a row), then branches if the last result was zero, then tests the memory at an offset from a5, then branches if the last result was zero, then returns.
- `compute_checksum`: XORs together 256 consecutive 32-bit longwords read from the buffer at a0, then masks the result with a fixed address to keep only even bits.
- `combine_and_encrypt`: Loops 128 times combining pairs of 32-bit values from two source regions offset by 512 bytes.
- `update_disk_drive_step`: Reads a signed word from a table indexed by a value at offset -34 of the structure in a6, calls another routine to update it if negative, then shifts it right by one and calls a third routine with the result and a sign-derived direction flag.
- `frag_moveq_btst_beq_move_bsr_dbra_rts`: Short code fragment that loads 85 into d1, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then copies d1 to the stack, then loads 1 into d0, then loads 255 into d1, then calls another routine, then copies the top of the stack to d1, then loops back while counting down d1, then returns.
- `clear_cia_register_bit`: Calculates an address based on a value from a6 and a word from a global variable, clears the longword at that address, and writes a byte to a CIA register.
- `compute_cia_drive_control_mask`: Builds a control byte from the current global value by clearing one bit selected by an index, additionally clearing a second bit when a per-index table flag is set, and returns it.
- `pulse_drive_control_bits`: Repeats a count-controlled sequence: each step reads a control byte from a helper, optionally clears a bit based on a sign flag, forces the low bit set in the drive control port, and calls a helper.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_add`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then loads 100 into d0, then adds d0 to d0.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `decompress_rnc_compressed_block`: Saves all registers, checks for an RNC1 magic signature via a helper routine, then reads three offset values from the compressed header to locate source and destination buffers.
- `decompress_lz_data_block`: Saves registers d0 through d7 onto the stack, then decompresses data by reading 2-byte length/offset tokens from a source buffer pointed to by a3 and copying matching bytes into a destination buffer.
- `decode_compressed_byte_stream`: Calls another routine twice to obtain counts from tables at offsets 128 and 256 of the structure in a2, then copies bytes from a source pointed to by a1 into the output buffer at a5 in a loop.
- `return_stack_values`: Returns two values stored on the stack.
- `parse_bit_table`: Scans a table of words for a matching condition, then calculates a bit mask based on byte values and register contents.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `encode_bit_sequence`: Calls a helper routine repeatedly to build a stack buffer of bytes, then iterates over them comparing each against a counter from 1 to 10.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `handle_ciaa_disk_interrupt`: Reads the CIAA peripheral control register and tests bits 0 and 3 to branch.
- `handle_vbl_input_dma`: On the vertical blank interrupt (bit 4 of INTREQR), increments a global frame counter, polls it every 32 frames to call another routine, and acknowledges the interrupt.
- `frag_move_rte`: Short code fragment that copies 7 to a fixed memory address, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 1920 to a fixed memory address, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 6144 to a fixed memory address, then returns from the exception.
- `frag_move_rte_4`: Short code fragment that copies 8192 to a fixed memory address, then returns from the exception.
- `frag_bclr_tst_rts`: Short code fragment that clears bit 2 of a fixed memory address, then clears bit 6 of a fixed memory address, then tests a fixed memory address, then returns.
- `frag_bsr_bne_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_bsr_move_rts`: Short code fragment that compares a fixed memory address with 254, then branches if the last result was zero, then calls another routine (5 times in a row), then copies 15 to a fixed memory address, then returns.
- `frag_bsr_move_rts`: Short code fragment that calls another routine (4 times in a row), then copies 3 to a fixed memory address, then returns.
- `frag_bsr_beq_move_lsl_ori_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then copies a fixed memory address to d0, then shifts d0 left by 8, then merges 3 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_beq_move_lsl_ori_rts_2`: Short code fragment that calls another routine, then branches if the last result was zero, then copies a fixed memory address to d0, then shifts d0 left by 8, then merges 2 into d0, then copies d0 to a fixed memory address, then returns.
- `frag_bsr_tst_bne_clr_rts`: Short code fragment that calls frag_bsr_beq_move_lsl_ori_rts_2, then tests a fixed memory address, then branches if the last result was not zero, then clears a fixed memory address, then returns.
- `frag_bsr_bset_rts`: Short code fragment that calls another routine, then sets bit 2 of a fixed memory address, then returns.
- `load_entity_data_and_toggle_flag`: Calls a helper routine, saves registers, looks up an entry in a table at offset 4618 using the input value doubled as an index, then selects one of two data pointers based on bit 0 of a global flag at offset 6540.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code (2 times in a row).
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_movem_cmpi_bne_lea_move_rts`: Short code fragment that saves registers on the stack, then compares d1 with 3, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies d0 to an indexed entry from a0, then restores saved registers from the stack, then returns.
- `update_sprite_and_audio_parameters`: Updates a structure with new coordinate and velocity data, modifies hardware registers for audio and DMA, and calculates new positions for a set of objects using a table-based lookup.
- `update_sprite_audio_channels`: Iterates over four sprite entries indexed by a counter, computing interpolated positions from keyframe tables using multiplication and division, writing X/Y coordinates into a descending chip-memory structure at offsets 0 through 14, and enabling DMA via DMACON with bit 15 set.
- `frag_movem_lea_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies 1 to a fixed memory address, then loads the address of a location in the code into a0, then copies 255 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies 2 to a fixed memory address, then loads the address of a location in the code into a0, then copies 255 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_rts_3`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies 4 to a fixed memory address, then loads the address of a location in the code into a0, then copies 255 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_move_rts_4`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies 8 to a fixed memory address, then loads the address of a location in the code into a0, then copies 255 to the memory at a0, then restores saved registers from the stack, then returns.
- `frag_movem_lea_lsl_adda_move_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a0, then shifts d1 left by 4, then adds d1 to a0, then copies d0 to the memory at a0, then restores saved registers from the stack, then returns.
- `write_audio_period_register`: Computes an address from the base of the audio registers plus d1 shifted left by 4, then stores a 16-bit value from d0 into that address and returns.
- `reset_dma_and_copy_sprite_table`: Enables DMA via the DMACON register, then if a global word is nonzero clears it and copies 64 longwords from a source table to a destination pointer loaded from a global address.
- `process_four_sprite_channel_entries`: Returns immediately if reached as a stub, otherwise saves registers, calls another routine, then loads a table address via PC-relative lea.
- `update_four_audio_channel_params`: Updates audio channel parameters for four consecutive channels by calling an update routine for each channel whose status byte (at offsets 0 through 3 from a base pointer) is not equal to -1, starting with a call to the sprite and audio channel updater.
- `frag_lea_tst_beq_bsr_movem_rts`: Short code fragment that loads the address of a location in the code into a5, then tests the memory at a5, then branches if the last result was zero, then calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then loads the address of a location in the code into a5, then copies several registers to or from memory, then returns.
- `update_sound_channel_mixer`: Increments a global frame counter and, on overflow, iterates through four sound channel structures starting at 25958 to update their playback state.
- `process_animation_frame_data`: Decrements a countdown at offset 18 of a structure in a3 and returns if nonzero.
- `handle_vblank_interrupt_event`: Checks a global flag and if nonzero clears it, writes a stored word to an offset in a global pointer, enables interrupts via the INTENA register, reads VHPOSR for the current beam position, computes a combined vertical/horizontal value with bit 15 set, stores it into a global variable masked with another global, then enters an infinite loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_9`: Short code fragment that jumps to another point in the code.
