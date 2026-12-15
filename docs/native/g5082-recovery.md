# Game 5082 (Xenophobe (1989)(MicroStyle)[cr Defjam - CCS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05082). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1810832 top-level bytes in 6 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 7 of 7 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 79 of 79 named (0 author symbols), 79 of 79 described (26 by rule, 40 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 980 of 980 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1572 of 1572 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 22346 |
| code | 5720 |
| data | 1337890 |
| padding | 972 |
| unused | 443904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf:bootblock | 1 | 17 | 2 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load | 1 | 163 | 3 |
| logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load | 1 | 186 | 17 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 642 | 27 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 327 | 14 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 224 | 15 |

## Cases handled

- Xenophobe (1989)(MicroStyle)[cr Defjam - CCS]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: custom-format (non-DOS) disk, 905 non-empty blocks: matched against track-loaded segments
- xenophobe (1989)(microstyle)[2247](disk 2 of 2)/Xenophobe (1989)(MicroStyle)[2247](Disk 2 of 2).adf: custom-format (non-DOS) disk, 1740 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 464 of the 827 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- Xenophobe (1989)(MicroStyle)[cr Defjam - CCS]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: the boot block reads 16384 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr Defjam - CCS]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: the boot block reads 4096 bytes from disk offset 17408 to an address (found statically); recovered as a unit
- prefix run f150 ignored: it logged 120931 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120931 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-rs-m1500): 413 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 280 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 13 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 93 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Xenophobe (1989)(MicroStyle)[cr Defjam - CCS]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: 2 logged loads cover 20480 bytes of the image
- Xenophobe (1989)(MicroStyle)[cr Defjam - CCS]/Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf: blocks 880-1748 (bytes 450560-895488) outside the filesystem hold data, not code (opcode density 0.026, entropy 5.99)
- xenophobe (1989)(microstyle)[2247](disk 2 of 2)/Xenophobe (1989)(MicroStyle)[2247](Disk 2 of 2).adf: blocks 2-3 (bytes 1024-2048) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.72)
- 1 packed track region(s), 889856 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf:bootblock

- `bootblock_load_and_decompress`: Calls a helper routine, then issues two disk read operations via exec.DoIO: first loading 1024 bytes from sector 4352 into memory at address 98304, then loading 4096 bytes from sector 17408 into the same buffer.
- `frag_move_movea_rts`: Short code fragment that copies 33536 to a fixed memory address, then copies a fixed memory address to a6, then returns.

### logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load

- `decode_compressed_disk_data_2`: Decodes compressed disk data by reading bytes from a source buffer pointed to by a1, using bit-by-bit Huffman-style decoding with variable-length codes (branches on 1-bit and 2-bit prefixes selecting literal/offset lengths of 1, 2, 4, 6, 8, or extended multi-byte offsets).
- `extract_byte_and_store_word`: Pops a longword from the stack into d0, extracts its low byte into d7, stores that word at the address in a5, sets the extend flag via CCR rotate, rotates d0 right by one bit, and returns.
- `decode_compressed_disk_data`: Reads bytes from a source buffer pointed to by a1.

### logged disk load from Xenophobe (1989)(MicroStyle)(Disk 1 of 2)[cr Defjam - CCS].adf boot-block load

