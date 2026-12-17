# Game 5657 (Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05657). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1805648 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 92 of 92 named (0 author symbols), 92 of 92 described (32 by rule, 20 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 359 of 359 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1024 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1346 of 1357 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 19562 |
| code | 6672 |
| data | 1679061 |
| padding | 1 |
| unused | 100352 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf:bootblock | 1 | 60 | 3 |
| logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf boot-block load | 1 | 407 | 23 |
| logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf boot-block load | 1 | 157 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 364 | 24 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 263 | 39 |
| Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf bytes 29184-30208 (code never loaded by a reference run) | 1 | 106 | 1 |

## Cases handled

- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: custom-format (non-DOS) disk, 1578 non-empty blocks: matched against track-loaded segments
- lemmings (1991)(psygnosis)(disk 2 of 2)[cr sr]/Lemmings (1991)(Psygnosis)(Disk 2 of 2)[cr SR].adf: custom-format (non-DOS) disk, 1737 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: the boot block reads 4608 bytes from disk offset 827392 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: the boot block reads 14848 bytes from disk offset 835584 to an address (found statically); recovered as a unit
- runtime segment an address: 218 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 141 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: bytes 29184-30208 look like code no run loaded: recovered position-independently (load address unknown)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: 3 logged loads cover 20480 bytes of the image
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: 7 track-loaded blocks found in recovered runtime segments and classified through them
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 2-9 (bytes 1024-5120) outside the filesystem hold data, not code (opcode density 0.002, entropy 1.53)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 11-37 (bytes 5632-19456) outside the filesystem hold data, not code (opcode density 0.029, entropy 4.29)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 40-53 (bytes 20480-27648) outside the filesystem hold data, not code (opcode density 0.033, entropy 2.76)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 63-213 (bytes 32256-109568) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.68)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 218-352 (bytes 111616-180736) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.86)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 1201-1214 (bytes 614912-622080) outside the filesystem hold data, not code (opcode density 0.045, entropy 5.00)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 1218-1218 (bytes 623616-624128) outside the filesystem hold data, not code (opcode density 0.008, entropy 3.13)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 1235-1321 (bytes 632320-676864) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.37)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 1325-1326 (bytes 678400-679424) outside the filesystem hold data, not code (opcode density 0.037, entropy 3.87)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 1331-1379 (bytes 681472-706560) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.46)
- Lemmings (1991)(Psygnosis)[cr SR][f AGA Ministry]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf: blocks 1405-1610 (bytes 719360-824832) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.97)
- lemmings (1991)(psygnosis)(disk 2 of 2)[cr sr]/Lemmings (1991)(Psygnosis)(Disk 2 of 2)[cr SR].adf: blocks 2-9 (bytes 1024-5120) outside the filesystem hold data, not code (opcode density 0.025, entropy 4.89)
- 3 packed track region(s), 1316352 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf:bootblock

- `boot_load_game_from_disk`: Calls another routine to set up an IO request for reading 4608 bytes from sector a fixed address into address a fixed address, then attempts exec.AllocMem at three decreasing sizes (chip memory) until one succeeds; on success it jumps to the loaded code at a fixed address with the allocated size as an argument, or falls through with zero arguments if all allocations fail.
- `submit_disk_io_request`: Calls another routine to set up an IO request in a1, fills fields at offsets 28 (command code 2), 36 (length 14848), 40 (address a fixed address) and 44 (buffer a fixed address), then calls exec.DoIO through the Exec base in a6 followed by another routine at a fixed address.
- `execute_trap_zero`: Invokes trap zero and returns the combined 64-bit value of the D0 and D1 registers.

### logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf boot-block load

