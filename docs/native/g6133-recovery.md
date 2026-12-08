# Game 6133 (cloud kingdoms (1990)(millennium)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06133). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 35 raw-word lines |
| Functions named and described | pass, 74 of 74 named (0 author symbols), 74 of 74 described (32 by rule, 20 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 25 of 25 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 61440 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1096 of 1096 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 17393 |
| code | 3816 |
| data | 782630 |
| padding | 1 |
| unused | 97280 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Cloud Kingdoms (1990)(Millennium).adf:bootblock | 1 | 33 | 1 |
| logged disk load from Cloud Kingdoms (1990)(Millennium).adf boot-block load | 1 | 85 | 2 |
| logged disk load from Cloud Kingdoms (1990)(Millennium).adf boot-block load | 1 | 976 | 70 |
| Cloud Kingdoms (1990)(Millennium).adf bytes 304640-306688 (code never loaded by a reference run) | 1 | 0 | 0 |
| Cloud Kingdoms (1990)(Millennium).adf bytes 427008-431616 (code never loaded by a reference run) | 1 | 2 | 1 |
| Cloud Kingdoms (1990)(Millennium).adf bytes 432640-487424 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: custom-format (non-DOS) disk, 1550 non-empty blocks: matched against track-loaded segments
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: the boot block reads 11264 bytes from disk offset 33792 to an address (found statically); recovered as a unit
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: the boot block reads 10240 bytes from disk offset 51200 to an address (found statically); recovered as a unit
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: bytes 304640-306688 look like code no run loaded: recovered position-independently (load address unknown)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: bytes 427008-431616 look like code no run loaded: recovered position-independently (load address unknown)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: bytes 432640-487424 look like code no run loaded: recovered position-independently (load address unknown)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: 5 logged loads cover 82944 bytes of the image
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 120-120 (bytes 61440-61952) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.08)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 138-353 (bytes 70656-181248) outside the filesystem hold data, not code (opcode density 0.025, entropy 4.70)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 355-372 (bytes 181760-190976) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.36)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 375-384 (bytes 192000-197120) outside the filesystem hold data, not code (opcode density 0.022, entropy 4.84)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 387-388 (bytes 198144-199168) outside the filesystem hold data, not code (opcode density 0.049, entropy 4.26)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 391-391 (bytes 200192-200704) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 407-457 (bytes 208384-234496) outside the filesystem hold data, not code (opcode density 0.038, entropy 5.86)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 470-558 (bytes 240640-286208) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.31)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 570-593 (bytes 291840-304128) outside the filesystem hold data, not code (opcode density 0.007, entropy 3.46)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 600-603 (bytes 307200-309248) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.11)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 605-833 (bytes 309760-427008) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.71)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 992-1056 (bytes 507904-541184) outside the filesystem hold data, not code (opcode density 0.001, entropy 4.14)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 1060-1440 (bytes 542720-737792) outside the filesystem hold data, not code (opcode density 0.002, entropy 4.75)
- cloud kingdoms (1990)(millennium)/Cloud Kingdoms (1990)(Millennium).adf: blocks 1490-1698 (bytes 762880-869888) outside the filesystem hold data, not code (opcode density 0.005, entropy 6.75)
- 3 never-loaded region(s), 61440 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 54272 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Cloud Kingdoms (1990)(Millennium).adf:bootblock

- `load_and_launch_chip_program`: Sets up an IORequest structure in a1 and calls the DoIO vector to load a program from device address 11264 into chip memory at a fixed address, then issues a second DoIO command with type 9.

