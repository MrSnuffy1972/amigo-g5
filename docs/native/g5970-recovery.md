# Game 5970 (hero quest (1991)(gremlin)[cr]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05970). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (903392 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 66 of 66 named (0 author symbols), 66 of 66 described (24 by rule, 9 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 16 of 16 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 211020 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 880 of 880 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7913 |
| code | 6172 |
| data | 829403 |
| unused | 59904 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Hero Quest (1991)(Gremlin)[cr].adf:bootblock | 1 | 171 | 15 |
| logged disk load from Hero Quest (1991)(Gremlin)[cr].adf boot-block load | 1 | 94 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 607 | 48 |
| Hero Quest (1991)(Gremlin)[cr].adf bytes 383488-384000 (code never loaded by a reference run) | 1 | 8 | 1 |
| Hero Quest (1991)(Gremlin)[cr].adf:blocks 1273-1506 (bytes 651776-771584)#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: custom-format (non-DOS) disk, 1641 non-empty blocks: matched against track-loaded segments
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: the boot block reads 8192 bytes from disk offset 889856 to an address (found statically); recovered as a unit
- runtime segment an address: 16 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: bytes 383488-384000 look like code no run loaded: recovered position-independently (load address unknown)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: 2 logged loads cover 8704 bytes of the image
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: 6 track-loaded blocks found in recovered runtime segments and classified through them
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 2-11 (bytes 1024-6144) hold ASCII text
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 15-372 (bytes 7680-190976) outside the filesystem hold data, not code (opcode density 0.006, entropy 4.93)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 374-388 (bytes 191488-199168) outside the filesystem hold data, not code (opcode density 0.001, entropy 1.34)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 390-392 (bytes 199680-201216) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.73)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 394-402 (bytes 201728-206336) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.21)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 405-408 (bytes 207360-209408) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.18)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 411-418 (bytes 210432-214528) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.75)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 422-670 (bytes 216064-343552) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.25)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 672-681 (bytes 344064-349184) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.98)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 688-697 (bytes 352256-357376) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.80)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 704-713 (bytes 360448-365568) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.08)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 719-728 (bytes 368128-373248) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.04)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 735-744 (bytes 376320-381440) outside the filesystem hold data, not code (opcode density 0.001, entropy 2.84)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 753-753 (bytes 385536-386048) outside the filesystem hold data, not code (opcode density 0.016, entropy 1.62)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 756-792 (bytes 387072-406016) outside the filesystem hold data, not code (opcode density 0.007, entropy 2.37)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 794-1184 (bytes 406528-606720) outside the filesystem hold data, not code (opcode density 0.042, entropy 6.45)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 1202-1269 (bytes 615424-650240) hold 1 packed streams (Ice: Pack-Ice v2.0 - v2.20) found by scanning, 97% of the bytes
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 1273-1506 (bytes 651776-771584) hold a Ice: Pack-Ice v2.0 - v2.20 stream (119808 -> 210508 bytes)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf:blocks 1273-1506 (bytes 651776-771584)#unpacked: code-like unpacked track stream no run loaded verbatim: recovered position-independently (load address unknown)
- hero quest (1991)(gremlin)[cr]/Hero Quest (1991)(Gremlin)[cr].adf: blocks 1513-1693 (bytes 774656-867328) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.58)
- 2 never-loaded region(s), 211020 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Hero Quest (1991)(Gremlin)[cr].adf:bootblock

