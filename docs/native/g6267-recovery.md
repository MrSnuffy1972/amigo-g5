# Game 6267 (horror zombies from the crypt (1991)(astral vision)[cr hz]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06267). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 82 of 82 named (0 author symbols), 82 of 82 described (24 by rule, 24 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 10 of 10 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 10240 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1071 of 1071 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 25878 |
| code | 3824 |
| data | 854516 |
| padding | 6 |
| unused | 16896 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf:bootblock | 1 | 33 | 1 |
| logged disk load from Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf boot-block load | 1 | 949 | 78 |
| logged disk load from Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf boot-block load | 1 | 89 | 3 |
| Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf bytes 16896-27136 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: custom-format (non-DOS) disk, 1725 non-empty blocks: matched against track-loaded segments
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: the boot block reads 5632 bytes from disk offset 11264 to an address (found statically); recovered as a unit
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: the boot block reads 25600 bytes from disk offset 844800 to an address (found statically); recovered as a unit
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: bytes 16896-27136 look like code no run loaded: recovered position-independently (load address unknown)
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: 3 logged loads cover 41472 bytes of the image
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: blocks 54-166 (bytes 27648-85504) outside the filesystem hold data, not code (opcode density 0.052, entropy 5.32)
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: blocks 172-584 (bytes 88064-299520) outside the filesystem hold data, not code (opcode density 0.005, entropy 5.64)
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: blocks 586-909 (bytes 300032-465920) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.78)
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: blocks 911-1154 (bytes 466432-591360) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.60)
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: blocks 1156-1205 (bytes 591872-617472) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.71)
- horror zombies from the crypt (1991)(astral vision)[cr hz]/Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf: blocks 1219-1649 (bytes 624128-844800) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.96)
- 1 never-loaded region(s), 10240 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 35328 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf:bootblock

- `load_boot_block_via_disk`: Allocates memory of 5632 bytes with clear flag using AllocMem, then issues a disk read command via DoIO to load data into the allocated buffer.

### logged disk load from Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf boot-block load

