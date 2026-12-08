# Game 6034 (arcade fruit machine (1991)(zeppelin)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06034). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (907744 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 132 of 132 named (0 author symbols), 132 of 132 described (37 by rule, 41 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 919 of 919 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 3584 bytes, 9 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2449 of 2449 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7509 |
| code | 15142 |
| data | 842597 |
| unused | 42496 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Arcade Fruit Machine (1991)(Zeppelin).adf:bootblock | 1 | 39 | 1 |
| logged disk load from Arcade Fruit Machine (1991)(Zeppelin).adf boot-block load | 1 | 155 | 3 |
| logged disk load from Arcade Fruit Machine (1991)(Zeppelin).adf boot-block load | 1 | 673 | 51 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1467 | 68 |
| Arcade Fruit Machine (1991)(Zeppelin).adf bytes 151552-152064 (code never loaded by a reference run) | 1 | 51 | 4 |
| Arcade Fruit Machine (1991)(Zeppelin).adf bytes 515584-516608 (code never loaded by a reference run) | 1 | 0 | 0 |
| Arcade Fruit Machine (1991)(Zeppelin).adf bytes 858624-860160 (code never loaded by a reference run) | 1 | 32 | 2 |
| Arcade Fruit Machine (1991)(Zeppelin).adf bytes 862208-862720 (code never loaded by a reference run) | 1 | 32 | 3 |

## Cases handled

- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: custom-format (non-DOS) disk, 1671 non-empty blocks: matched against track-loaded segments
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: the boot block reads 5632 bytes from disk offset 5632 to an address (found statically); recovered as a unit
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: the boot block reads 5632 bytes from disk offset 506880 to an address (found statically); recovered as a unit
- runtime segment an address (play-lgpwide): 919 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: bytes 151552-152064 look like code no run loaded: recovered position-independently (load address unknown)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: bytes 515584-516608 look like code no run loaded: recovered position-independently (load address unknown)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: bytes 858624-860160 look like code no run loaded: recovered position-independently (load address unknown)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: bytes 862208-862720 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement, 1 immediate+address
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: 6 logged loads cover 14848 bytes of the image
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: 12 track-loaded blocks found in recovered runtime segments and classified through them
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 22-126 (bytes 11264-65024) outside the filesystem hold data, not code (opcode density 0.003, entropy 5.36)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 128-292 (bytes 65536-150016) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.76)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 298-298 (bytes 152576-153088) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.10)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 325-325 (bytes 166400-166912) outside the filesystem hold data, not code (opcode density 0.000, entropy 3.10)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 336-989 (bytes 172032-506880) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.75)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 1001-1005 (bytes 512512-515072) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.89)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 1012-1012 (bytes 518144-518656) outside the filesystem hold data, not code (opcode density 0.059, entropy 2.09)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 1015-1089 (bytes 519680-558080) outside the filesystem hold data, not code (opcode density 0.001, entropy 6.91)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 1091-1406 (bytes 558592-720384) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.60)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 1420-1625 (bytes 727040-832512) outside the filesystem hold data, not code (opcode density 0.019, entropy 5.87)
- arcade fruit machine (1991)(zeppelin)/Arcade Fruit Machine (1991)(Zeppelin).adf: blocks 1627-1674 (bytes 833024-857600) outside the filesystem hold data, not code (opcode density 0.010, entropy 6.78)
- 2 never-loaded region(s), 2560 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 2 packed track region(s), 29184 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Arcade Fruit Machine (1991)(Zeppelin).adf:bootblock

- `load_chip_code_and_jump`: Initializes an IO request structure in a1 with chip memory parameters, calls DoIO to load data, sets DMACON and clears COLOR00, then allocates chip memory of 69634 bytes with fast RAM as source.

### logged disk load from Arcade Fruit Machine (1991)(Zeppelin).adf boot-block load

- `decompress_chip_code_stream`: Copies a block of bytes from a source table into chip memory starting at the address stored in a global pointer, then decodes a bit-packed stream using a helper that refills a 32-bit shift register one bit at a time.
- `decompress_single_bit_packed_byte`: Pops a longword from the stack, extracts its low byte into d7, stores that word at the address in a5, sets the condition code register to 16, rotates d0 right by one through extend, and returns.
- `decompress_and_load_chip_code`: Contains a bit-shifting decompression loop that reads bits from a source word in d0, calling another routine to refill when exhausted, and accumulates results into d2 over a counted number of iterations.

