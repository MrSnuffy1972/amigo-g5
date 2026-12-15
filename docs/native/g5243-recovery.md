# Game 5243 (Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05243). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (4860604 top-level bytes in 7 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 133 of 133 named (0 author symbols), 133 of 133 described (57 by rule, 21 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 278 of 278 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1647 of 1647 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 2008329 |
| code | 5720 |
| data | 2839387 |
| unused | 7168 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf:bootblock | 1 | 23 | 1 |
| Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf:bootblock | 1 | 23 | 1 |
| logged disk load from Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf boot-block load | 1 | 621 | 48 |
| logged disk load from Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf boot-block load | 1 | 621 | 48 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 208 | 28 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 151 | 7 |

## Cases handled

- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf decoded by disk-analyse to a 901120-byte disk image (tracks: T0.0-79.1: AmigaDOS)
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf: custom-format (non-DOS) disk, 1751 non-empty blocks: matched against track-loaded segments
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf: the boot block reads 2560 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf: the boot block reads 2560 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 138 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 140 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf: 1 logged loads cover 2560 bytes of the image
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf: blocks 7-1542 (bytes 3584-790016) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.73)
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf: blocks 1550-1759 (bytes 793600-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.32)
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf: 1 logged loads cover 2560 bytes of the image
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf: blocks 7-1542 (bytes 3584-790016) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.73)
- Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939]/Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf: blocks 1550-1759 (bytes 793600-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.32)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf:bootblock

- `allocate_dma_and_execute_io`: Allocates 2560 bytes of fast memory via exec.AllocMem, stores the pointer and transfer parameters (length 2560, offset 1024, command 2) into an IORequest structure in a1, then calls exec.DoIO. If the IO completes successfully it jumps to the loaded code; otherwise it returns -1.

### Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf:bootblock

- `allocate_dma_and_execute_io_2`: Allocates 2560 bytes of fast memory via exec.AllocMem, stores the pointer and transfer parameters (length 2560, offset 1024, command 2) into an IORequest structure in a1, then calls exec.DoIO. If the IO completes successfully it jumps to the loaded code; otherwise it returns -1.

### logged disk load from Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].adf boot-block load

- `initialize_hardware_and_copy_code`: Raises the processor interrupt priority, enables all interrupts and resets DMA via the custom registers, clears 16 color registers starting at COLOR00, then copies 2113 bytes of code backwards from a table to chip RAM just below the stack pointer and jumps to the copied code.
- `frag_moveq_move_lea_bsr_bne_jmp`: Short code fragment that loads 0 into d0, then copies 22 to d1, then copies 187 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then branches if the last result was not zero, then jumps to the address in a0.
- `setup_and_read_disk_block`: Saves registers d1 through d7 and a0 through a5 on the stack, then stores parameters into frame locals.
- `load_data_with_frame_adjustment`: Stores d1 into the frame word at offset -14, calls a subroutine, and if it returns nonzero exits.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_and_load_level_data`: Loops up to 4 times, clearing three words in the frame each pass.
- `retry_disk_read_with_motor`: Loops up to 4 times attempting a disk read: it calls another routine, waits for the CIAA_PRA fire-button bit, sets DSKLEN and DSKPTH from a structure field, toggles ADKCON for the drive motor, optionally adjusts DMACON and INTREQ for high-density mode, writes DSKLEN twice to trigger the read, and retries on failure.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_track_and_set_sector`: Calls another routine and checks its result; if zero, it compares a value in d1 against a word at offset -18 from a6, verifies that bytes in d2 and d3 are each less than 11, then decrements d3 by 1 and stores the result at offset -12 of the structure.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `validate_and_load_object_data`: Computes an object pointer by indexing into a base table with a stride of 1088 bytes multiplied by a counter from offset -8 of a6, then calls several subroutines to validate and load data.
- `process_object_entry_block`: Computes a checksum over a 1024-byte block at offset 64 of a5 and compares it with a value read from offset 56 of a5, branching away if they differ.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts_2`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi_2`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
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