- `initialize_hardware_and_copy_code`: Sets the supervisor mode status register, disables all interrupts by writing to INTENA and INTREQ, sets up the stack pointer, disables DMA via DMACON, then copies 1000 longwords from a source table to chip RAM at address a fixed address and jumps to that location.
- `initialize_display_and_jump_to_code`: Sets up Custom chip registers including DMACON, INTENA, ADKCON, and DSKLEN, calls initialization sub-routines for display and joystick, clears 32 color registers, loads data from chip memory, calls a display routine with specific parameters, then jumps to address 2048.
- `compute_fractional_position_value`: Saves registers and stack parameters, divides a 16-bit input by 11 to obtain quotient and remainder, then loops over segments of up to 11 units calling helper routines to accumulate a scaled positional result.
- `advance_object_frame_counter`: Clamps a step value (D1 minus D0) against the remaining count at offset negative 32 of the structure in A6, stores the result at offset negative 14, and calls another routine to process it.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `update_game_state`: Processes game state updates over 4 iterations by clearing counters in the structure pointed to by a6, checking joystick input via CIAA_PRA bit 2, writing sentinel values (a fixed address and 17545) into memory at offset 1024 from a base pointer, performing conditional operations based on structure fields, and calling helper routines for blitter synchronization and disk DMA.
- `retry_disk_read_operation`: Loops up to four times checking bit 3 of CIAA_PRA for drive readiness, then configures DMA, DSKLEN, DSKPTH, ADKCON, DMACON, and INTREQ registers before calling a helper routine.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `decrement_and_compute_remaining`: Calls another routine and checks whether it succeeded, whether d1 matches a word at offset minus 18 from a6, and whether two byte values in d2 and d3 are each below 11.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_object_indexed_update`: Loads a base pointer from offset -24 of a6, adds 1024, multiplies the counter at offset -8 by 1088 and adds it to select an object entry.
- `process_object_collision_state`: Computes a hash from two structures at offsets 64 and 56 of the object in a5, compares results, then tests bit 1 of a flag byte in a4.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `set_color_register_fade`: Calculates an address in a table by multiplying d0 by 12, loads two words from offsets 4 and 8, calls a helper routine with these values, and if the result is nonzero writes specific values to the COLOR00 hardware register.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `start_copper_list`: Points the copper at a new copper list by writing its address to COP1LC and strobing COPJMP1 so it starts at once, then returns.
- `init_bitplane_and_display_window`: Writes the bitplane modulo, control, collision, data-fetch and display window registers to set up a full-screen low-resolution playfield.
- `frag_movem_lea_moveq_move_dbra_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then loads 15 into d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then restores saved registers from the stack, then calls another routine, then returns.
- `frag_lea_asl_move_bsr_rts`: Short code fragment that loads the address of a location in the code into a0, then shifts d1 left by 1, then copies d0 to an indexed entry from a0, then calls another routine, then returns.
- `increase_color_components_threshold`: Loops 16 times comparing each word in the source table against thresholds of 1792, 112, and 7.
- `decrease_color_components_threshold`: Loops 16 times checking if bits masked by 1792, 112, or 7 are nonzero in each word of a table.
- `write_color_palette_registers`: Loops 16 times reading a word from a table in memory, shifting each value left by one bit, and writing the result sequentially to the hardware color registers starting at offset 0 of the custom chip color area.
- `initialize_ciaa_joystick_registers`: Writes zero to CIAA control registers A and B, sets the interrupt control register to 127, clears DDRB, stores an address in a global variable, reads the input capture register, and writes 8 to offset 156 of the structure in a6.
- `poll_ciaa_port_buttons`: Saves all registers, loads the address of CIAA_PRA, reads the port data byte, tests bit 0 and branches if set, then tests bit 3 and branches if set.
- `frag_move_ror_eori_bset_bra`: Short code fragment that copies the memory at an offset from a0 to d0, then rotates d0 right by 1, then exclusive-ors 255 into d0, then copies d0 to the memory at a1, then sets bit 6 of the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bclr_move_movem_rte`: Short code fragment that clears bit 6 of the memory at an offset from a0, then copies the memory at a1 to the memory at an offset from a1, then copies 8 to a fixed memory address, then copies several registers to or from memory, then returns from the exception.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.
- `frag_move_lea_addi_movea_rte`: Short code fragment that copies a0 to the stack, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies the top of the stack to a0, then copies 32 to a fixed memory address, then returns from the exception.
- `copy_bytes_with_length_prefix`: Reads a signed byte from the source buffer pointed to by a0; if negative it subtracts its absolute value from a counter in d5, otherwise it uses the byte as a repeat count in a dbra loop that copies that many bytes from a0 to a1.
- `frag_move_neg_sub_dbra`: Short code fragment that copies the memory at a0 (advancing a0) to d2, then negates d1, then subtracts d1 from d5, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1.
- `frag_subq_bpl_lea_dbra_adda_rts`: Short code fragment that subtracts 1 from d5, then branches if the last result was not negative, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d4, then adds an address to a1, then loops back while counting down d3, then returns.
- `frag_lea_clr_cmpi_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then compares the memory at a0 with 50, then branches if the last result was not zero, then returns.
- `frag_moveq_move_add_dbra_rts`: Short code fragment that loads 15 into d0, then copies the memory at a0 (advancing a0) to d1, then adds d1 to d1, then copies d1 to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_words_to_color_table`: Saves registers d0 and a1, then loops 16 times copying words from the address in a0 to a table at a PC-relative location, advancing both pointers each iteration.
- `frag_lea_asl_move_bsr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then shifts d1 left by 1, then copies d0 to an indexed entry from a0, then calls another routine, then returns.
- `update_color_shifts_alternate_table`: Clears a byte flag, then loops 16 times comparing source words against thresholds 1792, 112, and 7.
- `decrement_color_values`: Decrements color component values in a table of 16 word entries based on bit masks (1792, 112, and 7), iterating through 8 rounds while clearing a global byte flag between iterations.
- `write_alternate_color_palette`: Loops 16 times reading a word from a different table location, shifting each value left by one bit, and writing the result to the hardware color registers starting at offset 0.
- `initialize_ciaa_port_with_timer`: Writes specific values to CIAA control and timer registers including 8 to CRA, 127 then 153 to ICR, and 0 to DDRB. Stores an address in a global variable, reads the input capture register, and writes 8 and 49160 to offsets 156 and 154 of the structure in a6.
- `poll_ciaa_port_alternate`: Saves all registers, loads the address of CIAA_PRA, reads the port data byte, tests bit 0 and branches if set, then tests bit 3 and branches if set.
- `frag_move_ror_eori_bset_bra_2`: Short code fragment that copies the memory at an offset from a0 to d0, then rotates d0 right by 1, then exclusive-ors 255 into d0, then copies d0 to the memory at a1, then sets bit 6 of the memory at an offset from a0, then copies 1 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_bclr_move_movem_rte_2`: Short code fragment that clears bit 6 of the memory at an offset from a0, then copies the memory at a1 to the memory at an offset from a1, then copies 8 to a fixed memory address, then copies several registers to or from memory, then returns from the exception.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then returns.

### logged disk load from Horror Zombies from the Crypt (1991)(Astral Vision)[cr HZ].adf boot-block load

- `decompress_packed_data_buffer`: Reads a packed bitstream from memory and decodes it into a destination buffer at address 40000 using variable-length codes.
- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.
