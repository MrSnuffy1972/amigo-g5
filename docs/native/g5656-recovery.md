# Game 5656 (Lemmings (1991)(Psygnosis)[cr SR]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05656). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1810160 top-level bytes in 5 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 8 of 8 units identical (bytes and relocations), 18 raw-word lines |
| Functions named and described | pass, 99 of 99 named (0 author symbols), 99 of 99 described (34 by rule, 24 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 555 of 555 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 7168 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 1939 of 1950 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 26228 |
| code | 10940 |
| data | 1671845 |
| padding | 795 |
| unused | 100352 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf:bootblock | 1 | 49 | 2 |
| logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf boot-block load | 1 | 407 | 23 |
| logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf boot-block load | 1 | 157 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 126 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 842 | 29 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 263 | 39 |
| Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf bytes 29184-30208 (code never loaded by a reference run) | 1 | 106 | 1 |
| Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf bytes 604160-610304 (code never loaded by a reference run) | 1 | 0 | 0 |

## Cases handled

- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: custom-format (non-DOS) disk, 1578 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 2 of 2)[cr SR].adf: custom-format (non-DOS) disk, 1737 non-empty blocks: matched against track-loaded segments
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: the boot block reads 4608 bytes from disk offset 827392 to an address (found statically); recovered as a unit
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: the boot block reads 14848 bytes from disk offset 835584 to an address (found statically); recovered as a unit
- runtime segment an address: 120 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 294 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 141 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: bytes 29184-30208 look like code no run loaded: recovered position-independently (load address unknown)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: bytes 604160-610304 look like code no run loaded: recovered position-independently (load address unknown)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: 4 logged loads cover 26624 bytes of the image
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: 20 track-loaded blocks found in recovered runtime segments and classified through them
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 2-9 (bytes 1024-5120) outside the filesystem hold data, not code (opcode density 0.002, entropy 1.53)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 11-35 (bytes 5632-18432) outside the filesystem hold data, not code (opcode density 0.028, entropy 4.10)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 37-37 (bytes 18944-19456) outside the filesystem hold data, not code (opcode density 0.051, entropy 5.36)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 40-53 (bytes 20480-27648) outside the filesystem hold data, not code (opcode density 0.033, entropy 2.76)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 63-213 (bytes 32256-109568) outside the filesystem hold data, not code (opcode density 0.004, entropy 5.68)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 218-352 (bytes 111616-180736) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.86)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 1201-1214 (bytes 614912-622080) outside the filesystem hold data, not code (opcode density 0.045, entropy 5.00)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 1218-1218 (bytes 623616-624128) outside the filesystem hold data, not code (opcode density 0.008, entropy 3.13)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 1235-1321 (bytes 632320-676864) outside the filesystem hold data, not code (opcode density 0.004, entropy 4.37)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 1325-1326 (bytes 678400-679424) outside the filesystem hold data, not code (opcode density 0.037, entropy 3.87)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 1331-1379 (bytes 681472-706560) outside the filesystem hold data, not code (opcode density 0.006, entropy 6.46)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf: blocks 1405-1610 (bytes 719360-824832) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.97)
- Lemmings (1991)(Psygnosis)[cr SR]/Lemmings (1991)(Psygnosis)(Disk 2 of 2)[cr SR].adf: blocks 2-9 (bytes 1024-5120) outside the filesystem hold data, not code (opcode density 0.025, entropy 4.89)
- 1 never-loaded region(s), 6144 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)
- 3 packed track region(s), 1304064 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf:bootblock

- `boot_load_and_allocate_memory`: Boot block entry that sets up an IORequest structure with unit number 2, a buffer at address 70000, and a load segment at CA000 with length 1200, then calls AllocMem to allocate memory.
- `submit_disk_i_o_request`: Loads the Exec base from offset 4 of the system variable area, then fills fields in the IORequest structure pointed to by a1: sets the unit number at offset 28 to an address, the command at offset 28 to 2, the data pointer at offset 44 to an address, and another field at offset 36 to 14848.

### logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf boot-block load

