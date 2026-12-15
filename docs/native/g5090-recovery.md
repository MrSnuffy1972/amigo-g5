# Game 5090 (Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05090). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (910160 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 5 of 5 units identical (bytes and relocations), 6 raw-word lines |
| Functions named and described | pass, 85 of 85 named (0 author symbols), 85 of 85 described (45 by rule, 28 by the local model) |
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
| Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf:bootblock | 1 | 42 | 1 |
| logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf boot-block load | 1 | 163 | 3 |
| logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf boot-block load | 1 | 0 | 0 |
| logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf boot-block load | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1152 | 81 |

## Cases handled

- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- extended reference run ignored: it does not re-execute 284 of the 601 PCs the canonical run logged (121294 PCs logged; the harness no longer reproduces the game), so its PCs and RAM are not used
- reference run failed (Karl 4 Nov 2026): run ext slid through memory (an address: 8 64 KB pages each with >= 29491 distinct PCs executed, 121294 of its 121294 PCs), a runaway, not game code; the run is not used (re-run it: pipeline.py extend regenerates ext when its RAM is moved aside)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 90)
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf: the boot block reads 512 bytes from disk offset 196608 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf: the boot block reads 2048 bytes from disk offset 454144 to an address (found statically); recovered as a unit
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf: the boot block reads 5632 bytes from disk offset 895488 to an address (found statically); recovered as a unit
- 1 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- prefix run f150 ignored: it logged 120977 PCs the canonical run never executed (not a prefix of it)
- prefix run f300 ignored: it logged 120977 PCs the canonical run never executed (not a prefix of it)
- runtime segment an address (play-lgpwide): 396 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump]/Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf: 3 logged loads cover 8192 bytes of the image
- 3 packed track region(s), 891904 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf:bootblock

- `boot_screen_and_load_game`: Displays a fading color screen effect by writing to the color register and waiting for vertical blank transitions, then disables DMA and uses three disk read commands via DoIO to load program segments into chip memory at addresses a fixed address, a fixed address, and 218 A00 before jumping to the loaded code at a fixed address.

### logged disk load from Xenophobe (1989)(MicroStyle)[cr Subway][t +2 Subway][b2 dump].adf boot-block load

