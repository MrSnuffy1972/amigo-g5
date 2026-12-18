# Game 6201 (european superleague (1991)(cds)(m5)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06201). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (906224 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 13 raw-word lines |
| Functions named and described | pass, 115 of 115 named (0 author symbols), 115 of 115 described (37 by rule, 56 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 202 of 202 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1881 of 1881 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 175449 |
| code | 7626 |
| data | 723142 |
| padding | 7 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| European Superleague (1991)(CDS)(M5).adf:bootblock | 1 | 85 | 4 |
| logged disk load from European Superleague (1991)(CDS)(M5).adf boot-block load | 1 | 818 | 63 |
| logged disk load from European Superleague (1991)(CDS)(M5).adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 858 | 46 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 120 | 2 |

## Cases handled

- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: the boot block reads 5632 bytes from disk offset 12288 to an address (found statically); recovered as a unit
- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: the boot block reads 174080 bytes from disk offset 18944 to an address (found statically); recovered as a unit
- runtime segment an address: 193 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: 2 logged loads cover 179712 bytes of the image
- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: blocks 2-23 (bytes 1024-12288) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.73)
- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: blocks 35-36 (bytes 17920-18944) outside the filesystem hold data, not code (opcode density 0.016, entropy 3.89)
- european superleague (1991)(cds)(m5)/European Superleague (1991)(CDS)(M5).adf: blocks 377-1759 (bytes 193024-901120) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.92)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### European Superleague (1991)(CDS)(M5).adf:bootblock

- `load_bootblock_and_trap`: Loads the address of a data item at offset 24 from the program counter into a0, stores that pointer into a global variable at absolute address 140, then executes a supervisor call trap to transfer control.
- `copy_and_trap_bootblock_2`: Switches to supervisor mode with interrupts masked at level 7, saves the incoming IORequest pointer into a global variable, then copies two embedded data blocks (6 rows of 180 words to chip RAM at a fixed address and 19 words plus appended values to a fixed address) using nested word-copy loops.
- `copy_and_trap_bootblock`: Sets the status register to supervisor mode with interrupt mask 7, loads a source address via PC-relative lea and a destination at absolute address 1024, then loops 256 times copying one byte per iteration from source to destination using dbra; finally writes 1024 to an absolute memory location and executes a trap instruction.
- `copy_blocks_and_xor_memory`: Copies bytes from chip RAM at two source addresses to two destination buffers in loops, then applies a running-XOR-and-rotate transformation across a block of longwords starting at a fixed memory address, and finally calls another routine before jumping to the first destination buffer.