### logged disk load from Cloud Kingdoms (1990)(Millennium).adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### logged disk load from Cloud Kingdoms (1990)(Millennium).adf boot-block load

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `read_disk_track_sectors`: Saves registers, computes a sector count by dividing a 16-bit argument by 11, derives a track number from the upper bits of d0, then loops calling a disk-read routine to transfer data into a buffer pointed to by a0, advancing the pointer and adjusting counters until all sectors are read or an error occurs.
- `fetch_offset_long_word`: Retrieves a 32-bit value from a memory location offset by four bytes from a pointer held in a register.
- `initialize_game_loop_state`: Clears three 16-bit counters in the frame, loops up to 4 times checking CIA-A port A bit 2 for a fire-button press, initializes object data at offset 1024 with a pattern longword and a word value, calls multiple subroutines to set up map tiles, and invokes a disk-read routine before repeating.
- `retry_disk_read_with_delay`: Loops up to 5 times attempting a disk read by calling subroutines for motor settling and data transfer.
- `frag_moveq_lea_move_bsr_bne_beq_dbra_br`: Short code fragment that loads 10 into d2, then loads the address of the memory at an offset from a5 into a0, then copies 64 to d0, then calls another routine (2 times in a row), then branches if the last result was not zero, then calls another routine, then branches if the last result was zero, then loops back while counting down d2, then jumps to another point in the code.
- `validate_disk_sector_parameters`: Calls another routine and checks its result; if zero, it compares d1 against a word at offset -18 from a6, verifies that d2 is less than 11 and d3 is at most 11.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 24 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 27 into d0, then returns.
- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 25 into d0, then returns.
- `update_object_map_position`: Computes an object pointer by indexing into a base table with a stride of 1088 bytes, calls a setup routine, checks bit 1 of a flags byte for early exit, compares coordinate fields from the structure at a6 against values in the object data, and branches to various subroutines for tile copying or map updates based on those comparisons.
- `process_object_tile_data`: Calls multiple subroutines to compare and process tile or map data at offsets within an object structure in a5, checks bit 1 of a flags byte at a4+1 for early exit, increments a counter at offset -8 from a6, and compares it against 11 before returning zero.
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
- `configure_cia_timer_registers`: Writes value 8 to the CIA-A control register A, writes 204 to the timer A high byte, and writes 2 to the timer A low byte, then returns.
- `copy_code_to_chip_and_jump`: Sets the stack pointer to chip memory at a fixed address, raises the interrupt priority level to 7 via the status register, disables all interrupts by writing 32767 to INTENA, INTREQ, and DMACON.
- `frag_movea_move_subq_dbra_jmp`: Short code fragment that copies 2048 to a0, then copies 32768 to a1, then copies d7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 240 to a fixed memory address, then calls another routine, then jumps to another point in the code.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `load_disk_files_and_jump`: Stores 15 into two global word variables, then calls a disk-read routine three times with different track, sector, and buffer parameters to load data into chip memory at addresses a fixed address, a fixed address, and a fixed address; if all three loads succeed it jumps indirectly through a function pointer stored at address a fixed address.
- `frag_move_subq_bra`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then subtracts 1 from d0, then jumps to another point in the code.
- `initialize_chip_and_call_init_routines`: Loads the Custom chip base into a6, calls three subroutines via absolute addresses, then raises the interrupt priority to 7 and disables all interrupts by writing 32767 to INTENA, INTREQ, and DMACON. It reads a long from a fixed address at 37860 and writes it to six consecutive global variable slots (offsets 100 through 120), then calls four more subroutines before restoring INTENA to 49152 and DMACON to 34304.
- `frag_lea_asl_adda_move_swap_rts`: Short code fragment that loads the address of a fixed memory address into a1, then shifts d0 left by 3, then adds d0 to a1, then copies a0 to d1, then copies d1 to the memory at an offset from a1, then swaps the halves of d1, then copies d1 to the memory at a1, then returns.
- `pack_overflow_flags_into_word`: Clears d2, shifts d7 left by 8 bits into d1 and sets bit 2 of d2 if a carry occurred.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a6, then copies 32 to the memory at an offset from a6 (2 times in a row), then copies 16 to the memory at an offset from a6 (2 times in a row), then copies 38138 to a fixed memory address, then copies 32784 to the memory at an offset from a6, then copies 32800 to the memory at an offset from a6, then returns.
- `frag_add_cmp_bhi_rts`: Short code fragment that adds a location in the code to d0, then compares d0 with a location in the code, then branches if the comparison was higher (unsigned), then returns.
- `frag_add_cmp_bhi_rts_2`: Short code fragment that adds a location in the code to d0, then compares d0 with a location in the code, then branches if the comparison was higher (unsigned), then returns.
- `dispatch_interrupt_handler_table`: Saves all registers, reads INTREQR and tests bit 4 to choose between two branches.
- `setup_display_and_coppper`: Disables DMA by writing 384 to DMACON, then programs BPLCON0 to 16896, clears BPLCON1 and BPLCON2, sets BPL1MOD and BPL2MOD to 134, configures DDFSTOP to 208, DIWSTRT to 15233, and DIWSTOP to 961.
- `copy_longs_to_color_registers`: Saves a1, loads the address of COLOR00 (a fixed address) into a1, then copies 8 consecutive longwords from the source buffer in a0 directly into the color register block starting at COLOR00 through offset 28.
- `copy_words_to_sprite_table`: Saves d0, calls another routine with d0 set to 1, then restores d0.
- `copy_words_to_global_table`: Calls a routine with d0 set to 1, then copies 16 consecutive 16-bit words from the buffer pointed to by a0 into a global table starting at a fixed address, advancing the destination pointer by 4 bytes after each word.
- `frag_movea_moveq_move_dbra_rts`: Short code fragment that copies a fixed memory address to a1, then loads 0 into d0, then copies 719 to d1, then copies d0 to the memory at a1 (advancing a1) (4 times in a row), then loops back while counting down d1, then returns.
- `clear_chip_memory_block`: Writes zero as a longword eight times per iteration in a loop controlled by a counter of 1755 (1759), clearing a contiguous block of chip memory starting at address a fixed address.
- `frag_movem_exg_rts`: Short code fragment that saves registers on the stack, then copies several registers to or from memory, then exchanges d0 and d1, then copies several registers to or from memory, then restores saved registers from the stack, then returns.
- `frag_move_moveq_jsr_lea_dbra_rts`: Short code fragment that copies d0 to the stack, then loads 1 into d0, then calls another routine, then copies the top of the stack to d0, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 16 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `fill_table_with_return_value`: Sets bits in the hardware register pointed to by a6, calls a routine, then fills 16 consecutive longwords of a global table with the returned value using a loop that decrements a counter from 16.
- `frag_move_lea_dbra_rts`: Short code fragment that copies the top of the stack to d0, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then copies 16 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `fill_second_table_with_result`: Sets bits in the hardware register pointed to by a6, calls a routine, then fills 16 consecutive longwords of a different global table with the returned value using a loop that decrements a counter from 16.

### Cloud Kingdoms (1990)(Millennium).adf bytes 427008-431616 (code never loaded by a reference run)

- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then returns.
