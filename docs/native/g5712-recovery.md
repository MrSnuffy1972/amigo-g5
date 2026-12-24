# Game 5712 (Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05712). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901184 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 3 of 3 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 90 of 90 named (0 author symbols), 90 of 90 described (42 by rule, 12 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1 of 1 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1046 of 1046 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 6943 |
| code | 3688 |
| data | 507065 |
| unused | 383488 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf:bootblock | 1 | 8 | 1 |
| logged disk load from Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf boot-block load | 1 | 1037 | 88 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: custom-format (non-DOS) disk, 1009 non-empty blocks: matched against track-loaded segments
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: the boot block reads 11264 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: 1 logged loads cover 11264 bytes of the image
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: blocks 24-29 (bytes 12288-15360) outside the filesystem hold data, not code (opcode density 0.007, entropy 5.88)
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: blocks 33-33 (bytes 16896-17408) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: blocks 37-37 (bytes 18944-19456) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.04)
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: blocks 41-52 (bytes 20992-27136) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.14)
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: blocks 56-998 (bytes 28672-511488) outside the filesystem hold data, not code (opcode density 0.023, entropy 6.57)
- Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro]/Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf: blocks 1008-1031 (bytes 516096-528384) outside the filesystem hold data, not code (opcode density 0.002, entropy 3.93)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf:bootblock

- `frag_movea_move_jsr_movem_jmp`: Short code fragment that copies a fixed memory address to a6, then copies 2 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 11264 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then calls another routine, then saves registers on the stack, then jumps to another point in the code.

### logged disk load from Prince of Persia v1.0 (1991)(Softgold)(DE)[cr Flashtro].adf boot-block load