### logged disk load from European Superleague (1991)(CDS)(M5).adf boot-block load

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movem_move_jsr_cmp_ble_subi_bsr_br`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then calls another routine, then restores saved registers from the stack, then compares d1 with 5632, then branches if the comparison was less or equal, then subtracts 5632 from d1, then copies 5632 to d2, then calls another routine, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies d1 to d2, then calls another routine, then jumps to another point in the code.
- `copy_bytes_and_call_handler`: Copies bytes from the buffer pointed to by a1 to a fixed address in a loop controlled by d2, then saves registers, loads a fixed address into a0, calls another routine via jsr, restores registers, increments d0, and compares it against 160 before returning.
- `frag_subq_move_bra`: Short code fragment that subtracts 1 from d7, then copies d7 to a fixed memory address, then jumps to another point in the code.
- `decompress_and_verify_data`: Calls several routines to compute an offset, copies 256 longwords from a source buffer at a fixed address into a table at absolute address 2056 using a loop of 256 iterations, then runs a checksum loop over the copied bytes that accumulates three values via addition, XOR with rotate-left, and multiplication-subtraction.
- `unpack_flags_and_runs`: Calls another routine four times to build a 32-bit value in d1, then fills a 256-entry flag table at a fixed address by extracting individual bits from successive values returned by the helper routine.
- `frag_move_cmpa_bcs_movea`: Short code fragment that copies the memory at a3 (advancing a3) to d1, then compares a3 with 3592, then branches if the carry flag is set, then copies 3080 to a3.
- `copy_block_with_offset`: Saves all registers, reads a global variable, divides it by 512 using divu, masks the result to 16 bits, calls another routine with that value, then copies 128 longwords from the pointer in a0 to a fixed destination at offset c08 in a loop, restores registers, and increments the global variable by 512.
- `frag_move_bra`: Short code fragment that copies 240 to d0, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 3840 to d0, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies d0 to a fixed memory address, then clears a fixed memory address, then jumps to another point in the code.
- `sum_table_entry_pairs`: Adds together both longwords of each of 128 pairs in a fixed table and returns the total.
- `scan_bit_flags_and_call_dispatch`: Stores 4 then 5 into a global variable, scans bits from that value downward testing each against a second global bitfield, and when a set bit is found calls two helper routines.
- `frag_move_bsr_bra_2`: Short code fragment that copies a fixed memory address to d0, then calls frag_bset_bsr_ori_rts, then jumps to another point in the code.
- `tiny_adda_clr_rts`: Small routine of 3 instructions that adds 4 to a7, then clears d0, then returns.
- `calculate_scaled_offset`: Divides the sign-extended value in d0 by 11 to get a quotient and remainder, then compares the quotient against a global word at 4614.
- `poll_cia_and_set_direction`: Tests bit 3 of a global variable and if set calls a helper routine, then checks bits 2 and 4 of CIAA_PRA. Depending on those tests it either branches to another routine or sets bit 1 of CIAB_PRB twice, then branches forward to continue processing.
- `clear_cia_bits_and_loop`: Clears bit 1 of a byte at address a fixed address twice, then calls another routine.
- `update_joystick_state`: Calls two helper routines to modify port bits, then loops 32 times reading bit 5 of CIAA_PRA and accumulating the result into a rotated value in d3.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bclr.b, bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_ori_addq_bclr_rts`: Short code fragment that copies d1 to the stack, then merges 120 into a fixed memory address, then copies d0 to d1, then adds 3 to d1, then clears bit d1 of a fixed memory address, then copies the top of the stack to d1, then returns.
- `frag_bset_bsr_ori_rts`: Short code fragment that sets bit 7 of a fixed memory address (2 times in a row), then calls another routine, then merges 120 into a fixed memory address, then returns.
- `frag_ori_rts`: Short code fragment that merges 120 into a fixed memory address, then returns.
- `frag_move_clr_bsr_btst_rts`: Short code fragment that copies 4 to a fixed memory address, then copies d0 to the stack, then copies 166 to a fixed memory address, then clears d0, then calls another routine, then copies the top of the stack to d0, then tests bit 4 of a fixed memory address, then returns.
- `adjust_global_counter`: Sets bit 2 of CIAB peripheral data register and clears bit 0 of a global variable, then conditionally sets or clears bits based on d0; compares d0 to the global value and enters a loop calling another routine while decrementing or incrementing the global by 2 until they match, then writes values to CIA timer and control registers.
- `reset_cia_registers`: Writes zero to CIAB_CRA, loads 100 into CIAB_TALO and 8 into CIAB_TAHI, clears bit 0 of CIAB_PRB three times then sets it once, writes 25 to CIAB_CRA, and tests bit 2 of a global variable before conditionally branching or returning.
- `load_disk_data_with_retry`: Initializes a retry counter to 32 and a status variable, then loops waiting for bit 5 of the CIAA parallel register to clear before calling disk sync and DMA setup.
- `setup_disk_sync_and_dma`: Waits for bit 5 of CIAA_PRA to clear, then programs the Amiga custom chip registers: sets DMACON to enable floppy DMA, configures ADKCON for single density, writes a sync value into DSKSYNC and stores it in the buffer pointed to by a0, sets DSKPTH to point past that word, enables DMA via INTREQ, and finally waits for the disk-ready interrupt before disabling DMA and writing a retry count to a global variable.
- `scan_and_validate_data_blocks`: Scans through memory starting at a0 looking for repeated word markers of value 17545 across up to 7167 iterations; when found, calls subroutines to compute checksums or decode data and compares results against values stored on the stack, setting bits in a flag register as blocks are validated until all 11 bits are set.
- `decode_mfm_long_pairs`: Decodes MFM data by combining pairs of longwords, masking alternate bits and shifting one half of each pair left by one, then writes the results to an output buffer.
- `program_blitter_then_wait`: Calls another routine to get dimensions in d0, clears BLTCON0 and BLTCON1, sets mask registers to all-ones and 5555, computes source A, B, and destination D pointers by adding the width from d0 to a0 and a1 with offsets, writes BLT1DD80002 to BLTCDAT, calculates the blitter size as d0 shifted left 5 plus 1 and writes it to BLTSIZE, then calls another routine that waits for the blitter to finish.
- `xor_checksum_longwords`: XORs together a run of longwords whose count is the input value divided by four, and returns the result.
- `initialize_dma_sequence`: Saves registers, copies a1 into a2 as a base pointer, then repeatedly calls a helper routine with different offsets from that base.
- `frag_movem_move_lsr_bsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d3, then shifts d0 right by 1, then calls another routine, then copies d3 to d0, then calls another routine (2 times in a row), then restores saved registers from the stack, then returns.
- `encode_clock_bits_longword`: Merges the data bits of one longword with clock bits computed from its neighbouring bits using an alternating-bit mask, clearing the top bit when a flag in the preceding byte is set.
- `modify_bit_flags`: Modifies bit flags in a memory location by clearing and setting specific bits based on conditional tests of adjacent memory values.
- `perform_blitter_transfers`: Configures the Amiga blitter hardware registers with various source, destination, and control parameters derived from pointers in a0 and a1, then performs four sequential blitter operations each preceded by a wait-for-blitter call.
- `modify_bit_flags_2`: Modifies bit flags in a memory location by clearing and setting specific bits based on conditional tests of adjacent memory values.
- `tiny_move_rts`: Small routine of 2 instructions that copies d2 to d1, then returns.
- `frag_move_btst_bne_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then tests bit 2 of d0, then branches if the last result was not zero, then tests bit 1 of d0, then branches if the last result was not zero, then copies 1 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_bset_move_rte`: Short code fragment that sets bit 0 of a fixed memory address, then copies 2 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_rte`: Short code fragment that copies 4 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_bpl_bsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then branches if the last result was not negative, then calls another routine, then copies 8 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_rte_2`: Short code fragment that copies 8 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_btst_bne_bset_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then tests bit 4 of d0, then branches if the last result was not zero, then tests bit 5 of d0, then branches if the last result was not zero, then sets bit 1 of a fixed memory address, then copies 64 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_bsr_move_rte`: Short code fragment that calls another routine, then copies 32 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_bsr_rte`: Short code fragment that copies 9984 to the status register, then calls another routine, then copies 16 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_andi_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then masks d0 with 1920, then copies d0 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_btst_bne_rte_2`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then tests bit 12 of d0, then branches if the last result was not zero, then copies 2048 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_rte_3`: Short code fragment that copies 4096 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_btst_bne_bpl_bsr_rte`: Short code fragment that copies d0 to the stack, then copies a fixed memory address to d0, then tests bit 14 of d0, then branches if the last result was not zero, then copies a fixed memory address to d0, then branches if the last result was not negative, then calls another routine, then copies 8192 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_rte_4`: Short code fragment that copies 8192 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `frag_move_rte_5`: Short code fragment that copies 16384 to a fixed memory address, then copies the top of the stack to d0, then returns from the exception.
- `update_keyboard_state_bootblock`: Reads the CIAA keyboard serial data register, inverts and shifts it to derive a scancode index from a lookup table, then sets or clears the corresponding bit in a byte-table at address 8026; if a key press is detected, appends the value to a circular buffer using a global write index masked to 31, then writes to CIA control registers.
- `update_index_and_hardware`: Looks up a value from a table indexed by d1, sets the corresponding bit in a byte table at a fixed address using the value divided by 8 as offset and the remainder as bit number, then if the value is nonzero stores it into a ring buffer at another fixed address with an index masked to 31, and writes 64 to CIAA_CRA and 25 to CIAB_CRB.
- `set_hardware_bits_from_flags`: Tests individual bits of d0 by shifting right: if bit 0 is set it sets bit 2 in a global variable, if bit 1 is set it writes zero to CIAA_CRA, and if bit 4 is set it sets bits 3 and 4 in the global variable; when both new bits were previously clear it writes 56255 twice to DMACON.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies the memory at a0 (advancing a0) to a1, then copies a0 to a fixed memory address, then calls the routine whose address is in a1, then restores saved registers from the stack, then returns.
- `write_swapped_words_loop`: Saves registers, loads a value from a global variable into d0, then loops four times writing the high and low halves of d0 as separate 16-bit words into consecutive slots at a fixed memory area spaced 4 bytes apart, incrementing d0 by 8000 each iteration.
- `frag_movem_tst_beq_subq_addq_movea_jsr`: Short code fragment that saves registers on the stack, then tests a fixed memory address, then branches if the last result was zero, then subtracts 1 from a fixed memory address, then adds 1 to a fixed memory address, then copies a fixed memory address to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `frag_move_ori_bsr_bne_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then merges 0 into d0, then calls another routine, then branches if the last result was not zero, then copies the top of the stack to d0, then returns.
- `fetch_table_byte_wrapped`: Compares two words from global variables at offsets 8022 and 8024, and if they differ, fetches a byte from the table at offset 7990 using the second value as an index.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_rts`: Short code fragment that copies 32864 to a fixed memory address, then returns.
- `vbi_interrupt_handler`: Saves four bytes from the stack into globals, checks CIAA interrupt request bits 6 and 5 in custom register a fixed address; on bit 5 it saves all registers, calls several subroutines including a function pointer from a global table at offset 4, sets a flag and increments a counter, clears the VBI interrupt request by writing decimal 32 to CIAA interrupt control, then restores registers.
- `frag_clr_tst_beq_rts`: Short code fragment that clears a fixed memory address, then tests a fixed memory address, then branches if the last result was zero, then returns.
- `calculate_joystick_offset`: Reads the custom joystick data register, inverts it, computes byte differences from previously stored values and adds them to two global position variables; clamps each variable to a range of 0–638 and 0–396 respectively, then reads CIAA port bits and writes a combined value derived from POTGOR shifted right by 9 and XORed with 3 to a global byte.
- `compute_derived_display_values`: Reads two input words from global variables at offsets 750 and 752, right-shifts each by one, then derives multiple values: shifts by three and four for storage at offsets 766 and 768, divides the second shifted value by seven for offset 764, shifts the first by two for offset 762, and writes byte-sized results with added constants (128 and 44) into a table starting at a fixed address.
- `frag_btst_bne_rts`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_bne_rts_beq`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was not zero, then returns, then tests bit 0 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_btst_beq_rts`: Short code fragment that tests bit 1 of a fixed memory address, then branches if the last result was zero, then returns.
- `configure_blt_depth_size`: Calls another routine to obtain the bitplane depth in d0, stores the returned pointer to BLTDPTH, computes BLTDMOD as 40 minus that depth, sets BLTCON0 to 256 and clears BLTCON1.
- `setup_blt_four_planes`: Calls another routine for bitplane depth, stores a0 and a1 into BLTAPTH and BLTBPTH. Computes a combined address from a2 plus d1 times 40 plus a shifted d0 value, writing it to both BLTCPTH and BLTDPTH.
- `configure_blt_two_planes_a`: Calls another routine for bitplane depth, stores a0 into BLTAPTH, then computes the destination address as a1 plus d1 times 40 plus a shifted d0 value and writes it to BLTDPTH. Sets BLTAMOD from d4, computes BLTDMOD as 40 minus twice d2, sets BLTCON0 to 2544 with BLTCON1 cleared, and writes BLTSIZE from d3 shifted left six ORed with d2 masked to six bits.
- `configure_blt_two_planes_swapped`: Calls another routine for bitplane depth, stores a0 into BLTDPTH (swapped relative to the other two-plane variant), then computes the source address as a1 plus d1 times 40 plus a shifted d0 value and writes it to BLTAPTH. Sets BLTDMOD from d4, computes BLTAMOD as 40 minus twice d2, sets BLTCON0 to 2544 with BLTCON1 cleared, and writes BLTSIZE from d3 shifted left six ORed with d2 masked to six bits.
- `configure_blt_parameters`: Calls another routine, then writes Blitter source and destination pointers from a0 and a1 into the hardware registers.
- `wait_vbi`: Repeatedly checks a global word until it becomes nonzero, then sets that word back to zero and returns.
- `apply_bitwise_mask_logic`: Resolves a destination pointer from a two-level table using indices in d0 and a0, then performs a nested loop over rows of 40 bytes.
- `copy_byte_blocks_to_table`: Resolves a destination pointer from a two-level table structure using indices in d0 and a0, then runs a nested loop copying bytes directly from the source buffer in a1 into the destination.
- `merge_byte_blocks_with_mask`: Resolves a destination pointer from a two-level table using indices in d0 and a0, then runs a nested loop copying bytes from the source buffer in a1 to the destination.
- `clear_bits_in_buffer`: Resolves a destination pointer from a two-level table using indices in d0 and a0, then runs a nested loop that reads each byte from the mask buffer in a2, computes its bitwise NOT, and ANDs the result with the corresponding destination byte to clear selected bits.
- `merge_byte_tables`: Resolves a destination pointer from a two-level table using indices in d0 and a0, then runs a nested loop that ORs each byte from the source buffer in a2 into the corresponding destination byte.
- `initialize_image_data`: Calls another routine twenty-five times, each time passing a different destination address in d1 and a different source address in d2 to initialize various image and mask data tables.
- `frag_move_bra_3`: Short code fragment that copies an address to d1, then copies an address to d2, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies an address to d1, then copies an address to d2, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies an address to d1, then copies an address to d2, then jumps to another point in the code.
- `initialize_image_heights`: Calls another routine five times via bsr, each time with a distinct destination address in d1 and source address in d2, to initialize a set of image-height data entries.
- `frag_lea_move_bra`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address, then copies an address to d1, then copies an address to d2, then jumps to another point in the code.
- `frag_move_lea_lsl_movea`: Short code fragment that copies a fixed memory address to d2, then loads the address of a fixed memory address into a0, then shifts d2 left by 2, then copies an indexed entry from a0 to a0, then copies the memory at a0 to d2.
- `clear_state_call_handler`: Clears a word at one global address, saves d1 and d2 into two other globals, clears another global word, then calls another routine via jsr.
- `frag_st_move_subq_bne_jmp`: Short code fragment that sets a fixed memory address to all ones, then copies an address to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `split_longwords_to_word_pairs`: Reads an index from a global variable, uses it to look up a pointer in a table, then sequentially reads six longwords from that pointer.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 9999 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then copies 9999 to d0, then loads the address of a fixed memory address into a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `copy_table_inverted_direction`: Reads a global index, XORs it with 1 to select a source pointer from a table, and uses the unmodified index to select a destination pointer.
- `copy_memory_block_reversed`: Reads a global index, XORs it with 1 to select a source pointer and uses the unmodified index for a destination pointer from the same table.
- `frag_move_lsl_lea_movea_dbra_rts`: Short code fragment that copies a fixed memory address to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a4, then copies an indexed entry from a4 to a4, then copies the memory at a4 (advancing a4) to a1, then copies 9999 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `copy_block_from_a0_to_table`: Reads an index from a global variable at offset 2 of a table base, looks up a destination pointer, then copies 9999 longwords from the buffer pointed to by a0 into that destination in a loop, advancing both pointers each iteration.
- `clear_five_buffers_first_set`: Loops 1999 times (counter from 1999 down to zero), clearing one longword at each successive address in five separate memory regions starting at a fixed address, a fixed address, a fixed address, a fixed address, and a fixed address.
- `clear_five_parallel_buffers`: Clears 2000 longwords across five separate memory buffers starting at offsets a fixed address, a fixed address, a fixed address, a fixed address, and a fixed address by iterating a single loop that zeroes one longword in each buffer per iteration using post-increment addressing.
- `clear_five_table_pointers`: Reads an index from a global word, uses it to select one of five pointer entries from a lookup table, loads those five pointers into registers, then loops 1999 times writing a zero longword through each of the five pointers in parallel.
- `swap_and_transform_pixel_data`: Loads five pointers from a table indexed by a global value, then enters a nested loop that iterates 199 times on the outer level and 20 times on the inner level.
- `reverse_bits_of_byte`: Clears a 16-bit register, then tests each of the 8 bits of a byte at a global address from bit 0 to bit 7 and sets the corresponding bit in the register in reverse order (bit 7 down to bit 0), finally storing the reversed byte back to that same global address.
- `frag_eori_jsr_jmp`: Short code fragment that exclusive-ors 1 into a fixed memory address (2 times in a row), then calls another routine, then jumps to another point in the code.
- `polls_input_and_updates_state`: Calls a sequence of subroutines in a loop until a condition on a returned byte is false, then ORs a constant into a global word at address 24576, clears bit (d6 mod 8) of a byte pointed to by a2, and writes successive values 32, 1, and 50 into a global variable.
- `frag_move_add_lea_rts`: Short code fragment that copies a fixed memory address to d0, then adds d0 to d0, then loads the address of a fixed memory address into a0, then loads the address of a fixed memory address into a1, then copies an indexed entry from a0 to the memory at a1, then returns.
- `update_keyboard_state`: Reads the CIAA keyboard serial data register, inverts and shifts it to derive a scancode index from a lookup table, then sets or clears the corresponding bit in a byte-table at a fixed address; if a key press is detected (nonzero scancode), it appends the value to a circular buffer using a global write index masked to 31, then writes to CIA registers.
- `handle_keyboard_interrupt`: Checks a 16-bit global variable and returns immediately if nonzero; otherwise reads the CIAA interrupt control register, calls another routine to process the keyboard if the value is negative, sets bit 3 of the custom interrupt request register, and returns from exception.
- `get_next_table_index`: Compares two 16-bit global indices; if they are not equal, retrieves a byte from a table at the index stored in one global variable, increments that index modulo 32, and stores it back, returning the retrieved byte in d0 or zero if the indices match.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `tiny_add_rts`: Small routine of 2 instructions that adds a6 to d7, then returns.
- `process_timer_and_graphics`: Manages several global counters: decrements a timer byte by another value and resets it to 79 when negative while incrementing a second counter, clearing three memory locations and resetting both when the second reaches 60; then conditionally calls two different subroutines multiple times using pointers from tables indexed by the counters, passing parameters in registers for blit or drawing operations.