- `frag_bra_bsr_movea_move_dbra_jmp`: Short code fragment that jumps to another point in the code, then calls another routine, then copies an address to a1, then copies 255 to d7, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d7, then jumps to another point in the code.
- `clear_chipmem_and_boot`: Enables interrupts, sets the background color to black, clears chip memory from address 1024 for 65536 bytes, configures CIAA port A bits, calls a delay routine ten times, waits for a disk drive bit to clear, installs a copiler list pointer, then increments a global counter in a loop calling subroutines until the counter reaches two before jumping to code at address an address.
- `frag_movea_move_cmpi_bne_jmp`: Short code fragment that copies an address to a5, then copies a5 to the memory at an offset from a6, then compares the memory at an offset from a6 with 2, then branches if the last result was not zero, then copies an address to a6, then jumps to the address in a6.
- `frag_bsr_clr_bra`: Short code fragment that calls another routine, then clears the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_bsr_addq_cmpi_bne_move_btst_bra`: Short code fragment that calls another routine, then adds 1 to the memory at an offset from a6, then compares the memory at an offset from a6 with 11, then branches if the last result was not zero, then adds 1 to the memory at an offset from a6, then copies the memory at an offset from a6 to d0, then tests bit 0 of d0, then branches if the last result was not zero, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `setup_disk_dma_wait`: Clears bit 2 of the global byte at a fixed address using the joystick fire state from offset 6 of the structure in a6, then configures the disk controller by writing the sync word, pointer and control registers and polls the interrupt request register with a countdown timeout before returning or writing the disk length register on failure.
- `check_disk_signature_words`: Loads the address of a memory region into a0, stores a fixed address in d7, loads a table address into a6, then compares two consecutive 16-bit words at that region against the constant 17545; if either comparison fails it branches away, otherwise it advances a0 by 2 and branches onward.
- `frag_lea_bsr_ror_move_cmp_beq_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a1, then calls another routine, then rotates d0 right by 8, then copies the memory at an offset from a6 to d1, then compares d0 with d1, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_lea_movea_moveq_bsr_move_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a0 into a1, then copies the memory at an offset from a6 to a5, then loads 127 into d6, then calls another routine, then copies d0 to the memory at a5 (advancing a5), then loops back while counting down d6, then copies a5 to the memory at an offset from a6, then returns.
- `frag_move_and_asl_or_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a1 (advancing a1) to d1, then masks d0 with d7, then shifts d0 left by 1, then masks d1 with d7, then merges d1 into d0, then returns.
- `toggle_bit_zero_ciab_pra`: Reads the byte at offset 256 from the base in a1 (CIAA Parallel Register A), clears bit 0, writes it back, then sets bit 0 and writes it again.
- `frag_move_lsr_btst_beq_rts`: Short code fragment that copies d0 to the memory at an offset from a1, then shifts d0 right by 8, then copies d0 to the memory at an offset from a1, then tests bit 0 of the memory at an offset from a1, then branches if the last result was zero, then returns.
- `frag_move_andi_ori_rts`: Short code fragment that copies the memory at an offset from a1 to d0, then masks d0 with 192, then merges 8 into d0, then copies d0 to the memory at an offset from a1, then copies 127 to the memory at an offset from a1, then returns.
- `load_boot_disk_via_dosio`: Sets fields in an IORequest structure pointed to by a1 — io_Length to 8192, io_Data to a fixed address, and io_Amt/track buffer to a fixed address — then calls the DoIO dispatch vector at offset -456 from the exec base in a6; after three nops it reloads a1, sets command 9 (clear) with a flag of 1, calls DoIO again, loads the address of another routine into a0, and returns.

### logged disk load from Hero Quest (1991)(Gremlin)[cr].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bne_lea_movea_jmp_move_bra`: Short code fragment that branches if the last result was not zero, then loads the address of a fixed memory address into a0, then copies a0 to a1, then jumps to another point in the code, then copies 768 to a fixed memory address, then copies 0 to a fixed memory address, then jumps to another point in the code.
- `spawn_and_scroll_entity`: Validates a position against a bound of 1760, converts it to packed coordinates via division by 11, then loops calling subroutines to move the entity and advance a pointer in 512-byte steps while decrementing a remaining-distance counter.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_input_state`: Clears three 16-bit fields in a stack frame and enters a loop that runs five times.
- `poll_input_and_update_globals`: Repeatedly calls another routine and updates a global variable based on a counter and the value held in a stack slot.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_grid_position_bounds`: Calls another routine and branches away if it fails or if d1 does not match the value at offset -18 of the frame; then checks that d2 and d3 are both less than 11, decrements d3 by 1, stores it at offset -12, computes 11 minus that value into offset -10, loads 0 into d0, and returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `process_object_slot_entry`: Computes an object slot pointer by indexing into a table with stride 1084, checks a flag at offset 1088 of the slot, and calls helper routines to validate and process it.
- `compare_and_advance_object_slot`: Computes a checksum over 1024 bytes at offset 64 of the structure in a5 and compares it against another value from offset 56, branching away on mismatch; tests bit 1 of a flag byte in a4, calls helper routines to copy data into the object area using a pointer from offset -28 of the frame plus an index, then increments a counter at offset -8 and returns 0 when it reaches 11.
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
- `frag_move_rte`: Short code fragment that copies 32 to a fixed memory address, then returns from the exception.
- `reset_keyboard_via_cia`: Saves d0 and a0, reads the CIAA Interrupt Control Register twice, reads the CIAA Serial Data Register, sets bit 3 of the custom interrupt request register to trigger an interrupt, enters a loop that decrements a counter from 54 down to zero, then writes 255 to the keyboard serial data register and 0 to the CIAA Control Register A, restores registers, and returns from exception.

### Hero Quest (1991)(Gremlin)[cr].adf bytes 383488-384000 (code never loaded by a reference run)

- `frag_mulu_add_move_unlk_tst_movem_rts`: Short code fragment that multiplies d1 by 11 (unsigned), then adds the memory at an offset from a6 to d1 (2 times in a row), then copies d1 to the memory at an offset from a7, then removes the stack frame held in a6, then tests d0, then restores saved registers from the stack, then returns.