- `dispatch_adk_disk_command`: Saves all registers, zeroes fields at offsets 0, 1, 12 and 20 of the control block in a5, saves ADKCONR into offset 22, sets offset 16 to 65535, then dispatches on a command number in d1 through a chain of decrement-and-branch tests.
- `frag_move_bra_bsr`: Short code fragment that copies 65535 to the memory at an offset from a5, then jumps to another point in the code, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `search_file_table_and_load`: Loads a pointer from offset 4 of a5 into a2, then loops through entries advancing by 16 bytes each time, comparing up to 11 bytes of a filename in a0 against the entry name at offset 16; if no match is found it advances d1 by the value at offset 12 and retries, and on a full match it calls another routine with the computed track and size parameters, then clears a word at offset 20 of a5.
- `frag_bclr_movem_rts_move_bsr_bra`: Short code fragment that clears bit d0 of the memory just below a4 (moving a4 down), then restores saved registers from the stack, then returns, then copies a0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `read_disk_sector_to_memory`: Computes a sector offset by dividing d0 by 5632, stores it in a global variable, then programs Amiga disk hardware registers (DSKSYNC, ADKCON, DMACON, DSKPTH, INTREQ, DSKLEN) to read a sector into DMA memory.
- `verify_boot_sector_checksum`: Saves registers, loads a mask of alternating bits into d7, reads a disk buffer pointer from a global variable, checks for a sync marker word, then calls another routine to read header data and computes an XOR-based checksum over 128 longwords comparing even-indexed words against odd-indexed words separated by 512 bytes.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `wait_for_disk_ready_signal`: Calls another routine then tests bit 5 of CIAA_PRA; if the bit is clear it returns immediately, otherwise execution continues into a loop that shifts and combines d2 with d3 writing results to a0, checks a counter in d6, and compares a word at a0 against constant 17545.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `step_disk_head_toward_track`: Reads CIAA_PRA bit 4 to check drive readiness, then loops calling subroutines to increment or decrement a global step counter until it matches the target track derived from d0 shifted right by one; finally sets or clears bit 2 of the CIAA_PRA register at address a fixed address based on bit 0 of the original d0.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `set_bits_and_loop`: Clears bits 1 and 0 of a byte at the address in a1, sets bit 0 of that same byte, and executes a loop that decrements d0 from 3584 to zero.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf boot-block load

