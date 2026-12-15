# Game 5083 (Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05083). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910160 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 85 of 85 named (0 author symbols), 85 of 85 described (42 by rule, 28 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 592 of 592 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1357 of 1357 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 9141 |
| code | 5692 |
| data | 895323 |
| padding | 4 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf:bootblock | 1 | 42 | 1 |
| logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf boot-block load | 1 | 163 | 3 |
| logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1152 | 81 |

## Cases handled

- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 284 of the 601 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 90)
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf: the boot block reads 512 bytes from disk offset 196608 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf: the boot block reads 2048 bytes from disk offset 454144 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf: the boot block reads 5632 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 120977 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120977 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 396 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf: 3 logged loads cover 8192 bytes of the image
- 3 packed track region(s), 891904 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf:bootblock

- `boot_load_chip_programs`: Displays a fading color pattern by writing to the color register while waiting for the vertical retrace, then disables DMA and loads three chip memory blocks via three disk read operations before jumping to the loaded program at address a fixed address.

### logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway].adf boot-block load

- `decode_rle_compressed_data`: Decodes RLE-compressed data by reading bit flags from memory via a helper routine, using them to select literal bytes or back-reference offsets into a working buffer at a fixed address, and writing decoded output bytes through a pointer.
- `fetch_byte_and_extend_sign`: Reads a longword from the address in a0 with pre-decrement, stores the low byte into d7 and writes that value as a word to the pointer in a5.
- `count_set_bits_in_word`: Shifts the 32-bit value in d0 right one bit at a time for d1+1 iterations, calling another routine to fetch a new value from memory whenever d0 becomes zero, and accumulates the count of set bits into d2 via addx.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_launch`: Clears chip memory, configures custom registers for display mode, initializes subsystems via subroutine calls, loads a coprocessor command stream, then copies a code block to fast RAM and jumps to it.
- `store_table_address_globally`: Loads the address of a table at offset 27 from the program counter into a0, then stores that pointer into a global variable.
- `frag_nop_move_lea_jmp`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies 32767 to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then copies a0 to the user stack pointer, then loads the address of a fixed memory address into a7, then jumps to another point in the code.
- `write_blitter_command_words`: Tests bit 0 of a global flag byte and if set writes several specific constant words to consecutive addresses in a table starting at an absolute address, then unconditionally writes two more values from another global byte into nearby locations.
- `frag_bsr_lea_move_jsr_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies 883 to d0, then copies 2048 to d7, then calls another routine (2 times in a row), then returns.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 299 to d0, then copies 37888 to d7, then calls another routine, then returns.
- `copy_data_and_jump_to_vector`: Calls two subroutines with different source addresses and parameters, then copies 4032 longwords in a loop from chip RAM at address 60000 to the stack area starting at offset 100 of a2.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `poll_disk_with_timeout_2`: Sets bit 2 in the CIAB port B register, then calls two subroutines.
- `poll_disk_with_timeout`: Sets bit 2 in the CIAB port B register, then enters a loop that calls two subroutines and decrements a counter by 2 each iteration.
- `frag_clr_eori_btst_beq_bsr_bra`: Short code fragment that clears d3, then exclusive-ors 4 into a fixed memory address, then tests bit 2 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_dma_channels`: Sets up multiple hardware registers related to disk and DMA control, including enabling specific DMA channels and configuring data transfer parameters.
- `frag_move_nop_dbra_rts`: Short code fragment that copies 125 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then copies 117 to a fixed memory address, then copies 45056 to d6, then loops back while counting down d6, then returns.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (bclr.b) and then falls through into the code that follows, with no return of its own.
- `frag_bclr_bset_move_dbra_bsr_rts`: Short code fragment that clears bit 0 of a fixed memory address, then sets bit 0 of a fixed memory address, then copies 7096 to d6, then loops back while counting down d6, then calls another routine, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of a fixed memory address, then branches if the last result was not zero, then returns.
- `frag_btst_beq_bset_bsr_bra`: Short code fragment that tests bit 4 of a fixed memory address, then branches if the last result was zero, then sets bit 1 of a fixed memory address, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `decode_data_block_checksum_match`: Scans a table at chip RAM address a fixed address for two consecutive words equal to 17545, then extracts and combines bits masked with 85 from bytes at offsets 2 and 6 of the matching entry, comparing the result against d3.
- `frag_clr_cmpa_bne`: Short code fragment that clears the memory at a0 (advancing a0), then compares a1 with a0, then branches if the last result was not zero.
- `frag_move_jmp`: Short code fragment that copies 384 to a fixed memory address, then jumps to another point in the code.
- `frag_bsr_lea_addq_jmp`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a1, then calls another routine, then adds 1 to a fixed memory address, then calls another routine (2 times in a row), then jumps to the address in a0.
- `frag_moveq_lea_move_add_dbra_movea_rts`: Short code fragment that loads 0 into d1, then loads the address of a location in the code into a1, then copies 357 to d0, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d0, then copies d1 to a0, then returns.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_btst_move_rol_not_dbra_rts`: Short code fragment that tests bit d0 of d0, then copies 507 to d0, then copies the memory at a6 to d1, then rotates d1 left by 2, then inverts d1, then copies d1 to the memory at a6 (advancing a6), then loops back while counting down d0, then returns.
- `frag_move_lea_jsr_bsr_jmp`: Short code fragment that copies 384 to a fixed memory address, then loads the address of a fixed memory address into a7, then calls another routine (6 times in a row), then jumps to another point in the code.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `compare_strings_at_addresses`: Loads an absolute address into a2 and tests the word there; if zero it branches away.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a2 into a2, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then returns.
- `frag_moveq_st_bclr_rts`: Short code fragment that loads 3 into d0, then sets a fixed memory address to all ones, then clears bit d0 of a fixed memory address, then returns.
- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `adjust_disk_motor_direction`: Saves registers d0 through d2 on the stack and tests d0; if zero it branches to an alternate path.
- `frag_clr_bset_btst_beq_bsr_bra`: Short code fragment that clears a fixed memory address, then sets bit 1 of a fixed memory address, then sets bit 2 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `read_disk_sector_data`: Clears bit 2 of CIAB port B, checks a global flag, and if clear sets bit 2 and programs disk DMA registers including DSKLEN to 98C1 and DMACON to 8210.
- `frag_move_cmp_beq_bne_bra`: Short code fragment that copies 43690 to d1, then compares d1 with the memory at a0, then branches if the last result was zero, then copies 21845 to d1, then compares d1 with the memory at a0, then branches if the last result was not zero, then compares d1 with the memory at a0 (advancing a0), then branches if the last result was zero, then jumps to another point in the code.
- `copy_decoded_disk_sector_bytes`: Compares a track number in d0 against a global variable; if different it calls two other routines to update motor state and reload the disk.
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_swap_rts`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies a fixed memory address to d0, then copies 33664 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `seek_disk_track_and_enable_dma`: Clears a global word, calls a subroutine, then seeks to track 80 head 1 using a buffer address.
- `frag_bsr_move_dbra_jmp`: Short code fragment that calls another routine, then copies 5 to d0, then copies 3840 to a fixed memory address, then calls another routine, then copies 4095 to a fixed memory address, then calls another routine, then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 65535 to d1, then pauses for one no-operation step, then loops back while counting down d1, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `dispatch_custom_interrupts`: Checks whether custom interrupts are enabled by reading INTENAR, then reads INTREQR to identify the active interrupt source.
- `build_coprocessor_command_stream`: Writes a sequence of command words to a buffer at absolute address 43618, starting with six pairs of opcode and data words from global values.
- `configure_blit_for_sprite`: Computes a chip RAM source address by multiplying a stride constant of 50 by a row index and adding a column offset, determines the blit width and direction flags from coordinate differences, waits until the DMA is free by polling DMACONR bit 6, then programs BLTCON0, BLTCON1, BLTCPTH, BLTDPTH, BLTAMOD, BLTBMOD, BLTSIZE, and other Blitter registers to perform a filled rectangle copy.
- `project_sprite_vertices`: Reads three source coordinates per vertex from a structure pointed to by a global pointer, builds a 3D rotation matrix from precomputed sine/cosine values stored in globals via two helper calls, then applies the matrix to project each vertex onto screen coordinates at fixed offsets (210 and 110) and writes the results into an output buffer using a loop.
- `compare_and_process_coordinate_pairs`: Loads a pointer from a global variable, reads a count at offset 2, then iterates over pairs of 16-bit coordinates from a sub-array.
- `frag_lea_add_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then returns.
- `frag_lea_add_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then returns.
- `advance_counters_and_cycle_phases`: Adds three speed values from a data block to three global counters, resetting each to zero when it reaches 360.
- `decrement_phase_timer_and_adjust`: Decrements a global timer by one each call; when it reaches zero the timer reloads with 5.
- `frag_lea_move_asr_tst_bne_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 450 to d1, then copies the memory at a0 to d0, then shifts d0 right by 8, then tests d0, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `configure_blt_and_start_dma`: Sets up the Amiga blitter by writing control register BLTCON0 with 496, clearing BLTCON1, loading a source address from a0 into BLTAPTH and a destination address from a global variable into BLTDPTH, zeroing BLTADAT and BLTDMOD, setting first and last word masks to 65535, and writing 16022 to BLTSIZE to start the transfer.
- `read_mouse_port_and_accumulate`: Reads the X and Y movement bytes from the mouse port at JOY0DAT, computes the signed delta from stored previous values, and adds each delta to a global accumulator.
- `copy_tile_data_and_handle_input`: Reads a global index, right-shifts it by 4 to select one of eight tile groups, copies an 8-by-11 block of words from a source table into a working buffer, then copies 11 words from another table into the selected group's slot.
- `frag_btst_beq_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_bsr_bset_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then sets bit 1 of a fixed memory address, then returns.
- `frag_lea_bsr_bclr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then clears bit 1 of a fixed memory address, then returns.
- `frag_btst_beq_rts_2`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_bsr_bset_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then sets bit 2 of a fixed memory address, then returns.
- `frag_lea_bsr_bclr_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then clears bit 2 of a fixed memory address, then returns.
- `frag_btst_beq_rts_3`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_bsr_bset_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then sets bit 3 of a fixed memory address, then returns.
- `frag_lea_bsr_bclr_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then clears bit 3 of a fixed memory address, then returns.
- `frag_btst_beq_rts_4`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_bsr_bset_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then sets bit 4 of a fixed memory address, then returns.
- `frag_lea_bsr_bclr_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then clears bit 4 of a fixed memory address, then returns.
- `frag_btst_beq_rts_5`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was zero, then tests bit 10 of a fixed memory address, then branches if the last result was zero, then returns.
- `frag_lea_bsr_bset_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then sets bit 5 of a fixed memory address, then returns.
- `frag_lea_bsr_bclr_rts_5`: Short code fragment that loads the address of a fixed memory address into a0, then calls another routine, then clears bit 5 of a fixed memory address, then returns.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (btst.l) and then falls through into the code that follows, with no return of its own.
- `parse_records_and_call_handler`: Reads three bytes from the buffer in a0 as row index, column index, and a type byte.
- `copy_bytes_from_source_to_grid`: Copies 10 bytes from a source buffer at a fixed address into a destination grid in chip RAM, computing the source offset by subtracting 32 from d0 and multiplying by 128, and the destination offset by adding a row index times 50 plus a column offset to a base address.
- `decrement_counter_and_update_phase`: Decrements a global word at an absolute address by one and returns immediately if it was nonzero; otherwise subtracts 4 from a phase counter, masks it to three bits, and calls another routine when the result equals 7.
- `clear_block_and_check_flag`: Clears d0, loads an address into a1, then loops 500 times copying each byte to the previous byte position, effectively zeroing a block of memory starting at that address.