### logged disk load from Batman - The Caped Crusader (1991)(The Hit Squad)[budget][1939].ipf#adf boot-block load

- `initialize_hardware_and_copy_code_2`: Raises the processor interrupt priority, enables all interrupts and resets DMA via the custom registers, clears 16 color registers starting at COLOR00, then copies 2113 bytes of code backwards from a table to chip RAM just below the stack pointer and jumps to the copied code.
- `frag_moveq_move_lea_bsr_bne_jmp_2`: Short code fragment that loads 0 into d0, then copies 22 to d1, then copies 187 to d2, then copies 32768 to d3, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then calls another routine, then branches if the last result was not zero, then jumps to the address in a0.
- `process_multi_block_data_transfer`: Saves registers d1 through d7 and a0 through a5, extracts a direction flag from bit 2 of d0, divides the byte count in d1 by 11 to compute row and column indices, then loops over blocks calling helper routines to load each block.
- `skip_to_next_disk_block`: Stores d1 into a frame local at offset -14, calls a helper routine that may return nonzero to exit early.
- `fetch_offset_long_word_2`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `retry_disk_sector_read_loop`: Loops up to 10 times, each iteration loading the address of offset 6 from a5 into a0 with a transfer size of 64 in d0 and calling two subroutines.
- `decrement_counter_at_offset`: Calls another routine, then if the zero flag is set, d1 matches a word at offset negative eighteen from a6, and both d2b and d3b are below eleven, decrements d3 by one, stores it as a word at offset negative twelve, computes eleven minus that value into offset negative ten, and returns zero; otherwise it returns twenty-seven.
- `tiny_moveq_rts_5`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_6`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_7`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `validate_and_load_object_data_2`: Computes an object pointer by indexing into a base table with a stride of 1088 bytes multiplied by a counter from offset -8 of a6, then calls several subroutines to validate and load data.
- `validate_and_load_object_data_3`: Computes an object pointer by indexing into a base table with a stride of 1088 bytes multiplied by a counter from offset -8 of a6, then calls a helper to load the object data.
- `tiny_moveq_rts_8`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts_2`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `repack_result_word_and_byte_2`: Calls a routine and repacks its 32-bit result, placing the low word first and the top byte of the result in the second word.
- `frag_move_andi_add_or_rts_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts_2`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_with_pattern_2`: Fills a block whose pointer is stored in the frame with a repeating alternating-bit longword, writing eight longwords per loop pass.
- `initialize_object_state_2`: Calls a helper and derives three integers from its result and two output values, storing them at fixed offsets in the structure.
- `set_object_transforms_2`: Stores helper results into several fields of a structure, sets constant words and derives a short field from a call result.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_lea_bsr_move_clr_rts_2`: Short code fragment that loads the address of a fixed memory address into a2, then calls another routine, then copies 32832 to the memory at an offset from a2, then copies an address to the memory at an offset from a2, then copies 21845 to the memory at an offset from a2, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `frag_move_lsr_bsr_2`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra_2`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts_2`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word_2`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_2`: Programs the custom chip registers for disk DMA: sets ADKCON, DMACON, DSKSYNC, DSKPTH, DSKLEN twice, and starts a read of d0/2 words from a0.
- `poll_disk_status_and_retry`: Loads the custom chip base address into a1, calls another routine with argument 6000, then tests bit 1 of the byte at offset 31 from a1.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_tst_rts_2`: Short code fragment that copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl_moveq_2`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 255 into d1.
- `frag_move_addq_bclr_bset_rts_2`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_rts_2`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then calls another routine, then returns.
- `update_table_entry_2`: Reads a 16-bit entry from a table indexed by a structure field and calls a helper when the entry is negative.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra_2`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `frag_move_add_lea_clr_moveq_movem_rts_2`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `read_port_into_status_byte_2`: It calls another routine to obtain a byte, clears bit one of that byte when a secondary value from the same call is non-negative, and then forces bit zero high before storing the result into a global variable.
- `frag_bsr_move_rts_2`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `compute_ciab_mask_from_table_2`: It derives a bit mask from a global variable by clearing one bit chosen by a frame-relative index, and also clears a second bit when a related table entry has its low bit set.
- `frag_bsr_btst_bne_subq_rts_2`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq_2`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts_2`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_controller_input_dispatch`: Increments a global frame counter and resets it to zero when it reaches 7, then polls four controller structures at consecutive offsets for activity flags; if any flag is set, calls a helper routine with the corresponding data pointer.
- `frag_moveq_and_add_jmp`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d0, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_moveq_and_move_rts`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then copies d0 to a fixed memory address, then returns.
- `frag_moveq_and_add_andi_or_rts`: Short code fragment that loads 1 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d0, then masks a fixed memory address with 253, then merges d0 into a fixed memory address, then returns.
- `frag_move_add_jmp`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then jumps to another point in the code.
- `frag_move_moveq_and_sub_cmpi_bpl_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 15 into d0, then masks d0 with the memory at an offset from a2, then subtracts d0 from d1, then compares d1 with 113, then branches if the last result was not negative, then copies 113 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_moveq_and_add_cmpi_bmi_rts`: Short code fragment that copies the memory at an offset from a2 to d1, then loads 15 into d0, then masks d0 with the memory at an offset from a2, then adds d0 to d1, then compares d1 with 856, then branches if the last result was negative, then copies 856 to d1, then copies d1 to the memory at an offset from a5, then copies d1 to the memory at an offset from a2, then returns.
- `frag_move_rts_3`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a5, then returns.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_moveq_and_bra`: Short code fragment that loads 15 into d0, then masks d0 with the memory at an offset from a2, then jumps to another point in the code.
- `frag_move_lsr_lea_cmp_bne_add_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then shifts d0 right by 4, then loads the address of a location in the code into a0, then copies the memory at an offset from a2 to d1, then compares d1 with the memory at a0 (advancing a0), then branches if the last result was not zero, then adds d0 to d0, then copies an indexed entry from a0 to the memory at an offset from a5, then returns.
- `parse_four_sprite_blocks`: Computes an index into a table by reading a byte from a global pointer, shifts it left by 4 to multiply by 16, and adds two other global offsets to form the final address.
- `parse_block_and_emit_sprite`: Reads a 32-bit value from the source pointer in a0 into the structure pointed to by a2, extracts the upper nibble of the byte at offset 2 as a type index, and uses it to look up data from two global tables (one word-offset table relative to a3 for sprite parameters, one longword table at a fixed address for a base value).
- `handle_cia_audio_interrupt`: CIA-A interrupt handler that acknowledges the custom interrupt request, reads CIA-A peripheral data register bit 0 (fire button), and if set, ORs a high-bit flag with a global word into DMACON to stop audio DMA, then checks four separate global variables for value 1 and clears each one while writing 1 to the corresponding audio channel length register.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_and_dispatch_load`: Waits until a global byte is nonzero, clears it and another global byte, then compares a second global byte against 2; if below 2 it loops back, otherwise it checks whether the first global equals a specific constant and sets the second global to 6 if not.
- `handle_vbi_int_request`: Sets bit 4 (INTREQ) in DMACONR to request a custom-chip interrupt, then programs five BPL1PTH through BPL5PTH registers with consecutive addresses spaced 8000 decimal apart based on a global base address.
- `frag_moveq_move_jmp`: Short code fragment that loads 0 into d0, then copies a fixed memory address to d0, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `copy_blocks_and_decrement_counter`: Copies sixteen longwords from two source tables into two destination tables using a loop, then decrements a byte counter at offset 923 in chip RAM by 2.