- `dispatch_disk_command`: Initializes fields at offsets 0, 1, 12, 16, 20, and 22 of the structure in a5, saving the current ADKCON register value into offset 22, then dispatches on the command number in d1 via a chain of decrements.
- `frag_move_bra_bsr`: Short code fragment that copies 65535 to the memory at an offset from a5, then jumps to another point in the code, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `match_filename_and_read_disk`: Loads a pointer from offset 4 of a structure in a5 and scans through a table of 16-byte entries, comparing up to 11 bytes of the name in a0 against each entry's embedded string.
- `frag_bclr_movem_rts_move_bsr_bra`: Short code fragment that clears bit d0 of the memory just below a4 (moving a4 down), then restores saved registers from the stack, then returns, then copies a0 to the memory at an offset from a5, then copies a1 to the memory at an offset from a5, then calls another routine, then jumps to another point in the code.
- `seek_disk_track_with_retries`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `read_disk_track_and_copy_data`: Clears a global byte to 255, stores a disk address from offset 8 of a5 into a global variable, then divides d0 by 5632 and stores the quotient as a track number.
- `verify_disk_checksum_and_load`: Saves all registers, loads a mask of alternating bits into d7, then reads a disk address from a global pointer.
- `verify_read_length_match`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `wait_for_disk_motor_off`: Calls another routine, then tests bit 5 of CIAA_PRA in a loop, waiting until the disk motor-off signal is deasserted (bit 5 clear) before returning.
- `frag_move_and_lsl_or_rts_movem`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `synchronize_disk_drive_stepping`: Reads a signed global byte counter and, if it is negative, enters a loop that tests bit 4 of the CIAA_PRA register (at address a fixed address), calling a helper routine while that bit remains set to wait for the drive-ready signal.
- `frag_bset_bra`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `set_bits_and_loop`: Clears bits 1 and 0 of a byte at the address in a1, sets bit 0 of that same byte, and executes a loop that decrements d0 from 3584 to zero.
- `frag_bclr_move_bsr_rts`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `merge_odd_even_bit_words`: Combines pairs of source words by taking the data bits from each pair using an alternate-bit mask and writes one merged word per pair to the destination.
- `frag_move_moveq_bsr_rts`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_2`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### logged disk load from Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf boot-block load

- `decompress_single_rle_byte`: Pops a longword from the stack pointed to by a0 into d0, copies its low byte into d7, stores the updated a0 back as a word into a structure at a5, sets the extend flag in the condition code register, and rotates d0 right through extend by one bit before returning.
- `decompress_rle_byte_stream`: Reads bytes from a source buffer in a1 looking for a marker byte of value -109 (147).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `advance_camera_scroll_position`: Increments a scroll offset at offset 144 of the structure in a5, computes a pixel-table address from it stored at offset 80 of the structure in a6, and issues four display DMA waits by polling bit 6 of the status byte at offset 2 of that structure.
- `increment_cycle_counter`: Increments a 5-bit counter stored at offset 152 of the structure in a5 by adding one and masking with 31, then calls another routine twice to perform additional processing.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then loads 0 into d1, then loads 0 into d3, then copies an address to d0, then copies d0 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth.
- `store_two_global_words`: Stores its two 16-bit inputs into a pair of global variables.
- `configure_display_layer_planes`: Computes display dimensions from input parameters, stores them in a global structure, then loops over multiple planes setting hardware control registers at offsets 64 through 88 of the structure in a6 (including plane pointers, widths, and control words with constants like 2544, 3066, 3018) while waiting on bit 6 of the flag byte at offset 2 between each plane update.
- `compute_scroll_offset_bounds`: Computes a scroll or viewport offset by looping over a range defined by bounds at offsets 4 and 6 of the structure in a5, accumulating even increments into a word at offset 18.
- `frag_divu_move_sub_rts`: Short code fragment that divides d3 by the memory at a0 (unsigned), then copies 65539 to a fixed memory address, then copies an address to a fixed memory address, then copies an address to d0, then copies d0 to a fixed memory address, then subtracts 4096 from d3, then subtracts 4096 from d6, then returns.
- `dispatch_adk_disk_command`: Clears fields at offsets 0, 1, 12, and 20 of the structure in a5, saves the ADKCON register value to offset 22, sets offset 16 to 65535, then dispatches on d1 (values 1 through 9) by calling subroutines for disk operations such as seeking tracks with retries and reading.
- `frag_move_bra_bsr_2`: Short code fragment that copies 65535 to the memory at an offset from a5, then jumps to another point in the code, then calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `match_filename_and_read_disk_runtime`: Loads a pointer from offset 4 of a structure in a5 and scans through a table of 16-byte entries, comparing up to 11 bytes of the name in a0 against each entry's embedded string.
- `clear_bit_and_restore_registers`: Clears bit 0 of a byte addressed by a4 (with pre-decrement), restores registers d0-d1 and a1 from the stack, then returns.
- `seek_disk_track_with_retries_2`: Records a non-negative track request and positions the head with two routine calls, or otherwise selects the drive and tries up to three times to move the head, waiting on a status line with a bounded countdown.
- `read_disk_track_runtime_copy_data`: Clears a global byte to 255, stores a disk address from offset 8 of a5 into a runtime global variable, then divides d0 by 5632 and stores the quotient as a track number.
- `verify_disk_checksum_and_load_runtime`: Saves all registers, loads an alternating-bit mask into d7, and reads a disk address from a global pointer in the runtime segment.
- `verify_read_length_match_2`: Calls two routines and, when the requested length is exactly 1024 bytes, compares two returned values and sets a -4 error status if they differ.
- `frag_movem_move_moveq_add_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 511 to d7, then loads 0 into d1, then adds the memory at a1 (advancing a1) to d1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `frag_move_btst_beq_rts_2`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a6 to d7, then tests bit 1 of d7, then branches if the last result was zero, then copies 2 to the memory at an offset from a6, then copies the top of the stack to d7, then returns.
- `poll_disk_ready_and_store_word`: Calls another routine, then tests bit 5 of the CIAA_PRA register in a loop, returning immediately if the bit is set.
- `frag_move_and_lsl_or_rts_movem_2`: Short code fragment that copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 (advancing a0) to d1, then masks d0 with d7, then masks d1 with d7, then shifts d0 left by 1, then merges d1 into d0, then returns, then restores saved registers from the stack, then returns.
- `frag_or_sub_ori`: Short code fragment that merges 5 into d4, then merges 5 into d6, then subtracts an address from d0, then merges 60 into d5, then merges 124 into d5, then merges 188 into d5, then merges 252 into d5, then merges 60 into d5, then merges 124 into d5, then merges 188 into d5.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `adjust_joystick_direction_counter`: Reads the CIAA_PRA register to check bit 4 (disk status), calls another routine if needed, then compares half of the input d0 against a signed global counter.
- `frag_bset_bra_2`: Short code fragment that sets bit 1 of the memory at a1, then jumps to another point in the code.
- `frag_bclr_bset_move_dbra_rts`: Short code fragment that clears bit 1 of the memory at a1, then clears bit 0 of the memory at a1, then sets bit 0 of the memory at a1, then copies d0 to the stack, then copies 3584 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `frag_bclr_move_bsr_rts_2`: Short code fragment that clears bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then returns.
- `frag_bset_move_bsr_bclr_rts_2`: Short code fragment that sets bit 7 of a fixed memory address, then copies the memory at an offset from a5 to d7, then sets bit d7 of a fixed memory address, then calls another routine, then clears bit d7 of a fixed memory address, then calls another routine, then sets bit d7 of a fixed memory address, then returns.
- `deinterleave_bit_planes`: Loops over pairs of 16-bit words from the source buffer in a0, shifting the first word left by one and masking it with 43690 while masking the second word with 21845, then OR-ing them together to produce interleaved bit-plane data written sequentially to the destination buffer in a1.
- `frag_move_moveq_bsr_rts_3`: Short code fragment that copies d0 to the stack, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_move_moveq_bsr_rts_4`: Short code fragment that copies d0 to the stack, then loads 48 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `wait_for_raster_lines_2`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `clear_four_longword_block`: Clears a block of 4 longwords (zeroes them) starting at offset 270 of the structure pointed to by a5, using a dbra loop that decrements d0 from 4 and writes zero through a4 after each store.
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

### Lemmings (1991)(Psygnosis)(Disk 1 of 2)[cr SR].adf bytes 29184-30208 (code never loaded by a reference run)

- `dispatch_chip_operations`: A large dispatch routine containing many small independent code paths separated by rts instructions.