- `reset_custom_and_copy_boot_code`: Disables DMA, interrupts, and disk by writing 32767 to DMACON, INTENA, INTREQ, and ADKCON, then sets CIA PRB to 135.
- `initialize_and_jump_to_loader`: Raises the interrupt priority level to 7, sets the stack pointer to a fixed chip RAM address, then copies 645 bytes from a local table into low memory starting at offset 256.
- `decompress_run_length_data`: Reads bytes from the source buffer in a1, and when it encounters a byte equal to 9, reads a count and a fill value then writes that value repeatedly into the destination at chip memory a fixed address.
- `frag_adda_cmpa_bgt_movea_bra`: Short code fragment that adds 1324 to a0, then compares a1 with a4, then branches if the comparison was greater, then copies a1 to a0, then adds a location in the code to a0, then jumps to another point in the code.
- `decode_compressed_data_stream`: Decodes a compressed data stream by copying literal bytes from a source pointer into a destination buffer, then repeatedly reads bit flags via a bit-reading subroutine to distinguish between literal tokens and back-reference matches.
- `frag_moveq_bsr_tst_beq_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 10 to d2, then jumps to another point in the code.
- `frag_moveq_bsr_tst_beq_addi_bra_2`: Short code fragment that loads 12 into d1, then calls another routine, then tests d2, then branches if the last result was zero, then adds 265 to d2, then jumps to another point in the code.
- `decode_compressed_data_block`: Loads 15 into d1 as a bit count, calls another routine to process bits, then adds a constant to d2 and subtracts 1 from it.
- `frag_lsr_bne_bsr_bcs_moveq_bra`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 0 into d5, then loads 3 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_2`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 72 into d5, then loads 6 into d1, then jumps to another point in the code.
- `decode_arithmetic_compressed_stream`: Decodes a compressed data stream by reading bit flags from a bit buffer, selecting match lengths (1, 2, 3, 4, 6, or 7 bytes) and offsets via conditional branches on the flag value, then copying matched bytes backward from the output buffer.
- `frag_move_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then copies d0 to d7, then copies d7 to the memory at a5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `frag_moveq_bsr_add_bra`: Short code fragment that loads 4 into d3, then loads 1 into d1, then calls another routine, then adds d2 to d3, then loads 10 into d1, then jumps to another point in the code.
- `frag_subq_moveq_lsr_bne_bsr_roxl_dbra_r`: Short code fragment that subtracts 1 from d1, then loads 0 into d2, then shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then rotates d2 left through the extend flag by 1, then loops back while counting down d1, then returns.
- `frag_moveq_bsr_move_addi_bra`: Short code fragment that loads 8 into d1, then calls another routine, then copies d2 to d3, then adds 14 to d3, then loads 11 into d1, then jumps to another point in the code.
- `frag_lsr_bne_bsr_bcs_moveq_bra_3`: Short code fragment that shifts d0 right by 1, then branches if the last result was not zero, then calls another routine, then branches if the carry flag is set, then loads 2 into d3, then loads 9 into d1, then jumps to another point in the code.
- `frag_moveq_bsr_move_dbra_cmpa_blt_bra`: Short code fragment that loads 1 into d3, then loads 11 into d1, then calls another routine, then copies an indexed entry from a2 to the memory just below a2 (moving a2 down), then loops back while counting down d3, then compares a1 with a2, then branches if the comparison was less, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `open_timer_resource_and_configure_cia`: Tests a global flag byte and if negative returns immediately; otherwise sets CIA timer low to zero and high to 48, opens a resource via exec.OpenResource using a name string at a fixed address, calls the resource's open method with a data structure, and on success writes to two CIA registers (setting interrupt control to 129 and control register A to 1) before returning 1.
- `call_dma_setup_and_open_library`: Calls another routine via bsr to set up DMA channels.
- `decrement_counter_reload_and_process`: Tests a global flag byte and if zero decrements a countdown byte at an adjacent global address, reloading it from another global when it reaches zero, then calls two subroutines four times each on four consecutive structures spaced 188 bytes apart before returning 1 in d0; otherwise it returns immediately.
- `process_command_byte_stream`: Checks a flag at offset 1 of the structure in a0 and returns if set.
- `check_flag_and_set_dma_stop`: Tests a word at offset 4 of the structure in a0 and branches away if non-zero.
- `copy_pointer_and_extract_four_bytes`: Copies a pointer from the list in a1 to offset 104 of the structure in a0, then extracts four bytes at offsets 14 through 17 of a sub-structure pointed to by offset 12 of that pointer and stores each as a word into four specific memory locations spaced 188 bytes apart.
- `frag_move_rts`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then returns.
- `frag_move_clr_rts_2`: Short code fragment that copies an address to the memory at an offset from a0, then clears the memory at an offset from a0, then returns.
- `frag_move_rts_2`: Short code fragment that copies the memory at a1 (advancing a1) to the memory at an offset from a0, then returns.
- `update_indexed_pointer_table_entry`: Reads a word index from offset 4 of the structure in a0, stores the pointer from a1 into a table at offset 6 plus that index, then increments the stored value by 4.
- `frag_move_clr_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then copies a1 to an indexed entry from a0, then copies d0 to an indexed entry from a0, then clears the memory at an offset from a0, then returns.
- `frag_move_subq_beq_movea_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then subtracts 1 from an indexed entry from a0, then branches if the last result was zero, then copies an indexed entry from a0 to a1, then returns.
- `frag_tst_bne_move_movea_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to d1, then copies an indexed entry from a0 to a1, then returns.
- `frag_move_rts_3`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `frag_move_rts_4`: Short code fragment that copies d0 to the memory at an offset from a0, then returns.
- `frag_tst_beq_subq_move_movea_rts`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was zero, then subtracts 4 from the memory at an offset from a0, then copies the memory at an offset from a0 to d1, then copies an indexed entry from a0 to a1, then returns.
- `set_four_bytes_to_ff_clear_one`: Sets the byte at offset 173 to 255 in each of four memory structures located at fixed addresses, then clears the byte at offset 173 of the structure pointed to by a0.
- `update_scroll_offset_and_blitter`: Processes an animation state machine using a byte at offset 0 of the structure in a0, cycling through states with a countdown at offset 156 and restoring DMACON from offset 124 on transitions.
- `frag_move_bsr_clr_moveq`: Short code fragment that copies 255 to a fixed memory address, then calls another routine, then clears d0, then calls another routine, then loads 1 into d0, then calls another routine, then loads 2 into d0, then calls another routine, then loads 3 into d0.
- `initialize_bltddat_structure`: Computes a bitmask by shifting 1 left by d0 bits and selects one of four pointers from a table at a fixed address using the low 2 bits of d0.
- `initialize_four_dma_data_structures`: Calls two sub-routines to set up hardware state, then conditionally writes a value to the CIA timer register and a byte to a fixed address.
- `enable_dma_channels_and_call_subroutine`: Writes the value 15 to DMACON at custom chip base plus 150 to enable specific DMA channels.
- `frag_lea_move_clr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies an address to an indexed entry from a0, then copies 2 to an indexed entry from a0, then clears an indexed entry from a0 (2 times in a row), then returns.
- `loop_process_four_structures_count_times`: Stores the value from d0 into a global counter and if nonzero enters a loop that calls one subroutine four times on four consecutive structures spaced 188 bytes apart, then decrements the counter and repeats until it reaches zero.
- `frag_bsr_beq_lea_clr_moveq_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then loads the address of a fixed memory address into a1, then calls another routine, then clears a fixed memory address, then loads 1 into d0, then returns.
- `frag_move_bsr_rts`: Short code fragment that copies 255 to a fixed memory address, then calls another routine, then returns.
- `frag_andi_move_ori_not_moveq_movea`: Short code fragment that masks d0 with 2, then copies the memory at a0 (advancing a0) to the memory at a0 (advancing a0), then merges 60 into d2 (2 times in a row), then inverts an indexed entry from a5, then loads 101 into d1, then copies the memory at a0 to a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_buffers_and_run_frame_loop`: Clears two chip memory regions of 98304 bytes each, installs a coprocessor list, then enters a vertical-blank-synchronized loop that waits for specific beam positions before calling sub-routines to update game state, decrement a frame counter (reloading it with four when exhausted), and advance through a table of ten-word entries.
- `adjust_counters_and_set_minimum`: Checks a global byte flag; if zero it adds 273 to the word at offset 2 of a structure and subtracts 273 from the word at offset 6, otherwise it does the reverse.
- `frag_bsr_rts`: Short code fragment that calls another routine (3 times in a row), then returns.
- `swap_data_and_invert_flag`: Copies a long from a global variable into a pointer location, then inverts a byte in a global variable.
- `clear_sixty_four_byte_triples`: Loops 64 times reading a word from a table pointed to by a global pointer, then uses each value as an offset from a base address in another global variable to clear three bytes spaced 32768 apart (at offsets 0, 32768, and a fixed address from the base).
- `process_table_entries`: Loops 63 times to update a table of three-word entries, where each iteration reads coordinates from the table, adds global offsets loaded from fixed addresses, calls another routine to transform the values, applies masking and wrapping arithmetic on the results, and writes the modified words back into the table.
- `draw_scaled_pixel_data`: Scales two coordinate values in d0 and d1 by a multiplier fetched from a table indexed by d2, adds offsets 192 and 128 respectively, and checks that both results are non-negative and within bounds (less than 384 wide and 256 tall).
- `increment_clamped_values`: Decrements a global word counter; when it reaches zero the counter is reloaded from another global word.
- `frag_movem_rts`: Short code fragment that copies several registers to or from memory, then returns.
- `clear_and_copy_data_blocks`: Clears 256 bytes starting at chip memory address a fixed address using a byte-clearing loop driven by a word counter in d0, then sets up pointers to the cleared region and two source tables and calls another routine twice to copy structured data blocks into the destination.
- `copy_structured_data_blocks`: Runs an outer loop five times, reading a long from a source table in a0 each iteration.
- `transform_bit_stream`: Performs a nested loop over two tables: the outer loop runs 103 times and the inner loop 44 times, reading each byte from the source table at a fixed address, shifting it right by one bit while carrying in the previous carry flag, and storing the result into the destination table at another fixed address.
- `load_indexed_table_entries`: Uses a byte from an index table as an offset (subtracting 32 and shifting left by 3) to fetch eight bytes from a source table, storing them into eight positions spaced 44 bytes apart in the destination buffer.
- `execute_blt_and_update_table`: Configures two Blitter transfers by setting BLTAPTH, BLTDPTH, BLTCON0, BLTAMOD, and BLTSIZE registers, polling DMACONR bit 6 until each transfer completes.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_data_and_clear_chip_memory`: Copies 1024 longwords from chip RAM at a fixed address to a fixed address in a loop, then copies words from a fixed address to chip RAM at offset 140.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_colors_and_dispatch`: Clears 32 color registers starting at the COLOR00 hardware register, writes 384 to DMACON to enable DMA, calls the routine pointed to by a6, then clears a block of low memory from offset 36 to 256 and another block starting at a fixed address.
- `frag_clr_cmpa_bne`: Short code fragment that clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero.
- `frag_move_lea_bsr_addq_jmp`: Short code fragment that copies 384 to a fixed memory address, then loads the address of a fixed memory address into a7, then calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then jumps to the address in a0.
- `frag_moveq_lea_move_add_dbra_movea_rts`: Short code fragment that loads 0 into d1, then loads the address of a location in the code into a1, then copies 357 to d0, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d0, then copies d1 to a0, then returns.
- `frag_lea_move_rol_not_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 507 to d0, then copies the memory at a6 to d1, then rotates d1 left by 2, then inverts d1, then copies d1 to the memory at a6 (advancing a6), then loops back while counting down d0, then returns.
- `initialize_disk_and_store_result`: Sets the CIA B data direction register to all outputs, calls a sub-routine, clears a global variable, then calls another routine in a loop that retries while its result is non-negative.
- `search_string_table_match`: Searches a table of 32-byte entries starting at a fixed chip RAM address for a null-terminated string match against the buffer pointed to by a1, using byte-by-byte comparison with cmpm.
- `frag_moveq_st_bclr_rts`: Short code fragment that loads 3 into d0, then sets a fixed memory address to all ones, then clears bit d0 of a fixed memory address, then returns.
- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `step_motor_and_seek_track`: Takes a target track number in d0, clears bit 1 of CIAB_PRB to start the disk motor, then computes the difference between the new and current track (both halved).
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `read_disk_track_data`: Clears bit 2 of CIA B port B, checks a global flag to decide whether to set that bit back, then programs the floppy disk DMA registers (DSKLEN, DMACON, DSKPTH, INTREQ) and waits for the DMA-complete interrupt.
- `copy_decoded_disk_sector_bytes`: Compares a track number in d0 against a global variable; if different it calls two other routines to update motor state and reload the disk.
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.