- `generate_random_bit_sequence`: Generates a sequence of random bits by repeatedly calling a helper routine that fetches a random byte, then counts set bits in each word using bit-shift loops.
- `fetch_next_random_byte`: Pops a 32-bit value from the stack pointed to by a0, stores its low byte into d7 and writes that word to a global variable at a5.
- `count_set_bits_in_word`: Decrements a counter in d1 by 1, then loops that many times shifting the value in d0 right by one bit each iteration.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_and_launch`: Opens the Exec library, zeroes chip memory from chip base to chip base plus 65536 bytes, configures copper display registers for a specific screen mode, initializes subsystems via several subroutine calls, loads a file into memory and installs its code at chip address an address, then jumps to the loaded program.
- `store_pointer_and_trap`: Loads the address of a data location relative to the program counter into a0, stores that pointer into a fixed global variable at an absolute address, then executes a software trap.
- `frag_nop_move_lea_jmp`: Short code fragment that pauses for one no-operation step (2 times in a row), then copies 32767 to a fixed memory address (2 times in a row), then loads the address of a fixed memory address into a0, then copies a0 to the user stack pointer, then loads the address of a fixed memory address into a7, then jumps to another point in the code.
- `write_blitter_command_words`: Tests bit 0 of a global flag and if set writes several specific constant words to consecutive addresses in a table starting at an absolute address, then unconditionally writes two more values from another global byte into nearby locations.
- `frag_bsr_lea_move_jsr_rts`: Short code fragment that calls another routine, then loads the address of a fixed memory address into a0, then copies 883 to d0, then copies 2048 to d7, then calls another routine (2 times in a row), then returns.
- `frag_bsr_jsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_lea_move_bsr_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 299 to d0, then copies 37888 to d7, then calls another routine, then returns.
- `copy_data_and_jump_vector`: Calls two subroutines with source addresses and sizes, then copies 4032 longwords in a loop from chip RAM at address a fixed address to the stack area at offset 256 from a2 using post-increment pointers, and finally jumps through an absolute address.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `seek_disk_and_read_sector_data`: Sets bit 2 of the CIAB port B to engage the disk motor, calls two subroutines to position the head, divides a returned value by 11 to get track and sector numbers, loops calling another subroutine for each remaining step, then tests the remainder to decide whether to clear bit 2 of the CIAB port.
- `set_motor_and_poll_counter`: Sets bit 2 of the disk CIAB port, then loops by calling two subroutines each iteration while decrementing d7 by 512 and incrementing a nibble counter in d3, exiting when the counter reaches 11 or d7 becomes negative.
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
- `compare_strings_at_table`: Loads an address into a2, checks if the word there is zero and exits if so, then compares bytes from two pointers using cmpm in a loop until a mismatch or a null terminator is found.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a2 into a2, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a2 to d0, then copies the memory at an offset from a2 to d1, then returns.
- `frag_moveq_st_bclr_rts`: Short code fragment that loads 3 into d0, then sets a fixed memory address to all ones, then clears bit d0 of a fixed memory address, then returns.
- `frag_moveq_move_bclr_dbra_btst_bne`: Short code fragment that loads 3 into d0, then copies 127 to a fixed memory address, then clears bit d0 of a fixed memory address, then copies 6143 to d1, then loops back while counting down d1, then tests bit 5 of a fixed memory address, then branches if the last result was not zero, then copies a fixed memory address to d0.
- `step_disk_motor_direction`: If d0 is nonzero, clears bit 1 of the CIAB port, computes the difference between the new and old step count (both shifted right by 1), sets bit 1 if stepping in the reverse direction, then calls a sub-routine repeatedly to pulse the disk motor that many times.
- `frag_clr_bset_btst_beq_bsr_bra`: Short code fragment that clears a fixed memory address, then sets bit 1 of a fixed memory address, then sets bit 2 of a fixed memory address, then tests bit 4 of a fixed memory address, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_bclr_bsr_bset`: Short code fragment that clears bit 0 of a fixed memory address, then calls another routine, then sets bit 0 of a fixed memory address.
- `frag_move_dbra_rts`: Short code fragment that copies 3071 to d1, then loops back while counting down d1, then returns.
- `read_disk_sector_track`: Clears bit 2 of the CIAB port, configures DMA and disk registers (DMACON, DSKLEN, DSKPTH, INTREQ) for a read operation into a buffer at an absolute address, waits for the disk-ready interrupt, checks for sync marker word 17545, calls a decode subroutine, advances through 11 sectors of 1088 bytes each, and returns when all are processed.
- `frag_move_cmp_beq_bne_bra`: Short code fragment that copies 43690 to d1, then compares d1 with the memory at a0, then branches if the last result was zero, then copies 21845 to d1, then compares d1 with the memory at a0, then branches if the last result was not zero, then compares d1 with the memory at a0 (advancing a0), then branches if the last result was zero, then jumps to another point in the code.
- `copy_decoded_disk_sector_bytes`: Compares a track number in d0 against a global variable; if different it calls two other routines to update motor state and reload the disk.
- `decode_interleaved_disk_data`: Checks for a sync marker word 17545 at the address in a0, then reads two 32-bit words from offset 48 of the structure, masks each with a fixed address, shifts one left by one and ORs them together.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (ori.b) and then falls through into the code that follows, with no return of its own.
- `frag_move_swap_rts`: Short code fragment that copies an address to d0, then copies d0 to a fixed memory address, then swaps the halves of d0, then copies d0 to a fixed memory address, then copies an address to a fixed memory address, then copies a fixed memory address to d0, then copies 33664 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `retry_disk_read_with_motor_reset`: Clears a global word, calls a setup routine, then seeks to track 80 head 1 using a buffer at 7A87C. If the seek result is negative it loads a string reference from PC-relative data, clears another global, and calls a comparison routine; on failure it writes 384 to DMACON to re-enable DMA channels before returning.
- `frag_bsr_move_dbra_jmp`: Short code fragment that calls another routine, then copies 5 to d0, then copies 3840 to a fixed memory address, then calls another routine, then copies 4095 to a fixed memory address, then calls another routine, then loops back while counting down d0, then jumps to another point in the code.
- `frag_move_nop_dbra_rts_2`: Short code fragment that copies 65535 to d1, then pauses for one no-operation step, then loops back while counting down d1, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `dispatch_custom_interrupts`: Checks whether custom interrupts are enabled, reads the interrupt request register, and dispatches to the appropriate Exec interrupt vector for bits 6 (blitter), 4 (audio), or 5 (disk).
- `build_coprocessor_command_list`: Writes a sequence of copper-style command words to a buffer at an absolute address: first pairs of register-value commands using data from a global variable, then two loops that emit display-processor instruction packets (register writes with values read from source tables) iterating over counters 91 to 236 and 241 to 255, finishing with termination words.
- `configure_blit_for_sprite`: Computes a chip RAM source address by multiplying a stride constant of 50 by a row index and adding a column offset, determines the blit width and direction flags from coordinate differences, waits until the DMA is free by polling DMACONR bit 6, then programs BLTCON0, BLTCON1, BLTCPTH, BLTDPTH, BLTAMOD, BLTBMOD, BLTSIZE, and other Blitter registers to perform a filled rectangle copy.
- `project_sprite_vertices`: Reads three source coordinates per iteration, builds a 3D rotation matrix from precomputed sine/cosine values stored in globals via two helper calls, then applies the matrix to project each vertex onto screen coordinates at fixed offsets and writes the results into an output buffer using a loop.
- `compare_and_process_coordinate_pairs`: Loads a pointer from a global variable, reads a count at offset 2, then iterates over pairs of 16-bit coordinates from a sub-array.
- `frag_lea_add_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then returns.
- `frag_lea_add_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then adds d0 to d0, then copies an indexed entry from a0 to d0, then returns.
- `advance_counters_and_cycle_phases`: Adds three speed values from a data block to three global counters, resetting each to zero when it reaches 360.
- `decrement_phase_timer_and_adjust`: Decrements a global timer by one each call; when it reaches zero the timer reloads with 5.
- `frag_lea_move_asr_tst_bne_addq_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 450 to d1, then copies the memory at a0 to d0, then shifts d0 right by 8, then tests d0, then branches if the last result was not zero, then adds 1 to d0, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d1, then returns.
- `configure_blt_for_full_screen_fill`: Sets up the Amiga blitter for a full-screen fill by writing BLTCON0 to 496, BLTCON1 and BLTADAT to zero, loading source pointer from a0 and destination pointer from a global variable, setting both first- and last-word masks to 65535, BLTDMOD to zero, and starting the blit with a size of 16022 pixels.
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
- `parse_byte_pairs_and_dispatch_copy`: Reads triples of bytes from a buffer pointed to by a0: a count in d1, a value in d2, and a type byte in d0.
- `copy_char_rows_to_screen_buffer`: Copies 10 rows of character data from a source table at address 45560 into a screen buffer starting at 5E590.
- `decrement_counter_and_update_phase`: Decrements a global word at an absolute address by one and returns immediately if it was nonzero; otherwise subtracts 4 from a phase counter, masks it to three bits, and calls another routine when the result equals 7.
- `clear_block_and_check_global_flag`: Clears a byte at address 60CA0 into the preceding byte across 500 iterations using a dbra loop, then loads a pointer from a global variable and reads a byte through it.