- `count_trailing_zero_bits_2`: Pops a longword from the stack into d0, stores its low byte in d7, saves the stack pointer to a global variable, sets the extend flag via move to CCR, then rotates d0 right through extend one bit and returns; followed by setup code that initializes d3 to 4 and d1 to 1 before branching into another routine.
- `count_trailing_zero_bits`: Decrements d1 as a loop counter, then repeatedly shifts d0 right by one; when d0 becomes zero it calls another subroutine to fetch the next value and uses addx to accumulate carry bits into d2, returning the total count of shifted-out zero bits in d2.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `dispatch_disk_command_by_type`: Saves all registers, clears fields at offsets 0, 1, 12, 16 and 20 of the structure in a5, saves ADKCONR into offset 22, then dispatches on d1 (command type) through a chain of decrement-and-branch tests to handle disk operations including seeking a track with retries, searching a disk table for a name, or storing pointers.
- `frag_move_bra_bsr_2`: Short code fragment that copies 65535 to the memory at an offset from a5, then jumps to another point in the code, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `search_disk_table_for_name`: Iterates through a table of 16-byte entries starting at offset 16 of the structure pointed to by offset 4 in a5, comparing up to 12 bytes of each entry against a name string in a0 using byte-by-byte comparison.
- `store_pointers_and_seek_disk`: Clears a byte at the address pointed to by a4 using bclr with d0 as the bit number, restores registers d0-d1 and a1-a2 from the stack and returns; following code stores a0 and a1 into global variables at offsets 4 and 8 from a5, then calls another routine via bsr.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `read_disk_sector_to_buffer`: Divides a value by 5632, stores the quotient in a global byte, then configures Amiga disk hardware registers and reads a sector via DMA into a buffer pointed to by a0 using a pointer table indexed by the computed offset.
- `verify_and_index_chip_memory`: Reads a pointer from a global variable, skips two bytes if the value at that address equals 17545, then calls a helper routine twice to read two values: one is shifted right by eight and left by two to form an index, the other becomes an initial checksum.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `wait_for_disk_ready_signal_2`: Calls another routine, then polls bit 5 of CIAA_PRA in a loop until it clears, and returns when the bit is clear.
- `frag_move_and_lsl_or_rts_movem_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `frag_or_sub_ori`: Short code fragment that merges 5 into d4, then merges 5 into d6, then subtracts an address from d0, then merges 60 into d5, then merges 124 into d5, then merges 188 into d5, then merges 252 into d5, then merges 60 into d5, then merges 124 into d5, then merges 188 into d5.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `step_disk_head_toward_track_duplicate`: Identical logic to R2: checks CIAA_PRA bit 4 for drive readiness, loops calling subroutines to adjust a global step counter at offset 1042 until it matches the target from d0 shifted right by one, then sets or clears bit 2 of the register at a fixed address based on bit 0 of d0.
- `frag_bset_bra_2`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 1 of the memory at a1, then clears bit 0 of the memory at a1, then sets bit 0 of the memory at a1, then copies d0 to the stack, then copies 3584 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `deinterleave_word_pairs_to_buffer`: Loops over (d7/2 - 1) iterations reading two consecutive words from a0, shifting the first left by one bit, masking even bits with 21845 and odd bits with 43690, combining them into a single interleaved word written to a1.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `clear_four_longword_block`: Loads a base address from a PC-relative table into a5, computes a pointer at offset 270 from it into a4, then clears four consecutive longwords starting at that pointer using a dbra loop before returning.
- `decrement_counter_or_reload_five`: When the stored counter is zero it reloads it to five.
- `invoke_routine_four_times`: Loads four destination addresses and calls another routine on each one, loading the values 0, 3, 6 and 9 into a register before each call, then returns.
- `frag_movea_tst_bne_move_rts`: Short code fragment that copies the memory at an offset from a2 to a0, then tests the memory at an offset from a0, then branches if the last result was not zero, then copies the memory at an offset from a0 to a1, then copies an indexed entry from a1 to the memory at an offset from a2 (3 times in a row), then returns.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a2, then calls another routine, then loads the address of the memory at an offset from a5 into a2, then calls another routine, then does the same 4 steps again, then returns.
- `frag_movea_tst_beq_subq_rts_addi`: Short code fragment that copies the memory at an offset from a2 to a2, then tests the memory at an offset from a2, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then tests the memory at an offset from a2, then branches if the last result was zero, then returns, then adds 12 to the memory at an offset from a2, then returns.
- `perform_four_sequential_calls`: Calls four routines one after another and returns.
- `copy_record_and_write_dma`: When a field in the source record is set, copies about fourteen bytes of the record to a destination, writes the argument to the DMA control register, clears the source field and sets a status byte in a linked block to minus one.
- `execute_multiple_subroutines`: Loads a pointer into a2, then repeatedly loads new pointers into a3 and a4 from a5 and a6 before calling another routine.
- `step_value_with_delay_counter`: After one call to an unnamed routine, runs a delay counter; when it expires it reloads the counter and steps a 16-bit value up toward 63 or down toward zero, depending on a mode byte, and writes the result to a second record.
- `select_output_pair_from_record`: When a flag byte in the record is clear, writes a longword and a word to the output: the record's stored values if its count is nonzero, otherwise the source longword with a count of one.
- `call_routine_four_times`: Sets a register to one, then loads four source addresses and calls another routine on each one in turn, then returns.
- `load_channel_block_set_dma`: When a flag byte is set, writes the argument to the DMA control register, loads a block pointer from a table indexed by the record's channel number, copies fields from that block into the record and clears the flag.
- `execute_multiple_updates`: Sets up a pointer in a4, then calls another routine four times with different pointer offsets in a1 and a3, then returns.
- `frag_movea_clr_move_jmp`: Short code fragment that copies the memory at an offset from a1 to a2, then clears d1, then clears d0, then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then copies an indexed entry from a4 to d1, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then returns.
- `frag_tst_bne_subq_move_rts`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then subtracts 3 from d0, then copies d0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a3, then returns.
- `frag_subi_move_rts`: Short code fragment that subtracts 166 from d0, then copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_move_rts_2`: Short code fragment that subtracts 176 from d0, then copies 1 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_andi_lea_st_rts`: Short code fragment that subtracts 187 from d0, then masks d0 with 255, then loads the address of the memory at an offset from a5 into a1, then sets an indexed entry from a1 to all ones, then returns.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears the memory at an offset from a1, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 4 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `frag_cmpi_bne_move_subi_rts`: Short code fragment that compares the memory at an offset from a2 with 255, then branches if the last result was not zero, then copies the memory at an offset from a2 to the memory at an offset from a2, then subtracts 209 from d0, then copies d0 to the memory at an offset from a2, then returns.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 255 to the memory at an offset from a2, then returns.
- `frag_subq_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_subi_rts_move`: Short code fragment that subtracts 12 from the memory at an offset from a2, then returns, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies 32769 to the memory at an offset from a6, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32770 to the memory at an offset from a6, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32772 to the memory at an offset from a6, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32784 to the memory at an offset from a6, then returns.
- `frag_move_rts_5`: Short code fragment that copies 32800 to the memory at an offset from a6, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32832 to the memory at an offset from a6, then returns.

### Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR][f AGA Ministry].adf bytes 29184-30208 (code never loaded by a reference run)

- `dispatch_hardware_control_operations`: A jump-table-style dispatch of small subroutines: clears bit 1 of CIAA_PRA, stores word values into structures at offsets 8 and 28-30, sets or clears bytes in a table at offset 270 from a5, manipulates pointer fields at offsets 0/4/8/12 of a structure in a2, writes individual bit masks to DMACON at offset 158 from a6, and selects DMA audio channels by writing to offset 150 from a6.