- `initialize_chipset_and_copy_code`: Disables interrupts by raising the processor priority, reprograms custom interrupt enable and request registers to mask all but specific lines, then copies 2182 bytes from a local code table to chip memory at address 256 and 6144 bytes from another table to chip memory at address an address before jumping to the entry point at address an address.
- `frag_movem_btst_bne_tst_beq_cmpi_bhi_mo`: Short code fragment that saves registers on the stack, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then tests d0, then branches if the last result was zero, then compares d0 with 90, then branches if the comparison was higher (unsigned), then copies d0 to d1, then jumps to another point in the code.
- `compute_disk_timer_and_check`: Subtracts a register value from d0, multiplies it by 716, raises the interrupt priority level, writes the low and high bytes of the product to two CIA timer registers, restores the original status register, then tests bit 0 of the disk controller data register and branches accordingly.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `load_scaled_cia_timer`: Waits until a CIA control flag is clear, scales the input by a fixed multiplier with rounding, and writes the high bytes to the timer if they are nonzero.
- `frag_movem_bra`: Short code fragment that saves registers on the stack, then jumps to another point in the code.
- `frag_ori_bra`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_movea_bsr_rts`: Short code fragment that saves registers on the stack, then copies 0 to a1, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra_2`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `call_stub`: Call stub: calls a routine at a fixed address outside this code unit, then returns to its own caller.
- `verify_disk_sector_checksum`: Checks bits 5 and 2 of the CIAA parallel port to confirm the drive is ready, calls a helper routine, then retries up to four times reading a sector header via DMA and verifying magic values 18577 and 17577 at offsets 0 and 2 of the buffer in a2.
- `frag_andi_movem_rts_2`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_bpl_subq_beq_addq_adda_b_2`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was not negative, then subtracts 1 from d1, then branches if the last result was zero, then adds 1 to d0, then adds 6144 to a1, then jumps to another point in the code.
- `frag_ori_bra_3`: Short code fragment that merges 8 into the condition codes, then jumps to another point in the code.
- `frag_andi_movem_rts_3`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `read_disk_track_with_retry`: Tests bits 5, 2, and 3 of the CIAA parallel port to verify drive readiness and track-zero status, calls a helper routine, then retries up to four times reading a sector via DMA. After each attempt it loads a global word value into d0 and calls another routine; if the result is negative it sets the extend flag in the condition code register and exits.
- `frag_andi_movem_rts_4`: Short code fragment that masks the condition codes with 247, then restores saved registers from the stack, then returns.
- `fill_track_buffer_with_sync`: Fills a buffer of about three hundred seventy-two words with an alternating bit pattern, then writes a sync marker and a header and calls helpers to finish.
- `frag_movem_btst_beq_bsr_bra`: Short code fragment that saves registers on the stack, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bset_move_movem_rts`: Short code fragment that sets bit 2 of a fixed memory address, then copies 0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_btst_beq_bclr_bra`: Short code fragment that saves registers on the stack, then copies a location in the code to d1, then copies d0 to a fixed memory address, then tests bit 0 of d0, then branches if the last result was zero, then clears bit 2 of a fixed memory address, then jumps to another point in the code.
- `frag_bset_lsr_sub_beq_bmi_bsr_subq_bne`: Short code fragment that sets bit 2 of a fixed memory address, then shifts d0 right by 1, then shifts d1 right by 1, then subtracts d1 from d0, then branches if the last result was zero, then branches if the last result was negative, then calls another routine, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_bsr_addq_bne_movem_rts`: Short code fragment that calls another routine, then adds 1 to d0, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `set_disk_control_bits_one`: Clears the two low control bits of a CIA port, sets the lowest bit and calls a helper.
- `set_disk_control_bits_three`: Sets the two low control bits of a CIA port to one and calls a helper.
- `start_disk_dma_transfer`: Writes a DMA pointer and length, waits for a request bit, then programs the sync word and DMA control registers to start a transfer.
- `start_disk_dma_with_helper`: Waits for a request bit, writes DMA control and length values, stores a pointer and calls a helper.
- `unpack_interleaved_bit_pairs`: Splits each 16-bit word of an input block into two outputs, each holding alternating bit positions from the source word.
- `encode_bit_pairs_in_place`: Walks a block of words, combining each masked word with the bit carried from the previous one, and rewrites the block in place.
- `interleave_bit_fields`: Merges two masked input streams into one output by shifting the bits of the first into the upper positions and OR-ing in the second, word by word.
- `frag_movem_move_andi_asl_or_rts`: Short code fragment that saves registers on the stack, then copies the memory at a0 to d1, then copies the memory at an offset from a0 to d0, then masks d0 with an address, then masks d1 with an address, then shifts d1 left by 1, then merges d1 into d0, then restores saved registers from the stack, then returns.
- `compute_xor_checksum_longwords`: XORs every longword in a block together, using a count derived from the input length, and returns the combined result with alternating bits masked.
- `frag_movem_move_moveq_cmpa_bne_movea_br`: Short code fragment that saves registers on the stack, then copies d0 to d1, then loads 0 into d0, then compares a1 with 0, then branches if the last result was not zero, then loads 1 into d3, then compares a3 with an address, then branches if the last result was not zero, then copies a3 to a0, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies a2 to a0, then jumps to another point in the code.
- `compute_scaled_value_and_store`: Clears d3, copies a1 to a0, multiplies d1 by 6144 then divides by 512, loads 12 into d2, sets a1 to the address of a global variable at absolute address 6696, calls another routine, stores the resulting byte into a global variable at absolute address 2464, restores registers from the stack, raises the interrupt priority, and returns.
- `frag_movem_link_cmp_bne_bsr_bra`: Short code fragment that saves registers on the stack, then creates a stack frame in a6, then compares d3 with 3, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `write_sectors_from_source`: Stores parameters (track/sector flags, source offset, byte count, destination pointer) into local frame variables, then loops writing data in chunks of up to 11 sectors per iteration.
- `concatenate_d0_and_a6_word`: Calls another routine, then returns a 64-bit value whose upper long word is d0 and whose lower long word is the long word read from the address 4 bytes past a6.
- `probe_three_drive_units_3dgalax`: Initializes a mask in d5, probes three selected drive lines, sets each corresponding bit when the serial result is negative, and returns the mask in d0.
- `frag_moveq_bsr_addx_dbra_rts`: Short code fragment that loads 31 into d3, then loads 0 into d0, then calls another routine, then adds d2 and the extend flag to d2, then adds d0 and the extend flag to d0, then loops back while counting down d3, then returns.
- `frag_moveq_bclr_move_btst_seq_bset_rts`: Short code fragment that loads 255 into d1, then clears bit d4 of d1, then copies d1 to a fixed memory address, then tests bit 5 of a fixed memory address, then sets d2 if the last result was zero, then sets bit d4 of d1, then copies d1 to a fixed memory address, then returns.
- `write_disk_sector_with_retry`: Loops up to two times attempting to write disk sectors: it writes an 8-byte header (magic value and size) at offset 1024 of a buffer, then calls subroutines to format the header and perform DMA reads/writes for data sectors indexed by multiplying a sector number by 1088.
- `configure_disk_dma`: Initializes disk DMA control registers and path/length parameters, then loops to poll a status flag while managing a counter, writing specific values to hardware registers to enable DMA channels and check joystick or disk status.
- `loop_write_memory_block`: Loops a fixed number of times, writing a constant word to a memory address and calling other routines.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_and_update_frame_counters`: Calls another routine and exits with code 27 if it fails or if d1 does not match a word at offset minus 18 from a6.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_disk_sector_entry`: Loads a base pointer from offset minus 24 of a6, adds 1024 to it, then indexes into an array using a counter at offset minus 8 multiplied by 1088.
- `verify_sector_and_advance_counter`: Computes a checksum over 1024 bytes at offset 64 of the structure in a5 and compares it against a second checksum computed from data at offset 56; if they differ it branches away.
- `tiny_moveq_rts_4`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `frag_move_sub_mulu_rts`: Short code fragment that copies d3 to d1, then subtracts the memory at an offset from a6 from d1, then copies 512 to d0, then multiplies d1 by d0 (unsigned), then returns.
- `frag_move_bset_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then sets bit d3 of d0, then copies d0 to the memory at an offset from a6, then adds 1 to the memory at an offset from a6, then returns.
- `frag_movea_moveq_lea_move_dbra_rts`: Short code fragment that copies a5 to a0, then loads 10 into d1, then loads 0 into d0, then loads the address of the memory at an offset from a0 into a0, then copies d0 to the memory at a0, then loops back while counting down d1, then returns.
- `extract_high_byte_pair`: Calls another routine to get a 32-bit value from the structure at offset 8 of a5, splits its bytes into the low word, the second byte and the upper word fields in d1 to d3, and sets the condition codes from comparing the upper byte to 255.
- `frag_move_andi_add_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with an address, then masks d1 with an address, then adds d0 to d0, then merges d1 into d0, then returns.
- `frag_bsr_move_lea_cmp_rts`: Short code fragment that calls another routine, then copies d0 to the stack, then loads the address of the memory at an offset from a5 into a0, then calls another routine, then compares d0 with the top of the stack, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_lsr_subq_moveq_eor_dbra_andi`: Short code fragment that copies d2 to the stack, then shifts d1 right by 2, then subtracts 1 from d1, then loads 0 into d0, then copies the memory at a0 (advancing a0) to d2, then exclusive-ors d2 into d0, then loops back while counting down d1, then copies the top of the stack to d2, then masks d0 with an address, then returns.
- `fill_memory_pattern`: Fills a block with an alternating-bit pattern, writing backwards from the end.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `decode_512_byte_sector_3dgalax`: Combines alternating bits from two source halves separated by 512 bytes into 128 destination longwords while preserving d0 through d3 and a0 through a2.
- `loop_clear_flag_bitwise_mix`: Derives a loop count from d0 shifted right by two, calls two routines on each pass until the counter wraps past zero, calls the same two routines once more, and returns with d0 and d1 unchanged.
- `frag_move_lsr_bsr`: Short code fragment that copies d0 to the stack, then shifts d0 right by 1, then calls another routine, then copies the top of the stack to d0, then calls another routine.
- `frag_move_btst_bne_bset_bra`: Short code fragment that copies the memory at a0 to d0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was not zero, then tests bit 6 of d0, then branches if the last result was not zero, then sets bit 7 of d0, then jumps to another point in the code.
- `frag_bclr_move_rts`: Short code fragment that clears bit 7 of d0, then copies d0 to the memory at a0, then returns.
- `bitwise_mix_store_word`: Combines a 16-bit input word with a mask derived from its own low bits, optionally clears bit 15 depending on a flag byte located before the output pointer, and stores the resulting word through that pointer.
- `start_disk_dma_read_3dgalax`: Programs disk DMA, encoding, synchronization, source pointer, and interrupt registers, halves d0, sets its start bit, writes disk length twice, and returns.
- `frag_lea_move_bsr_btst_bne_moveq_bra`: Short code fragment that loads the address of a fixed memory address into a1, then copies 2500 to d0, then calls another routine, then tests bit 1 of the memory at an offset from a1, then branches if the last result was not zero, then calls another routine, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `frag_moveq_move_tst_rts`: Short code fragment that loads 0 into d0, then copies 2 to a fixed memory address, then copies 16384 to a fixed memory address, then tests d0, then returns.
- `frag_move_tst_bpl`: Short code fragment that copies 1024 to a fixed memory address, then tests the memory at an offset from a6, then branches if the last result was not negative.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `frag_move_addq_bclr_bset_rts`: Short code fragment that copies d1 to a fixed memory address, then copies the memory at an offset from a6 to d0, then adds 3 to d0, then clears bit d0 of d1, then copies d1 to a fixed memory address, then sets bit d0 of d1, then copies d1 to a fixed memory address, then returns.
- `frag_moveq_move_bclr_bsr_bra`: Short code fragment that loads 255 into d1, then copies d1 to a fixed memory address, then clears bit 7 of d1, then calls another routine, then copies 200 to d0, then jumps to another point in the code.
- `update_table_entry_with_step_count`: Saves d2 and d3, reads a word from a global table indexed by a value at offset minus 36 from a6, and if the entry is negative calls another routine that may return early.
- `frag_movem_moveq_btst_beq_bsr_dbra_bra`: Short code fragment that saves registers on the stack, then loads 85 into d2, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then loads 3 into d0, then loads 255 into d1, then calls another routine, then loops back while counting down d2, then loads 30 into d0, then jumps to another point in the code.
- `frag_move_add_lea_clr_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then adds d0 to d0, then loads the address of a location in the code into a0, then clears an indexed entry from a0, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `pulse_disk_drive_motor_relay`: Calls another routine to read a byte into d0, checks if d1 is non-negative, then clears bit 1 of d0 and writes it to the CIAB port B data register at absolute address an address.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then returns.
- `mask_input_byte`: Builds a byte from the CIAB port B register, clears one bit selected by a word stored 36 bytes before a6, optionally clears bit 2 when a table entry is odd, and returns that byte combined with the high word of d0 and the low word of d1.
- `frag_bsr_btst_bne_subq_rts`: Short code fragment that calls another routine, then tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_subq_beq`: Short code fragment that tests bit 0 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was zero.
- `frag_move_rts`: Short code fragment that copies 8 to a fixed memory address, then copies 204 to a fixed memory address, then copies 2 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra`: Short code fragment that jumps to another point in the code.
