# Game 4956 (Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04956). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 1 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 0 raw-word lines |
| Functions named and described | pass, 49 of 49 named (0 author symbols), 49 of 49 described (12 by rule, 20 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 6144 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 790 of 790 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 63763 |
| code | 2426 |
| data | 757713 |
| padding | 418 |
| unused | 76800 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf:bootblock | 1 | 45 | 1 |
| logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load | 1 | 162 | 10 |
| logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load | 1 | 145 | 14 |
| logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load | 1 | 219 | 12 |
| logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load | 1 | 219 | 12 |
| Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf bytes 6144-12288 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: custom-format (non-DOS) disk, 1605 non-empty blocks: matched against track-loaded segments
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: the boot block reads 2560 bytes from disk offset 2048 to an address (found statically); recovered as a unit
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: the boot block reads 1024 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: the boot block reads 20992 bytes from disk offset 869376 to an address (found statically); recovered as a unit
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: the boot block reads 41984 bytes from disk offset 819200 to an address (found statically); recovered as a unit
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: bytes 6144-12288 look like code no run loaded: recovered position-independently (load address unknown)
- Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Intro)[cr Flashtro][t +24 Flashtro]/Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf: 5 logged loads cover 72704 bytes of the image
- 1 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 1 packed track region(s), 750592 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf:bootblock

- `load_and_run_boot_block`: Loads two disk sectors into chip RAM via DoIO (one at address a fixed address, one at a fixed address), calls each loaded routine in turn with registers saved on the stack, then conditionally calls a third routine if the Kickstart version is 36 or later.

### logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load

- `read_disk_track_sector`: Computes a disk track and sector from coordinates in d0, d1, and d2 using multiplication by 6144 and 512 with division by 5632, then stores the resulting values to memory.
- `store_direction_and_set_motors`: Stores the upper byte of d3 at offset 1 of the direction state pointed to by a3, writes two CIA port B values (decimal 125 then decimal 117) with two NOP delays between them, and calls two subroutines.
- `set_direction_motors`: Sets or clears bits 2 and 1 of CIA port B based on comparing the new direction byte in d1 with the previously stored value at a3, then drives stepper motor pulses by calling two subroutines in a loop for the absolute difference between old and new values.
- `search_bitmask_table_for_match`: Clears bit 1 of the port at a4, then loops calling two subroutines while decrementing a counter in d5.
- `decode_bitmask_to_output_buffer`: Decodes 128 groups of four longwords from a table pointed to by a1 (offset 512 holds the first entry) using mask a fixed address, combining each pair into a shifted-or value stored to a global variable, then copies up to three bytes from that variable to the output buffer at a0 while advancing a byte counter in d7.
- `frag_bset_bsr_bclr_bra`: Short code fragment that sets bit 2 of the memory at a4, then calls another routine, then clears bit 1 of the memory at a4, then calls another routine, then jumps to another point in the code.
- `frag_move_nop_lea_add_rts`: Short code fragment that copies 253 to the memory at a4, then pauses for one no-operation step (2 times in a row), then copies 231 to the memory at a4, then loads the address of a location in the code into a3, then copies the memory at an offset from a3 to d0, then adds d0 to the memory at a3, then returns.
- `frag_clr_move_btst_beq_bclr_rts`: Short code fragment that clears the memory at an offset from a4, then copies 25 to the memory at an offset from a4, then copies 1 to the memory at an offset from a4, then tests bit 0 of the memory at an offset from a4, then branches if the last result was zero, then clears bit 0 of the memory at an offset from a4, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 5 of the memory at a5, then branches if the last result was not zero, then returns.
- `frag_bclr_bsr_bset_rts`: Short code fragment that clears bit 0 of the memory at a4, then calls another routine, then sets bit 0 of the memory at a4, then calls another routine, then returns.

### logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load

- `frag_bsr_move_lea`: Short code fragment that calls another routine, then copies d0 to a fixed memory address, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address.
- `initialize_hardware_and_copy_code`: Raises the interrupt priority to level 4, sets the stack pointer, enables all DMA channels and interrupts by writing to DMACON and INTENA, clears all pending interrupts via INTREQ, and zeroes COLOR00.
- `allocate_memory_via_exec`: Loads the Exec base from offset 4 of the supervisor pointer, then calls AllocMem requesting 4 units.
- `frag_move_andi_rts`: Short code fragment that copies an address to d0, then masks d0 with an address, then returns.
- `frag_lea_moveq_bsr_move`: Short code fragment that loads the address of a fixed memory address into a0, then loads 255 into d0, then calls another routine, then loads the address of a fixed memory address into a0, then copies a0 to the stack, then loads 0 into d0.
- `dispatch_command_and_reset_disk`: Tests the sign of a command value in d0; if negative and equal to minus one, it clears a global word, calls a setup routine, sets bit 1 at offset 256 from a2, waits for bit 4 of CIAA_PRA to clear by polling in a loop, then loads a message table pointer into a0 with d0, d1, and d2 set to 1, 0, and 0 respectively and calls another routine.
- `load_table_entry_and_call`: Shifts register d0 left by 3 to compute an index into a local table of 8-byte entries, then reads two bytes, sign-extends the second byte into d1, reads a word into d2, and pushes a longword from the table onto the stack.
- `frag_cmpi_beq_jsr_movem_rts`: Short code fragment that compares a fixed memory address with an address, then branches if the last result was zero, then calls another routine, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_ori_andi_rts`: Short code fragment that merges 136 into the memory at an offset from a2, then masks the memory at an offset from a2 with 247, then returns.
- `set_hardware_registers`: Clears and then sets bit 0 of a byte at an offset of 256 from a pointer, writes two bytes to offsets 1024 and 1280 from that pointer, and then waits in a loop until bit 0 of a byte at offset 2304 is set.
- `deinterleave_bit_packed_data_block`: Multiplies register d1 by 1028 to index into a table via a PC-relative base, then loops 128 times reading pairs of longwords.
- `frag_lea_bsr_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then calls another routine, then jumps to another point in the code.
- `frag_move_andi_beq_rts`: Short code fragment that copies a location in the code to the memory at an offset from a1, then copies 38940 to the memory at an offset from a1 (2 times in a row), then copies the memory at an offset from a1 to d4, then masks d4 with 2, then branches if the last result was zero, then copies d4 to the memory at an offset from a1, then copies 16384 to the memory at an offset from a1, then returns.
- `configure_disk_drive_hardware`: Sets up CIA and Custom chip registers for floppy disk operation: writes to CIAB_PRA, modifies CIAB_CRA bits, clears CIAB_ICR, toggles ADKCON through two values, enables DMA audio channels via DMACON, and sets DSKSYNC. Then it tests bit 5 of CIAA_PRA (the disk write-protect or ready line) and branches if that bit is set, otherwise returns.

### logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load

- `copy_decompressed_data_and_fill_gap`: Copies a block of bytes from a source pointer to a destination pointer, aligning both to word boundaries by incrementing if odd, then copies 32 bytes at a time in a backward loop until the source region is exhausted.
- `initialize_decompression_state_and_tables`: Reads a two-byte value from the source pointer in a3 into d6, sets d7 to zero and d1 to 2, then calls helper routines to build three length tables at offsets 0, 128, and 256 from the output buffer in a2.
- `decompress_data_block_loop`: Loops over blocks controlled by a counter in d4, calling a length routine for offsets 128 and 256 from a2 to determine copy sizes.
- `extract_flag_bit_from_table`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (moveq, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_and_sub_bge_bsr_lsr_rts`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `decode_and_fill_table`: The routine reads a count, fills a buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.
- `build_stack_jump_table_and_dispatch`: Reads a longword from a PC-relative offset to adjust the frame pointer in a5, then pushes 10 words from a local table onto the stack below the current frame pointer using a DBRA loop.
- `restore_registers_from_stack`: Moves the value in d1 to a location on the stack, restores d0-d7 and a0-a7 from the stack, and returns.
- `frag_clr_dbra_move_movem_lea_rts`: Short code fragment that clears the memory at a6 (advancing a6), then loops back while counting down d0, then copies a5 to the memory at an offset from a7, then copies several registers to or from memory, then loads the address of the memory at an offset from a7 into a7, then returns.

### logged disk load from Simpsons, The - Bart vs. The Space Mutants (1991)(Ocean)(Disk 1 of 2)(Intro)[cr Flashtro][t +24 Flashtro].adf boot-block load

- `copy_decompressed_data_and_fill_gap_2`: Copies a block of bytes from a source pointer to a destination pointer, aligning both to word boundaries by incrementing if odd, then copies in 32-byte chunks using register pairs until the source end is reached.
- `init_decompressor_tables`: Reads a 16-bit value from offset one of a3, rotates it left by eight bits and ORs in the low byte at offset zero to form a mask in d6.
- `decode_compressed_data_block`: Decodes compressed data by reading length and offset tokens from the source via a helper subroutine, copying literal bytes or XOR-decoding runs using a rotating mask in d5.
- `extract_flag_bit_from_table_2`: Scans a table of word pairs until a condition on a global mask is met, then reads a byte from a table entry and uses it as an index into a global mask to extract a bit, calling another routine if a borrow condition is detected.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs two instructions (moveq, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_and_sub_bge_bsr_lsr_rts_2`: Short code fragment that masks d0 with d6, then subtracts d1 from d7, then branches if the comparison was greater or equal, then calls another routine, then shifts d6 right by d1, then returns.
- `refill_bit_buffer_from_a3_stream_2`: Adds d1 back into d7, shifts d6 right by d7, swaps d6, advances a3 by four and loads two bytes backwards into d6 with a byte swap, then resets d7 to sixteen minus d1.
- `frag_moveq_lsl_move_dbra_rts_2`: Short code fragment that loads 3 into d1, then shifts d0 left by 8, then copies the memory at a0 (advancing a0) to d0, then loops back while counting down d1, then returns.
- `decode_and_fill_table_2`: The routine reads a count, fills a buffer from another routine, then iterates over a stack buffer and a table, writing bit masks and derived values into table entries based on matching bytes.
- `build_stack_frame_and_jump`: Adjusts a5 by subtracting a global pointer, allocates 288 bytes on the stack in a7, pushes ten words from a table onto the new stack frame, then computes an offset and tail-jumps to another routine via the first pushed value.
- `restore_registers_from_stack_2`: Moves the value in d1 to a location on the stack, restores d0-d7 and a0-a7 from the stack, and returns.
- `frag_clr_dbra_move_movem_lea_rts_2`: Short code fragment that clears the memory at a6 (advancing a6), then loops back while counting down d0, then copies a5 to the memory at an offset from a7, then copies several registers to or from memory, then loads the address of the memory at an offset from a7 into a7, then returns.