### logged disk load from Arcade Fruit Machine (1991)(Zeppelin).adf boot-block load

- `initialize_hardware_and_copper_list`: Clears all four audio channel volume registers, sets a global variable to 45, then makes two supervisor-mode trap calls that switch the stack pointer to different memory regions.
- `copy_words_and_fill_structure`: Copies 60 words from a source table at offset 700F6 to a destination buffer using a loop with post-increment pointers and a counter in d0, then stores the destination address at offset 128 of the structure pointed to by a6 and fills multiple word fields at offsets 136, 142, 144, 146, 148, 256, 258, 260, 264, 266, and 150 with fixed constants.
- `initialize_reel_display_state`: Initializes display parameters by setting registers d0 through d3 to zero, forty, sixty-three, and zero respectively.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.
- `frag_moveq_move_movea_lea_bsr_tst_bne_r`: Short code fragment that loads 0 into d0, then copies 1650 to d1, then copies 66 to d2, then copies 0 to d3, then copies 99840 to a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `write_reel_strip_to_screen`: Validates that the reel offset plus length does not exceed 1760, then converts the offset into a screen position by dividing by 11 and doubling for mode 2 or 3.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_disk_access_loop`: Loops up to 4 times, clearing three local word variables on each iteration, then tests bit 2 of CIAA_PRA. If set, it writes a marker pattern and command word into a buffer at offset 1024 from a base pointer, calls several subroutines, reads track data by multiplying an index by 1088, validates blocks via checksum routines, and retries on failure with delay calls before exiting.
- `retry_disk_read_with_dma`: Loops up to four times attempting a disk operation: clears a word at offset minus 6 from a6, calls helper routines, checks CIAA_PRA bit 3 for drive readiness, configures DSKLEN, DSKPTH, ADKCON, DMACON, and INTREQ registers, writes DSKLEN twice with value 55649, calls another routine, and retries on failure.
- `copy_disk_blocks_with_validation`: Loads 10 into d2 as a loop counter, loads an offset from a5 into a0, then enters a loop that calls three helper routines in sequence: one to copy 64 bytes, one to validate and adjust a counter, and one more operation.
- `validate_and_adjust_counter`: Calls another routine and branches away if it sets Z flag clear or if d1 does not match the word at offset minus 18 from a6, then checks that d2b is less than 11 and d3w is at most 11.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_object_slot_and_update_state`: Computes an object pointer by indexing into a table at offset minus 24 from a6 using a counter multiplied by 1088, then calls helpers to check conditions including bit 1 of a flag byte, a longword at offset 1088, and comparisons against values at offsets minus 16, minus 18, and minus 14 from a6.
- `compare_checksums_and_advance_counter`: Computes a checksum over 1024 bytes at offset 64 of a structure and another over the data at offset 56, comparing the two results; if they match it checks bit 1 of a flag byte and calls helpers to process data at an offset from a pointer in a6.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts_2`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `xor_longwords_and_mask_alternate_bits`: Divides d1 by 4 to get a count, decrements it by one for the loop bound, then XORs each successive longword read from the buffer in a0 into an accumulator starting at zero.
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
- `poll_cia_port_with_delay`: Saves d2, sets d2 to 85 as a loop counter, tests bit 4 of CIAA_PRA and branches away if clear.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_move_lea_clr_dbra_rts`: Short code fragment that copies 15 to d0, then loads the address of a fixed memory address into a0, then clears the memory at a0 (advancing a0), then loops back while counting down d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `set_copiler_x_position`: Reads a global word index, shifts it left by 2 to form a byte offset, looks up a long address from a table at that offset, and writes it to the COP1LCH hardware register at offset 128 of the custom chip.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (or.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `update_mouse_driven_positions`: Reads JOY0DAT twice to get high-byte and low-byte mouse deltas, computes the difference from stored previous values, applies acceleration by doubling and adding the delta to two position globals, then clamps each position against multiple upper and lower bounds depending on flags in several global variables.
- `initialize_display_and_interrupts`: Disables all DMA and interrupts by writing 32767 to DMACON and INTENA, masks CIAA interrupts, installs two interrupt handler addresses into vectors at offsets 104 and 108 of the supervisor vector table, acknowledges pending interrupts, then configures the coprocessor jump, display window start and stop positions, bit-plane moduli, and BPL control registers for a graphics mode before re-enabling selected DMA channels.
- `handle_vblank_interrupt_and_update_colors`: Saves all registers, reads INTENAR and INTREQR from the custom chip, masks with 112, and writes the result to INTREQ at offset 156.
- `frag_cmpi_bne_jmp`: Short code fragment that compares a fixed memory address with 69, then branches if the last result was not zero, then jumps to another point in the code.
- `handle_cia_keyboard_interrupt`: Checks bit 3 of CIAA_ICR; if set, it toggles bit 6 of CIAA_CRA high then low with a 16-iteration delay loop between them, reads CIAA_SDR, inverts and rotates the byte right by one, and stores the result into a global variable.
- `parse_ilbm_form_chunk`: Parses an IFF FORM-ILBM structure pointed to by a0, storing BMHD header fields into global variables at offsets 12542 through 12560, and decoding 16-row planar bitmap chunks (CMAP or BODY) into buffers pointed to by a1 and a2.
- `fill_buffer_with_repeated_blocks`: Loops 200 times, each iteration calling a scatter helper and a decompression helper four times in sequence, advancing the destination pointer by 2 bytes after each pair of calls.
- `scatter_words_into_strided_buffer`: Loads the address of a source table into a2, then copies 20 consecutive 16-bit words from that table into the buffer pointed to by a1, advancing a1 by 8 bytes after each word so they are spaced 8 bytes apart.
- `decompress_data_stream`: Processes a data stream by copying bytes and handling control characters to expand or repeat data into a destination buffer.
- `frag_movem_clr_move_bsr_rts`: Short code fragment that saves registers on the stack, then clears a fixed memory address, then copies 100 to d0, then calls another routine, then copies 96 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `load_and_copy_data_block`: Clears a global word, calls two helper routines with values 100 and 96, then calls another routine.
- `reset_audio_channels_and_volumes`: Scans up to 127 bytes starting at chip RAM offset 952 to find the first value greater than zero, then uses that count as a channel index.
- `frag_clr_move_rts`: Short code fragment that clears a fixed memory address (4 times in a row), then copies 15 to a fixed memory address, then returns.
- `update_audio_channels_tick`: Increments a global tick counter and, when it reaches 6, resets it and triggers audio playback by writing AUD3LCH/LEN, AUD2LCH/LEN, AUD1LCH/LEN, and AUD0LCH/LEN registers from stored high-byte values, then advances a pattern index through a table.
- `decode_input_packet`: Reads a command nibble from offset 2 of the structure in a6 and dispatches on it: commands 1 and 2 adjust a signed value at offset 22 by the data byte, clamping to a range of -113 to 1336, then store the result through a5 at offset 6; command 10 adjusts a second value at offset 18 using the high or low nibble of the data byte, clamping between 0 and 64, then stores it through a5 at offset 8.
- `execute_display_command_entry`: Processes a display command entry by reading its type nibble from offset 2 of the structure in a6 and dispatching on it: types 11 and 13 clear a global flag, type 12 stores a byte to a pointer target, type 14 toggles bit 1 of the CIAA parallel register A (disk drive side select), and type 15 writes a nibble value to a global variable.
- `frag_bsr_dbra_rts`: Short code fragment that calls another routine, then loops back while counting down d0, then returns.
- `copy_word_data_to_display_buffer`: Loads a destination address from a global pointer, then uses nested loops (19 inner iterations by 199 outer iterations) to copy four consecutive 16-bit words from the source in a0 into the destination at offsets 0, 38, 76, and 114 bytes apart within each row.
- `frag_lea_movea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies a fixed memory address to a0, then copies 7999 to d0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `render_display_frames_with_loop`: Calls a setup routine, loads address 68000 into a0, then calls two subroutines.
- `frag_movea_move_adda_lea_bsr_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies the memory at a0 to a fixed memory address, then adds 256 to a0, then loads the address of a fixed memory address into a2, then loads the address of a fixed memory address into a1, then calls another routine, then copies a fixed memory address to a3, then adds 2 to a3, then copies a3 to a fixed memory address, then returns.
- `expand_compressed_data_segment`: Computes a source pointer by adding an offset read from a global table to a base address plus 256, then loads a fixed destination address into a0 and calls a decompression helper.
- `frag_move_bra`: Short code fragment that copies 24000 to a fixed memory address, then jumps to another point in the code.
- `expand_run_encoded_word_data`: Stores a limit of 32000 into a global variable, reads a sentinel value from the source in a2, then loops reading pairs of words: if the first word matches the sentinel it adds the second word to a byte offset without storing, otherwise it stores the word into the buffer at a0 and advances the offset by 2.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bsr_move_lea_dbra_bra`: Short code fragment that calls another routine, then copies 16 to d0, then loads the address of a fixed memory address into a0, then copies the memory at a0 to d1, then copies d1 to the memory at a0 (advancing a0), then loops back while counting down d0, then loads the address of a fixed memory address into a1, then jumps to another point in the code.
- `frag_moveq_move_movea_lea_bsr_tst_bne_r_2`: Short code fragment that loads 0 into d0, then loads 104 into d1, then copies 179 to d2, then loads 0 into d3, then copies 8192 to a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_moveq_move_lea_bsr_tst_bne_rts`: Short code fragment that loads 0 into d0, then copies 340 to d1, then copies 509 to d2, then loads 0 into d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `attempt_blitter_copy_and_jump`: Calls a blitter cell copy routine with two different sets of parameters: first with source at chip RAM offset 85688, destination length 849, width 138, and a flag of 32768; if that call returns zero it exits.
- `advance_blitter_cell_copy`: Divides a position by eleven to find a cell and offset, then copies a run of cells with the blitter, advancing until the count is used up.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `process_object_collision_and_render`: Computes an object pointer from a base address plus an index multiplied by 1088, calls several helper routines to check collision flags and occupancy at offset 1088 of the structure, then conditionally copies data into sub-structures at offsets 8, 48, 56, and 64 within the object.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte_2`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern_2`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state_2`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms_2`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_bclr_rts`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code, then clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word_2`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_2`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `frag_lea_move_bsr_btst_bne_moveq_bra_2`: Short code fragment that loads the address of a fixed memory address into a1, then copies 6000 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code, then loads 0 into d0.
- `frag_move_tst_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq_2`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `read_port_into_status_byte_2`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table_2`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_tst_beq_bsr_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then returns.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.

### Arcade Fruit Machine (1991)(Zeppelin).adf bytes 151552-152064 (code never loaded by a reference run)

- `clear_table_entry_and_toggle_ciab_port`: Clears a word from a table indexed by a value at offset minus 36 from a6 and returns zero.
- `compute_ciab_mask_from_table_3`: Reads a byte from CIAB port B, ORs it with 127 to set the lower seven bits, then clears one bit selected by adding 3 to a frame-relative index and using that as a bit position.
- `frag_bsr_btst_bne_subq_rts_beq`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_3`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### Arcade Fruit Machine (1991)(Zeppelin).adf bytes 858624-860160 (code never loaded by a reference run)

- `dispatch_coin_input_command`: Dispatches on a command value in d0: for one case it toggles a global flag and stores a decremented byte from offset 3 of the structure in a6 into a global; for another it sets bit 1 of CIAA port A from bit 0 of that same byte; for a third it masks the byte with fifteen, clears a global word, and writes the masked value to another global.
- `copy_memory_block`: Copies a block of memory from the address in a1 to the address in a0 one longword at a time, using a dbra loop counter, and returns.

### Arcade Fruit Machine (1991)(Zeppelin).adf bytes 862208-862720 (code never loaded by a reference run)

- `frag_bsr_move_rts_3`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_output_mask_from_table`: Reads CIAB port B, ORs it with 127 to set the lower seven bits, then clears one bit selected by adding 3 to a frame-relative index from offset minus 36 of a6.
- `configure_cia_timer_interrupt`: Writes 8 to CIAA control register A, then writes 204 to the timer A low byte register and 2 to the timer A high byte register, setting up a timer interval of 716 decimal counts.
