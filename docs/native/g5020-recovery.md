# Game 5020 (Running Man, The (1989)(Grandslam)[cr WOW]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05020). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 14 raw-word lines |
| Functions named and described | pass, 364 of 364 named (0 author symbols), 364 of 364 described (144 by rule, 177 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 113664 bytes, 272 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8059 of 8062 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 16661 |
| code | 27652 |
| data | 1754796 |
| padding | 59 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf:bootblock | 1 | 35 | 3 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock | 1 | 7 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf boot-block load | 1 | 924 | 81 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf boot-block load | 1 | 115 | 5 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load | 1 | 92 | 2 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 764416-777216 (code never loaded by a reference run) | 1 | 2273 | 53 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 777728-810496 (code never loaded by a reference run) | 1 | 2521 | 108 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 811520-815104 (code never loaded by a reference run) | 1 | 583 | 8 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 816128-877056 (code never loaded by a reference run) | 1 | 1285 | 77 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 878080-879616 (code never loaded by a reference run) | 1 | 155 | 18 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 880128-880640 (code never loaded by a reference run) | 1 | 4 | 1 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown) | 1 | 26 | 3 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown) | 1 | 42 | 4 |

## Cases handled

- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1752 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: the boot block reads 14336 bytes from disk offset 881664 to an address (found statically); recovered as a unit
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: bytes 764416-777216 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: bytes 777728-810496 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: bytes 811520-815104 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: bytes 816128-877056 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: bytes 878080-879616 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: bytes 880128-880640 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: 8 logged loads cover 131072 bytes of the image
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 11-1492 (bytes 5632-764416) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.11)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 1518-1518 (bytes 777216-777728) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 1583-1584 (bytes 810496-811520) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 1592-1593 (bytes 815104-816128) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 1713-1714 (bytes 877056-878080) hold ASCII text
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 84 of 512 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 118 of 1024 bytes decode)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 1750-1759 (bytes 896000-901120) hold ASCII text
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: 1 logged loads cover 3072 bytes of the image
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 11-23 (bytes 5632-12288) outside the filesystem hold data, not code (opcode density 0.014, entropy 5.55)
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 25-440 (bytes 12800-225792) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.15)
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 443-1759 (bytes 226816-901120) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.53)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf:bootblock

- `configure_exec_task_and_start`: Calls another routine via bsr, then configures an Exec task structure pointed to by a1 by setting priority to 2 at offset 28, stack size to 14336 at offset 36, entry point to address a fixed address at offset 40, and a data field to 1024 at offset 44.
- `copy_bootblock_and_reset_chipset`: Disables interrupts, loads the supervisor stack pointer from a global variable, then copies longwords from chip RAM at address a fixed address to fast RAM at address 256 in a loop until the source reaches a fixed address.
- `load_exec_task_and_start`: Configures an Exec task structure pointed to by a1 with priority 2, stack size 14336, and entry point at a fixed address, then calls the Exec library function at offset -456 to add the task.

### Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 3072 to the memory at an offset from a1, then calls another routine (2 times in a row), then jumps to another point in the code.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf boot-block load

- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then masks d0 with d6, then masks d1 with d6, then shifts d0 left by 1, then merges d0 into d1, then returns.
- `compute_xor_checksum_and_swap`: XORs all longwords in a buffer pointed to by a0 over d0 iterations, masks the result with a value in d6, and returns it.
- `swap_pointer_table_entries_in_pairs`: Loops 128 times swapping longwords between two buffers pointed to by a0 and a1 using post-increment pointers.
- `compare_strings_case_insensitive`: Compares two null-terminated strings byte-by-byte from pointers in a0 and a1, converting lowercase letters (range 97 to 122) to uppercase by masking with 223.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `match_boot_entry_and_set_colors`: Checks a global flag; if set, writes alternating color values to the hardware color register in a loop of 20000 iterations.
- `calculate_and_store_boot_parameters`: Reads a longword from 8 bytes before a1, divides it by 6014, and stores the quotient plus two as a sign-extended word at offset 12 of the structure in a6.
- `frag_move_not_dbra_rts`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_clr_move_bra`: Short code fragment that clears a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_rol_bcs_tst_bne_bset_clr`: Short code fragment that loads the address of a location in the code into a2, then copies 7 to d1, then rotates d0 left by 2, then branches if the carry flag is set, then tests the memory at a2, then branches if the last result was not zero, then sets bit 2 of d0, then clears the memory at a2, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the memory at a2, then loops back while counting down d1, then returns.
- `unpack_bit_interleaved_words`: Reads 16-bit words from a source buffer in a0, extracts alternating bit groups using a mask of 21845 and a right-shift by 1 for even-indexed words, calls a helper routine to transform each extracted value, and writes the results as words to a destination buffer in a1.
- `combine_alternating_bits`: Combines two word streams into a destination block using a bit mask of 21845, processing data in a loop until a counter reaches zero.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then copies 32770 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 16 to a fixed memory address, then copies 258 to a fixed memory address, then returns.
- `frag_bsr_move_bset_rts`: Short code fragment that calls another routine, then copies a location in the code to d0, then sets bit 15 of d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the stack, then copies 16384 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `initialize_disk_drive_direction`: Checks a 16-bit flag at offset 24 of the structure in a6; if zero, writes 127 to the CIA Parallel Register B port, computes a direction byte by ORing a global value with 8 and XORing with 127, writes it back, sets the flag to 1, then calls a delay routine 20 times.
- `toggle_ciab_portb_and_delay`: Checks a word at offset 24 of the structure in a6; if zero, writes 127 to the CIAB port B data register, then writes a modified value derived from a global byte ORed with 8 and XORed with 127 back to the same register.
- `frag_move_or_not_clr_rts`: Short code fragment that copies 255 to a fixed memory address, then copies a location in the code to d0, then merges 8 into d0, then inverts d0, then copies d0 to a fixed memory address, then clears the memory at an offset from a6, then copies 255 to a fixed memory address, then returns.
- `pulse_disk_drive_step_direction`: Computes a control byte by ORing a global value with 137, inverting it, and writing it to the CIA Parallel Register B port twice (with bit 0 toggled between writes) to generate a step pulse.
- `pulse_ciab_portb_bit_zero`: Computes the bitwise complement of a global byte ORed with constants 139, writes the result to CIAB port B data register, then flips bit 0 and writes again to produce a pulse.
- `frag_move_andi_beq_bsr_bra`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 16, then branches if the last result was zero, then calls pulse_disk_drive_step_direction, then jumps to another point in the code.
- `frag_lea_clr_rts`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `seek_disk_track_and_read_sector`: Seeks a floppy disk drive to a target track by comparing the current track from a global variable against the desired track number shifted right by one, calling step-direction subroutines until aligned, then reads a sector into a buffer via DMA by configuring DSKPTH and DSKSYNC registers, polling INTREQ for completion with a retry counter that decrements a field at offset 26 of the structure in a6.
- `frag_bsr_bra`: Short code fragment that calls pulse_disk_drive_step_direction, then jumps to another point in the code.
- `frag_bsr_move_bra`: Short code fragment that calls frag_move_andi_beq_rts, then copies 32767 to a fixed memory address, then copies 38144 to a fixed memory address, then copies 16384 to a fixed memory address, then copies 39424 to a fixed memory address (2 times in a row), then jumps to another point in the code.
- `frag_move_jsr_tst_beq_bra`: Short code fragment that copies 16384 to a fixed memory address, then copies 4098 to a fixed memory address, then calls another routine, then tests d0, then branches if the last result was zero, then copies a location in the code to a fixed memory address, then jumps to another point in the code.
- `frag_move_btst_bne_subq_bra`: Short code fragment that copies an address to d0, then tests bit 1 of a fixed memory address, then branches if the last result was not zero, then subtracts 1 from d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_movea_lea_bra`: Short code fragment that copies a location in the code to a0, then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a0 into a1, then loads the address of the memory at an offset from a1 into a2, then jumps to another point in the code.
- `tiny_addq_moveq_rts`: Small routine of 3 instructions that adds 4 to a7, then loads 0 into d0, then returns.
- `frag_movem_lea_bsr_move_subq_bne_addq_m`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then calls another routine, then restores saved registers from the stack, then copies the top of the stack to d0, then subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then adds 4 to a7, then loads 255 into d0, then returns.
- `compare_uppercase_null_strings`: Compares two null-terminated strings byte-by-byte from pointers in a0 and a1, converting any lowercase letter (in the range 97 to 122) to uppercase by masking with 223 before comparison.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `parse_device_name_and_load_driver`: Scans a null-terminated string from a0 for a colon character, then checks a global flag at offset 8 of a structure in a6.
- `initialize_disk_sector_state_and_seek`: Reads a 32-bit value from the caller's stack frame, divides it by 5632 to compute a track number stored at offset 12 and a sector offset stored at offset 20 of the structure in a6, copies a pointer from the stack into offset 0, calls the disk seek routine with the track number, sets offset 8 to 1, and returns 1.
- `frag_move_not_dbra_rts_2`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_bsr_moveq_rts`: Short code fragment that calls frag_move_or_not_clr_rts, then loads 0 into d0, then returns.
- `read_next_disk_byte_with_track_advance`: Decrements a retry counter at offset 0 of the structure in a6 and returns minus 1 if it reaches zero; when the sector offset at offset 20 equals 5632, increments the track number at offset 12, calls the disk seek routine, and resets the offset to zero; then reads one byte from a global buffer at the current offset, increments the offset, and returns the byte.
- `frag_clr_bsr_rts`: Short code fragment that clears the memory at an offset from a6, then calls frag_move_or_not_clr_rts, then returns.
- `frag_move_rts_2`: Short code fragment that copies 1490 to a fixed memory address, then returns.
- `frag_move_andi_beq_bset_rts`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 4096, then branches if the last result was zero, then masks d0 with 255, then sets bit 9 of d0, then copies d0 to a fixed memory address, then returns.
- `chain_two_routine_calls`: Calls two other routines in sequence and returns.
- `copy_bytes_from_disk_buffer_across_tracks`: Copies a requested number of bytes (clamped to the available amount in a global counter at offset 0 of the structure in a6) from a disk buffer into memory at a0.
- `copy_bytes_and_seek_next_track`: Subtracts d3 from d5, decrements d3, copies bytes from address a4 to a5 in a loop controlled by dbra, then increments the track number at offset 12 of the structure in a6 and calls the disk seek routine; sets d3 to 5632, loads a buffer pointer from a global variable, and branches into another routine.
- `frag_subq_move_dbra_movem_rts`: Short code fragment that subtracts 1 from d5, then copies the memory at a4 (advancing a4) to the memory at a5 (advancing a5), then loops back while counting down d5, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `skip_bytes_in_disk_buffer`: Checks that a field at offset 8 of the structure in a6 is nonzero, clamps the requested byte count in d0 to the available count, subtracts it from the available count, adds it to the sector offset at offset 20, divides the sum by 5632, and if the quotient is nonzero increments the track number at offset 12 and calls the disk seek routine.
- `invoke_device_name_loader_with_setup`: Sets bit 5 of register d4 via a fragment, then retrieves a pointer from the caller's stack frame into a0.
- `frag_move_mulu_movem_lea_bsr_moveq_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then multiplies d0 by the memory at an offset from a0 (unsigned), then saves registers on the stack, then loads the address of a location in the code into a6, then calls another routine, then restores saved registers from the stack, then loads 1 into d0, then returns.
- `frag_bsr_movem_lea_move_rts`: Short code fragment that calls frag_bsr_move_bset_rts, then saves registers on the stack, then loads the address of a location in the code into a6, then calls frag_lea_move_rts, then restores saved registers from the stack, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_movem_lea_bsr_moveq_rts`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a6, then calls another routine, then restores saved registers from the stack, then loads 1 into d0, then returns.
- `frag_move_movem_bsr_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_movem_bsr_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then copies the memory at an offset from a7 to a0, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_move_movem_bsr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_free_block_list_alt`: Zeroes a number of longwords equal to d0 divided by 4 at the buffer pointed to by a0, then stores a0 into a different global variable and builds a linked free-block header with a self-pointer at offset 4, size set to original d0 minus 12 at offset 8, constant 12 at offset 2, and a trailer pointer stored after the block data.
- `coalesce_adjacent_free_blocks`: Walks a linked list of free blocks starting from a global head pointer.
- `frag_tst_bne_rts`: Short code fragment that tests the memory at a0, then branches if the last result was not zero, then returns.
- `split_free_block_in_allocator`: Aligns the requested size in d0 by adding 5 and masking off bit 0, enforcing a minimum of 12 bytes.
- `shrink_free_block_in_allocator`: Reduces the size of a linked-list node by 12 bytes, copying the node header fields (pointer, size, and remaining data) to a new position offset backward by 12.
- `split_free_block_by_size`: Computes an aligned size from d0 by adding 5 and masking off bit 0, clamping to a minimum of 12.
- `frag_move_tst_beq_movea_bsr_rts`: Short code fragment that copies a1 to the memory at an offset from a0, then copies the memory at a1 to the memory at a0, then copies d0 to the memory at an offset from a0, then copies a0 to the memory at a1, then tests the memory at a0, then branches if the last result was zero, then copies the memory at a0 to a1, then copies a0 to the memory at an offset from a1, then calls another routine, then returns.
- `find_largest_free_block_size`: Walks a linked free-block list starting from a global head pointer, tracking the largest size field (at offset 8 of each node) in d1 and accumulating total sizes minus 12 into d0.
- `tiny_subi_rts`: Small routine of 2 instructions that subtracts 12 from d1, then returns.
- `frag_move_bsr_lea_adda_beq_bra`: Short code fragment that copies d1 to the stack, then calls another routine, then loads the address of a location in the code into a0, then adds d0 to a0, then adds the memory at a0 to a0, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_move_tst_bne_rts`: Short code fragment that copies the top of the stack to d1, then tests d1, then branches if the last result was not zero, then returns.
- `frag_move_beq_bsr_bra`: Short code fragment that copies the memory at a1 (advancing a1) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `disable_dma_fill_vectors_loop`: Disables interrupts and DMA, fills 29 entries starting at chip RAM offset 8 with a pointer to a data table, sets the supervisor stack pointer from a trap call, then copies bytes between two buffers in a loop of 3 iterations.
- `frag_lea_lsl_adda_jsr_rte`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a1, then shifts d1 left by 2, then adds d1 to a1, then adds the memory at a1 to a1, then calls the routine whose address is in a1, then returns from the exception.
- `frag_movea_move_bsr_lea_clr_rts`: Short code fragment that copies a location in the code to a0, then copies 12008 to d0, then calls another routine, then loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `copy_disk_buffer_on_success`: Calls the disk seek routine with track number 2, checks if the result is zero, and if so copies 1540 bytes from a global disk buffer pointer to a global destination buffer in a byte-by-byte loop controlled by dbra, then returns 0.
- `frag_move_lea_rts`: Short code fragment that copies d0 to the memory at a0, then loads the address of a location in the code into a0, then copies 65535 to the memory at a0, then returns.
- `frag_movem_lea_bsr_bra`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_movem_lea_bsr_rts`: Short code fragment that saves registers on the stack, then loads the address of the memory at a0 into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `relocate_index_table_pointers`: Uses a local data block to obtain two allocated memory regions via Exec library calls, then loops over an index table of 4-byte entries, adding the base address of the first region to each indexed longword in the second region to form absolute pointers.
- `apply_offsets_and_call_trap`: Loops over an index table in a1, adding the longword value in d2 to each indexed position in the base address held in a0.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (movep.w) and then falls through into the code that follows, with no return of its own.
- `frag_movem_lea_bsr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then calls another routine, then restores saved registers from the stack, then returns.
- `format_and_print_long_word`: Saves registers d0-d3 and a0-a3, pushes the incoming long word in d0 onto the stack, calls another routine with function code 36 in d0, then extracts each of the four bytes from the saved long word (most significant first) by shifting right 8 bits or masking, passing each byte to a formatting routine.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf boot-block load

- `advance_periodic_event_counter`: Decrements an 8-bit countdown in a global variable; when it reaches zero, resets it to 6.
- `decrement_counter_and_advance_font`: Calls another routine via bsr, then decrements a 16-bit global counter by one.
- `configure_blt_for_display_copy`: Sets up the Amiga custom Blitter for a bitgraph copy: zeroes BLTAMOD and BLTDMOD, sets BLTCON0 from a global value ORed with 2544, clears BLTCON1, sets the source pointer to chip RAM at a fixed address and destination two bytes before that, then writes BLTSIZE as 12824 to trigger 50 horizontal by 24 vertical longword transfers.
- `render_bitplane_rows_from_font`: Searches a character index table for a match against a key byte, then uses the found offset into a font bitmap table.
- `frag_lea_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load

- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `rotate_and_xor_accumulate`: Loops over a count in d1, shifting the value in d0 right through the extend flag into both d0 and d2, XORing each loaded longword from the table pointed to by a0 into d5.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 764416-777216 (code never loaded by a reference run)

- `frag_ori_nop_link_jsr_move_addq_unlk_rt`: Short code fragment that merges 200 into d0, then pauses for one no-operation step (2 times in a row), then creates a stack frame in a5, then calls another routine, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `pulse_cia_port_bit_loop`: Sets all bits of the CIA B peripheral data register to one, then computes a shifted and inverted value from a parameter word at offset 10 on the stack and writes it to the same register.
- `build_bitmask_table_from_tests`: Initializes a global word table at offset 0 with the value 8, then loops from index 1 to 3 calling another routine as a test; when the test returns nonzero it stores eight shifted left by the loop index into the table at twice the current slot counter.
- `dispatch_and_sum_table_entries`: The first entry point passes two arguments through an indirect call and forwards the result.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_table_and_test_entries`: Loops from zero up to a count stored in a global variable, calling another routine on each entry.
- `allocate_zeroed_memory_block`: Checks a condition at offset 8 on the stack; if nonzero, it makes a system trap call with function code 0 to allocate a memory block of the size given at offset 4.
- `invoke_trap_dispatch_pair`: Reads a value from offset 8 of the stack frame into d0, loads a pointer from offset 4 into a0, saves registers d1 through d7 and a1 through a6, sets d1 to 1, executes a system trap, restores registers, and returns.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `dispatch_three_trap_variants`: Contains three sequential entry points that each save general-purpose and address registers before executing a system trap with function codes 5, 6, and 7 respectively.
- `invoke_system_call_nine`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `remove_node_from_doubly_linked_list`: Reads a node pointer from offset 8 of the stack frame and returns immediately if it is null.
- `free_all_nodes_in_list`: Reads a node pointer from offset 8 of the stack frame and returns if null.
- `allocate_and_initialize_node`: Calls an external allocation routine with size 24 and memory type 65538, returning zero if allocation fails.
- `pop_first_node_from_list`: Reads a list head pointer from offset 8 of the stack frame and compares it with its own next pointer; if they are equal the list is empty and it returns zero.
- `allocate_and_link_six_nodes`: Allocates one node via another routine and stores the pointer in a global variable; if allocation fails it returns zero.
- `splice_node_into_linked_list`: Takes two node pointers from the stack frame and rewires their forward and backward links to insert one node between two others in a doubly linked list.
- `unlink_node_from_list`: Reads a node pointer from offset 8 on the stack frame, copies the next pointer of that node into the forward link field of the following node, and copies the previous pointer into the backward link field of the preceding node, effectively removing the target node from a doubly linked list.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.
- `free_resources_and_clear_globals`: Calls an external routine through a jump table at address 418 with a size of 20 and a pointer from a global variable, then calls another routine via bsr.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (2 times in a row), then removes the stack frame held in a5, then returns.
- `frag_link_jsr_tst_bne_bra_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (3 times in a row), then tests d0, then branches if the last result was not zero, then jumps to another point in the code, then copies 1 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `open_read_write_close_file`: Calls an external function with a mode constant and a filename parameter to open a file, storing the result handle at a pointer from the stack.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `load_six_sound_effect_files`: Calls another routine six times in sequence, each time passing a size constant (8000, 3000, 3000, 3000, 5000, or 3000), a destination global address, and a filename string pointer referencing sound effect names such as drum, guitar, cymbal, synth, and shake.
- `free_six_memory_blocks`: Tests six global variables at consecutive offsets starting from an absolute address; for each nonzero pointer, it pushes a size constant onto the stack along with the pointer and calls a deallocation routine.
- `load_track_data_into_table`: Calls an external function with a mode constant and a filename from a structure at offset 16 on the stack to open a file.
- `free_linked_list_entries`: Loops four times over two parallel tables of 32-byte-stride entries, skipping any entry whose pointer in the first table is zero.
- `load_music_file_chunks`: Opens a music file by calling an external routine with two filename strings, then reads chunks in a loop checking for FORM, SHDR, NAME, INS1, and TRAK four-character tags.
- `initialize_linked_list_entries`: Calls another routine via a short branch, loads d5 into a0, sets d1 to 114, then conditionally branches if the result was less than or equal to zero.
- `compute_offset_from_table`: Reads a 16-bit word from a global table indexed by the low three bits of a byte at offset 11 of the frame.
- `initialize_four_word_tables`: Initializes an 8-entry word table starting with 112, where each subsequent entry is half the previous one.
- `play_audio_sample_sequence`: Loops through a sequence of audio sample entries indexed by a counter stored at offset 12 of the input structure, resetting the counter when it reaches the total count at offset 4.
- `initialize_audio_channel_and_allocate`: Writes 15 to the DMACON register and initializes three audio channel parameter blocks in global memory with a shared data address, channel numbers, and volume values.
- `load_audio_samples_into_lists`: Clears three global pointers and a word, then loops four times allocating nodes via an external routine.
- `traverse_list_and_open_dos`: The first entry point walks a doubly linked list from a global head pointer, incrementing a counter and invoking each node's callback at offset 12 when the value at offset 8 is not greater than the counter.
- `set_data_pointer_and_call`: Loads the address of a global data area into register a4 and returns.
- `format_integer_as_decimal_string`: Converts a signed 32-bit integer into its decimal ASCII representation by repeatedly dividing by 10 via another routine and storing each digit character from a lookup table at offset 8202 backwards into a buffer.
- `divide_32bit_unsigned_value`: Divides a 32-bit unsigned value in d0-d1 by a 16-bit divisor in the upper word of d1, returning the quotient and remainder packed into d0.
- `dispose_resource_entries_in_range`: Loads the address of a global structure at 20fe into a0, then advances a2 by 22 bytes per iteration.
- `dispose_resource_node`: Reads a pointer from offset 8 of the stack frame and returns minus one if it is null.
- `write_byte_to_device_handle`: Stores a routine address into a global variable, then checks bit 4 of a flags byte at offset 12 of the structure in a2; if set it returns negative one immediately.
- `free_linked_list_chain`: Walks a linked list starting from a global head pointer.
- `allocate_linked_list_node`: Stores a pointer to a local data block into a global variable at address 10366, allocates memory via a library call using the stack argument plus 8 as size, and if successful links the new node into a doubly-linked list headed by a global variable at 8896 by updating the next-pointer and back-pointer fields.
- `decrement_and_set_bit`: Decrements a longword at a pointer and sets a specific bit in a byte located at an offset from that pointer.
- `compare_strings_byte_by_byte`: Reads a count from the caller's stack arguments and decrements it by one; if negative it exits.
- `frag_bls_moveq_rts`: Short code fragment that branches if the comparison was lower or same (unsigned), then loads 1 into d0, then returns.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `multiply_32_bit_values`: Multiplies two 32-bit register values by splitting each into 16-bit halves and summing the cross products with the low-half product, which yields the low 32 bits of the full product.
- `swap_and_rotate_words`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 777728-810496 (code never loaded by a reference run)

- `initialize_and_dispatch_with_argument`: Sets the low byte of d0 to an immediate value of 112, then calls another routine via PC-relative jsr.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_2`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `poll_disk_drive_status`: Writes 255 to the CIA port B data register and pulses it via a helper subroutine to reset the drive, then writes a computed mask based on a parameter from the stack frame.
- `probe_disk_drive_builtins`: Initializes a word in a global variable to 8, then loops through indices 1 to 3 calling a probe subroutine for each; when the probe returns nonzero it stores a bitmask value (8 shifted left by the index) into a table starting at a global address and increments a count.
- `allocate_and_fill_data_buffer`: Allocates a buffer by calling an allocation routine with parameters including a size and flags, then fills it in a loop by repeatedly calling a copy routine for each element up to a count stored at offset 16 of the stack frame.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `poll_disk_drive_table`: Loops up to the number of entries stored in a global count, calling a check subroutine on each entry's argument; if the check succeeds it returns 1.
- `allocate_and_zero_memory_block`: Checks a flag at offset 8 of the stack frame to choose between two paths.
- `invoke_trap_one_or_two`: Saves a0, reads a size from offset 8 and an address from offset 4 of the stack frame, then saves all general-purpose and address registers.
- `execute_trap_with_fixed_d1_2`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_2`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_trap_five_six_seven`: Contains three sequential entry points that each save registers and execute a supervisor trap.
- `invoke_trap_nine`: Saves all general-purpose data registers d1 through d7 and address registers a1 through a6 onto the stack, loads 9 into d1, executes a supervisor trap, restores all saved registers, and returns.
- `invoke_two_trap_functions`: Saves registers d1-d7 and a1-a6, loads the word at offset 6 of the stack frame into d0, sets d1 to 10, executes a software trap, then restores registers.
- `clear_sprite_data_and_initialize_system`: Writes 32 to DMACON, then loops eight times clearing words in two sprite data registers.
- `clear_multiple_global_tables`: Iterates through thirteen separate global longword arrays at various addresses, writing zero to each element using a loop counter and an indexed store.
- `allocate_two_memory_blocks`: Calls another routine twice with arguments (320, 200, 4, 255), storing each result into a separate global variable.
- `allocate_two_blocks_size_five`: Calls another routine twice with arguments (320, 200, 5, 255), storing each result into a separate global variable.
- `load_and_display_bob_packet`: Checks a global pointer for null; if null it calls an allocation routine.
- `load_level_data`: Loads level data into memory, sets up display parameters, and initializes DMA for blitting operations.
- `copy_four_words_to_buffer`: Reads four consecutive 32-bit values starting at offset 8 of the structure pointed to by a global variable and writes each as two 16-bit halves (high word first, then low word) into a fixed destination table starting at an absolute address, advancing the destination pointer by 8 bytes per source word.
- `copy_five_words_to_buffer`: Reads five consecutive 32-bit values starting at offset 8 of the structure pointed to by a global variable and writes each as two 16-bit halves (high word first, then low word) into a fixed destination table starting at an absolute address, advancing the destination pointer by 8 bytes per source word.
- `copy_three_words_offset`: Reads three consecutive 32-bit values from offset 8 of the structure pointed to by the first stack argument and writes each as two 16-bit halves (high word first, then low word) into a destination table starting at offset 74 from the second stack argument pointer.
- `initialize_arrays_via_helpers`: Calls another routine seven times with different global array addresses and element counts (31, 8, 3, 4, 26, 4), passing one call to a different helper with count 1.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `allocate_audio_packet_group`: Allocates a 40-byte block from fast memory; if allocation fails it returns zero.
- `free_audio_packet_chain_and_variants`: Contains several sub-routines separated by link/unlink pairs.
- `free_audio_packet_chain`: Iterates over an array of pointers passed via the stack frame (count given by the word at offset 14), and for each non-null entry whose own pointer field is also non-null, calls a subroutine to release sub-resources using width and height fields at offsets 8 and 10, then frees the parent node with a size of 20 bytes and clears the array slot.
- `allocate_audio_packet_memory`: Checks a pointer at offset 8 of the frame; if non-null and its field at offset 36 is also non-zero, frees that sub-allocation and the parent block.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49280 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 128 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 128 to a fixed memory address, then tests bit 7 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_move_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32896 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_subq_bcs_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the carry flag is set, then returns.
- `frag_move_rts_3`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then returns.
- `read_byte_from_buffer_via_index_2`: Checks whether a value at offset 16 of the frame equals 512; if so, reads either the full 512 bytes or a partial amount (offset minus 512) from a fixed address 11822 into a buffer via a library call through a jump table.
- `read_byte_from_buffer_via_index`: Calls another routine with three arguments: the long word at offset 8 of the frame in a5, the constant 1, and a pointer loaded from offset 12 of a5, along with a global buffer address.
- `decompress_run_length_encoded_stream`: Reads compressed bytes from a frame buffer via a helper routine and decodes them into an output buffer pointed to by a pointer loaded from offset 16 of the frame structure.
- `decompress_run_length_encoded_data_loop`: Loops reading compressed bytes from a frame pointer at offset minus 9, storing each literal byte into an output buffer via pointer a2, calling a decompression helper to fetch the next control byte, and when the control byte has bit 7 set, repeating the previous byte (control byte masked with 127) times into the output; increments counter d4 and branches back until it reaches the limit in d5.
- `frag_and_moveq_bra`: Short code fragment that masks d5 with 127, then loads 0 into d4, then jumps to another point in the code.
- `decompress_run_length_encoded_bytes`: Loops reading a byte from offset -9 of the frame pointer in a5, storing each byte sequentially into a buffer via the pointer in a2, incrementing a counter in d4 until it reaches the limit in d5.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `multiply_32_bit_values_2`: Multiplies two 32-bit register values by splitting each into 16-bit halves and summing the cross products with the low-half product, which yields the low 32 bits of the full product.
- `invoke_callback_with_output_buffer`: Saves d4, stores the first argument (from offset 8 of the frame) into a global variable via a4, then pushes arguments onto the stack including a pointer to a local callback and calls another routine through a function pointer stored at a negative offset from a4.
- `frag_link_movea_addq_move_ext_and_unlk`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then sign-extends d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `frag_clr_movem_move_rts`: Short code fragment that clears d0, then restores saved registers from the stack, then copies d0 to the stack, then copies the top of the stack to d0, then returns.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_single_blitter_transfer`: Calculates a blitter size from a table, sets blitter control registers using a pointer in a0, and calls another routine.
- `setup_single_blitter_transfers`: Computes a blitter size from two words at the parameter table (shifting one left by 6 and the other right by 1, then OR-ing), sets BLTCON0 to 256 and clears BLTDMOD and BLTDPTH, then calls another routine four times, each time writing a different source pointer from offsets 8, 12, 16, and 20 of the table into BLTDPTH along with the computed size in BLTSIZE.
- `setup_three_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine three times using offsets 8, 12, and 16 from a0.
- `setup_five_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine five times using offsets 8, 12, 16, 20, and 24 from a0.
- `frag_moveq_move_bne_lea_dbra_bra`: Short code fragment that loads 15 into d5, then copies the memory at a1 (advancing a1) to d3, then branches if the last result was not zero, then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d6, then jumps to another point in the code.
- `frag_add_movea_move_bne_lea_dbra_bra`: Short code fragment that adds d1 to d3, then copies d3 to a5, then copies the memory at a0 (advancing a0) to d2, then branches if the last result was not zero, then loads the address of the memory at an offset from a3 into a3, then loops back while counting down d6, then jumps to another point in the code.
- `frag_movea_moveq_move_bne_dbra_bra`: Short code fragment that copies the memory at a3 (advancing a3) to a4, then loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then branches if the last result was not zero, then loops back while counting down d6, then jumps to another point in the code.
- `decode_run_length_tile_rows`: Decodes run-length-encoded tile data into a 25-byte-wide framebuffer: for each row it reads a signed length byte from a source table, then copies that many bytes from a source buffer to the destination, advancing the destination pointer by 25 bytes (skipping one column) after every 16 pixels.
- `copy_run_length_encoded_rows`: Decodes run-length-encoded tile data into a 25-column-wide framebuffer: for each row, it reads a signed length byte from a source table, and if positive copies that many bytes verbatim from one buffer to another advancing the destination by 25 bytes per 16-byte chunk, or if negative fills the following bytes with a repeated fill value.
- `frag_tst_beq_lsr_bcs_lea_bra`: Short code fragment that tests d1, then branches if the last result was zero, then shifts d1 right by 1, then branches if the carry flag is set, then loads the address of the memory at an offset from a1 into a1, then jumps to another point in the code.
- `frag_movea_move_moveq_bne_tst_bra`: Short code fragment that copies the memory at a1 (advancing a1) to a5, then copies the memory at a0 (advancing a0) to d2, then copies the memory at a3 (advancing a3) to a4, then loads 0 into d0, then copies the memory at a4 (advancing a4) to d0, then branches if the last result was not zero, then tests d1, then branches if the last result was not zero, then jumps to another point in the code.
- `copy_bytes_masked_loop`: Masks the low 7 bits of d0, then loops that many times copying bytes from the buffer at a4 to the buffer at a5 with post-increment pointers.
- `copy_bytes_and_compare_counters`: Copies bytes from the buffer at a4 to the buffer at a5 in a loop driven by d0, then subtracts a saved copy of d0 from d2 and decrements d2.
- `configure_blitter_and_wait_idle`: Clears BLTCON0, sets BLTCON1 to 504, writes all-ones to BLTADAT and BLTAFWM, zeroes BLTDMOD, loads BLTDPTH from the second word of the parameter block at a0, selects a first-window mask from a lookup table indexed by the low nibble of the control word at offset 8, computes a blitter size from two words at the dereferenced pointer in a0 and writes it to BLTSIZE.
- `frag_movea_move_tst_ble_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d5, then tests d5, then branches if the comparison was less or equal, then compares d5 with 64, then branches if the comparison was less, then copies the memory at an offset from a5 to a0, then copies 127 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_asl_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d5 to d0, then shifts d0 left by 1, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_tst_bge_cmp_bgt_movea_move_bra`: Short code fragment that tests d5, then branches if the comparison was greater or equal, then compares d5 with 191, then branches if the comparison was greater, then copies the memory at an offset from a5 to a0, then copies 128 to the memory at a0, then jumps to another point in the code.
- `store_byte_and_advance_pointer`: Loads a pointer from offset 8 of the frame in a5, adds d5 to itself, stores the result as a byte through that pointer, increments the pointer at offset 8 by one and increments d4 by one.
- `execute_four_blt_transfers_with_wait`: Enables DMA by writing 32768 to DMACON, then sets BLTCON0 to 256 with BLTDMOD at 27 and a blitter size of 6919, loading BLTDPTH from the first pointer plus 1814.
- `run_two_blitter_copy_operations`: Performs two blitter transfers without waiting.
- `redistribute_frame_word_fields`: Copies the word at the pointer stored at offset 24 of the frame in a5 to the pointer at offset 44, then clears both that source word and the word at offset 48.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 130 to a fixed memory address, then copies 125 to a fixed memory address, then copies 200 to a fixed memory address, then copies 55 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `frag_link_movem_movea_cmpi_bne_move_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a2, then compares the memory at an offset from a5 with 4, then branches if the last result was not zero, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to d4, then jumps to another point in the code.
- `frag_tst_ble_movea_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the comparison was less or equal, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to d4, then jumps to another point in the code.
- `format_signed_integer_as_string`: Reads a value from the pointer at offset 8 of the frame in a5 and negates it along with a second value at offset 12 if either is negative, setting a sign flag at offset 20.
- `parse_format_specifiers_2`: Reads format specifiers from a string via pointer a3, handling decimal digits, precision after a period (including an asterisk that consumes an argument), left-justification flag, zero-padding flag, and length modifiers for character, decimal, and other conversion types.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `parse_format_specifiers`: Reads format specifiers from a string via pointer a3, handling decimal digits, precision after a period (including an asterisk that consumes a long from the argument list at offset -4 of the frame), and length modifiers for long, short, and char.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `parse_format_string_tokens`: Reads bytes sequentially from a format string via pointer a3, updates a character counter at offset negative 20 of the frame by adding the current token value minus 48 after calling a routine at address 28158, and checks bit 2 of a lookup table at 9953 indexed by the token to decide whether to loop back.
- `frag_cmp_bne_movea_addq_move_ext_bra`: Short code fragment that compares d4 with 104, then branches if the last result was not zero, then copies a3 to a0, then adds 1 to a3, then copies the memory at a0 to d0, then sign-extends d0 (2 times in a row), then copies d0 to d4, then copies d4 to d0, then jumps to another point in the code.
- `frag_move_bra`: Short code fragment that copies 8 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 10 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies 16 to the memory at an offset from a5, then jumps to another point in the code.
- `format_string_with_width`: Stores -10 at offset negative 32 of the frame pointer, then pushes four arguments (the format string pointer from offset negative 221, a width value of negative 10, and two other parameters) onto the stack and calls a formatting routine.
- `parse_null_terminated_string_argument`: Reads a pointer from the stack frame at offset -4 in a5, advances the stack pointer by 4, then loads the pointed-to address into a1 and stores it at offset -24 of the frame.
- `frag_movea_addq_move_lea_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then adds 4 to the memory at an offset from a5, then copies the memory at a0 to d4, then loads the address of the memory at an offset from a5 into a0, then copies a0 to the memory at an offset from a5, then copies d4 to the memory at a0, then jumps to another point in the code.
- `dispatch_format_specifier`: Reads a format specifier code from register d0 and branches to one of several handlers that parse different argument types (character, string, decimal, octal, unsigned, hex) from a stack frame accessed via a5, then calls a character-output function pointer stored in a2 for each resulting character up to a width limit.
- `formatted_output_via_char_callback`: Formats output by computing a clamped character count from a maximum-width field, optionally emitting leading padding characters (space or zero) via a callback function pointer in a2, copying literal characters from a format string until null terminator or width limit, and processing percent-specifier sequences with flags for left-alignment, sign handling, and zero-padding.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_jsr_cmp_addq_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls the routine whose address is in a2, then compares d0 with an address, then adds 4 to a7, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `frag_addq_move_subq_cmp_bgt_clr_bra`: Short code fragment that adds 1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then subtracts 1 from the memory at an offset from a5, then compares d0 with the memory at an offset from a5, then branches if the comparison was greater, then clears the memory at an offset from a5, then jumps to another point in the code.
- `print_null_terminated_string_loop`: Loops reading successive bytes from a pointer stored at offset negative 24 in a5, advancing the pointer by one each iteration, sign-extending each byte to a long and passing it as an argument via the stack to a routine called through register a2.
- `process_frame_entry_with_bounds_check`: Increments a 32-bit counter at offset -20 in a5, then loads a pointer from offset -24 and tests the byte it points to; if that byte is zero it skips ahead.
- `frag_pea_jsr_cmp_addq_bne_moveq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls the routine whose address is in a2, then compares d0 with an address, then adds 4 to a7, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `frag_addq_move_subq_cmp_bgt_bra`: Short code fragment that adds 1 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then subtracts 1 from the memory at an offset from a5, then compares d0 with the memory at an offset from a5, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_move_jsr_cmp_addq_bne_moveq_bra_2`: Short code fragment that copies d4 to the stack, then calls the routine whose address is in a2, then compares d0 with an address, then adds 4 to a7, then branches if the last result was not zero, then loads 255 into d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `divide_with_sign_adjustment`: Saves registers d1 and d4 on the stack, clears d4, then negates d0 if it is negative (incrementing d4 as a sign-tracking flag) and negates d1 if it is also negative.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32_bit_unsigned`: Divides a 32-bit value in d0 by a 16-bit divisor in d1, returning the quotient in d0 and remainder in d1.
- `swap_and_rotate_words_2`: Swaps the high and low words of a value, then repeatedly doubles a pair of words while propagating carry and performing conditional subtractions fifteen times.
- `multiply_32_bit_values_3`: Multiplies two 32-bit register values by splitting each into 16-bit halves and summing the cross products with the low-half product, which yields the low 32 bits of the full product.
- `frag_subq_move_movem_unlk_rts`: Short code fragment that subtracts 1 from a2, then copies 45 to the memory at a2, then copies a2 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 811520-815104 (code never loaded by a reference run)

- `render_rows_with_callback_dispatch`: Iterates over rows from offset -50 to 119 in steps of 8 and then additional rows in steps of 7, calling a callback through a dispatch table for each row with parameters including a color value of 127.
- `invoke_callback_dispatch_table`: Calls three function pointers stored at offsets 12, 8, and 16 of the stack frame, passing data from offsets 24, 34, 30, 20, 42, and a constant 127 as arguments.
- `wait_for_vertical_blank_bands`: Loops a number of times given by a parameter at offset 10 of the stack frame.
- `load_and_initialize_manx_module`: Allocates memory sized by multiplying a global value at b06 by 6, storing the result in a global pointer.
- `parse_string_buffer_into_tokens`: Allocates memory for a string constructed from a source pointer and an offset, copies it into the new buffer, then parses that buffer into whitespace-delimited tokens (handling double-quoted strings) and builds an array of pointers to each token in a separate allocation.
- `open_icon_window_interface`: Calls an icon.library function to open a window handle stored in a global variable, then retrieves a disk-object pointer from offset 36 of the second stack argument, looks up a named object via two library calls, allocates memory for an attribute array sized by the returned count, stores the result into fields at offsets 156 and 164 of the structure in a2, registers a callback, and releases the disk object.
- `dispatch_callback_and_call_helper`: Copies d0 into d5, sets up a stack frame, and tests a global function pointer at an absolute address.
- `multiply_32_bit_values_4`: Multiplies two 32-bit values from d0 and d1 using four 16-bit partial products (low-by-low, low-by-high, high-by-low, high-by-high) accumulated into a 32-bit result in d0.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 816128-877056 (code never loaded by a reference run)

- `initialize_and_call_handler`: Sets data register d0 to the value 56, creates a stack frame, calls a disk probe routine that initializes a global variable and tests drive indices, then calls another routine with the saved argument before returning.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_3`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `poll_fire_button_with_pra`: Sets CIAA_PRA to all-ones, computes an inverted bit pattern by shifting 8 left by the low 6 bits of a parameter and adding 128 or 129, then writes it to CIAB_PRB. It enters a loop up to 82 iterations that tests bit 4 of CIAA_PRA; if the bit is set it toggles CIAB_PRB between two inverted patterns and increments a counter, otherwise it breaks out.
- `probe_disk_drive_builtins_alt`: Identical logic to the routine at R3 but operating on a different global table starting at address 15648: initializes the count word to 8, probes indices 1 through 3, stores bitmask values into the alternate table, and writes the final entry count to the global word at 15658.
- `allocate_and_copy_table_entries`: Allocates a memory block via a helper routine, then loops from zero up to a count stored at offset 16 of the stack frame, repeatedly calling the allocation helper with type 4 and a size from offset 12 to fill each entry into the allocated buffer.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `poll_disk_drive_table_alt`: Identical logic to the routine at R4 but using the alternate global table at address 15648 and its associated count at 15658 and index at 15660: loops through entries calling a check subroutine, advances the ring-buffer index with wraparound, reads bitmasks from the alternate table, and calls two subroutines per iteration.
- `allocate_and_zero_memory_block_2`: Checks a 16-bit value at offset 8 on the stack; if non-zero it makes a trap-zero call with d0 from offset 4 and d1 set to zero, then checks whether the result is negative-one.
- `invoke_trap_zero_subroutines`: Contains two sequential code paths.
- `execute_trap_with_fixed_d1_3`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_3`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_trap_zero_variants`: Contains three sequential code paths that each save all general-purpose and address registers, execute trap zero with different parameters, restore registers, and return.
- `invoke_trap_zero_call_nine`: Saves all general-purpose and address registers, loads the value 9 into d1, executes a trap-zero system call, restores the registers, and returns.
- `invoke_trap_zero_passthrough`: Makes a single trap-zero system call with parameters already set by the caller in registers, then returns the result without any additional processing or register saving.
- `frag_link_movea_move_asl_tst_bne_unlk_r`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to d0, then shifts d0 left by 3, then copies d0 to the memory at an offset from a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `iterate_and_dispatch_entries`: Loops over an array of entries indexed by a counter stored at offset -6 from a5, checking each entry's pointer for nonzero and testing a bitmask byte at offset 4 against the current index.
- `check_flag_call_on_minus_one`: Tests a word flag at offset -12212 from a4; if nonzero, pushes two arguments onto the stack and calls a function through a pointer at offset -12222 from a4.
- `frag_link_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `call_twice_then_test_bit`: Tests a word flag at offset -12212 from a4; if nonzero, calls a function through a pointer at offset -12222 from a4 twice with different arguments (the second time with the raw parameter and the first time with it shifted right by 8 bits).
- `frag_clr_movem_move_rts_2`: Short code fragment that clears d0, then restores saved registers from the stack, then copies d0 to the stack, then copies the top of the stack to d0, then returns.
- `wait_for_blitter_2`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `process_bitmask_entries_loop`: Reads a count from byte 5 and a bitmask byte from offset 4 of a structure passed on the stack, then loops count times over an array starting at offset 8.
- `frag_move_bsr_rts`: Short code fragment that copies 0 to the memory at an offset from a1, then copies 256 to the memory at an offset from a1, then copies 0 to the memory at an offset from a1, then copies the memory at a2 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then calls another routine, then returns.
- `frag_move_rts_4`: Short code fragment that copies 2544 to the memory at an offset from a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at a2 to the memory at an offset from a1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_ori_sub_move_movem_rts`: Short code fragment that merges 128 into the memory at an offset from a5, then subtracts the memory at an offset from a5 from d3, then copies d3 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `swap_bytes_via_lookup_table`: Performs a nested loop that swaps pairs of bytes through an indirect lookup table in a2.
- `frag_link_movea_tst_beq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then tests the memory at an offset from a0, then branches if the last result was zero, then loads 1 into d0, then removes the stack frame held in a5, then returns.
- `allocate_memory_for_structure`: Computes a rounded-up size from a word at offset 8 of a structure (adding 15, dividing by 8, masking to even), calls another routine with that size and a type constant of 65538, then passes the result to yet another allocation routine.
- `frag_moveq_bra`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_move_nop_andi_rts`: Short code fragment that copies 8 to a fixed memory address, then pauses for one no-operation step (2 times in a row), then masks a fixed memory address with 191, then pauses for one no-operation step (2 times in a row), then returns.
- `frag_ori_nop_moveq_dbra_andi_rts`: Short code fragment that merges 64 into a fixed memory address, then pauses for one no-operation step (2 times in a row), then loads 100 into d1, then loops back while counting down d1, then masks a fixed memory address with 191, then pauses for one no-operation step (2 times in a row), then returns.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_pea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `unlink_node_from_doubly_linked_list`: Takes a single node pointer from offset 8 of the stack frame.
- `frag_link_movea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.
- `frag_btst_beq_bsr_moveq_rts`: Short code fragment that tests bit 7 of d1, then branches if the last result was zero, then calls another routine, then loads 0 into d0, then returns.
- `frag_move_cmpi_beq_rts`: Short code fragment that copies 32896 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_move_rts_5`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then returns.
- `frag_link_move_or_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies a fixed memory address to d0, then merges 32768 into d0, then copies d0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_pea_bra_2`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_btst_beq_movea_move_jsr_addq_movem`: Short code fragment that tests bit 0 of the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_btst_beq_movea_move_jsr_addq_movem_2`: Short code fragment that tests bit 0 of the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a3 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `select_entry_from_table`: Compares a word at offset 64 of a structure in a2 with a byte parameter from the stack; if they differ, it indexes into a pointer table at offset 36 using the parameter multiplied by 4 and stores the result at offset 40.
- `frag_link_movem_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then tests the memory at an offset from a5, then branches if the last result was not zero, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_tst_ble_moveq_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the comparison was less or equal, then loads 0 into d7, then jumps to another point in the code.
- `update_scroll_and_reposition_objects`: Iterates over an 11-entry table of scroll values, calling another routine to compute each delta and subtracting it from a global horizontal offset.
- `process_linked_list_node`: Reads a pointer from the address in a2 into a3, compares the 16-bit value at offset 20 of the node against 319 and checks bits masked by 21 at offset 24; if both conditions pass it calls two subroutines with the node and a global variable, then looks up an entry from a table indexed by d7 and calls another subroutine with the node's field at offset 8.
- `spawn_parallax_layer_objects`: Iterates through a table of 11 entries, calculating a horizontal offset by adding an object's width and subtracting a scroll value; if the result exceeds zero, it allocates a new object structure from a pool, initializes its fields including a type flag of two, links it into a list, and removes the original source object.
- `frag_addq_cmp_blt_bra`: Short code fragment that adds 1 to d7, then compares d7 with 11, then branches if the comparison was less, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d7, then jumps to another point in the code.
- `update_scroll_position_and_spawn_objects`: Updates a global scroll offset by adding a value retrieved via a function call, then iterates through an object list to adjust positions based on this scroll delta.
- `process_object_list`: Iterates through a linked list of objects pointed to by a2, checking if their velocity or timer values have expired.
- `spawn_parallax_layer_objects_2`: Iterates through an index of up to 11 entries, allocating objects for those whose position minus a reference value is less than 320.
- `frag_addq_cmp_blt_bra_2`: Short code fragment that adds 1 to d7, then compares d7 with 11, then branches if the comparison was less, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `push_value_and_call_helpers`: Pushes the long at offset 8 of the frame pointer onto the stack and calls a routine, then pushes the constant 26 as a parameter along with the same value and calls another routine.
- `frag_link_tst_bne_unlk_rts_4`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `push_value_and_call_helpers_variant`: Pushes the long at offset 8 of the frame pointer onto the stack and calls a routine, then pushes the constant 14 as a parameter along with the same value and calls another routine.
- `frag_ori_movem_unlk_rts`: Short code fragment that merges 24676 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_ori_movem_unlk_rts_2`: Short code fragment that merges 24678 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_btst_beq_move_jsr_addq_movem_unlk`: Short code fragment that tests bit 0 of the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a3 to the stack, then calls another routine, then adds 4 to a7, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `allocate_mover_or_report_error`: Calls a function through a jump table using a global variable as argument.
- `frag_tst_beq_move_jsr_addq_bra`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then copies a2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_pea_addq_bsr_bra`: Short code fragment that copies a2 to a fixed memory address, then pushes the address of a fixed memory address onto the stack, then copies a2 to d0, then adds 8 to d0, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then copies a2 to d0, then jumps to another point in the code.
- `frag_movea_move_subq_dbra_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `create_mover_from_template`: Allocates two structures, copies fields from a source structure into the second one (including offset 68 adjusted by plus or minus 10 based on bit 0 of offset 67), initializes sub-fields, and calls three routines to register and initialize the new mover.
- `copy_fields_from_source_structure`: Copies a word at offset 68 (plus 10) and a word at offset 70 (minus 1) from the source structure in a3 into the destination structure pointed to by d5, along with a byte at offset 74 and a constant 5 at offset 78.
- `conditionally_create_child_structure`: Loads a pointer from offset 8 of the argument structure in a2, checks whether the longword at offset 12 is zero, and if so calls another routine passing both structures as arguments, then stores the returned pointer into offset 8 of the loaded child structure.
- `conditionally_call_handler_by_flags`: Tests bit 7 of a byte at offset 21 within a nested structure reached through the frame pointer.
- `frag_btst_beq_movea_move_jsr_addq_unlk`: Short code fragment that tests bit 0 of the memory at an offset from a2, then branches if the last result was zero, then copies the memory at an offset from a2 to a0, then copies the memory at an offset from a0 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to a2, then removes the stack frame held in a5, then returns.
- `clear_fields_in_two_structures`: Tests the pointer at offset 12 of the structure in a3; if nonzero it clears the long at offset 16 of that pointed-to structure.
- `frag_movea_move_tst_bne_suba_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts d0 from a0, then copies a0 to d0, then subtracts 1 from d0, then returns.
- `divide_by_repeated_shift_subtract`: Swaps the high and low words of two 32-bit values in d0 and d1, then loops 16 times doubling a 64-bit pair while propagating carry.
- `multiply_full_32_bit_values`: Multiplies two 32-bit values from d0 and d1 by computing all four cross-products of their 16-bit halves using mulu.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 878080-879616 (code never loaded by a reference run)

- `rotate_and_set_bit_conditionally`: Loads a local address into a2, rotates d0 left by 2 bits, and if no carry results it tests a word at that address.
- `frag_move_dbra_rts_3`: Short code fragment that copies d0 to the memory at a2, then loops back while counting down d1, then returns.
- `unpack_interleaved_bit_planes`: Reads words from the source buffer in a0, extracts alternating bit groups using a mask of 21845 and right-shift by one for the first loop, then masks without shifting for the second loop.
- `interleave_masked_words_from_buffers`: Loops over a count in d0, reading words from two source pointers in a0 and a2 (offset by twice the count).
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 16 to a fixed memory address, then copies 258 to a fixed memory address, then returns.
- `frag_move_bset_rts`: Short code fragment that copies a location in the code to d0, then sets bit 15 of d0, then copies d0 to a fixed memory address, then returns.
- `frag_lea_move_btst_beq_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 48 to the memory at a0, then copies 11 to the memory at an offset from a0, then copies 137 to the memory at an offset from a0, then tests bit 0 of the memory at an offset from a0, then branches if the last result was zero, then copies 136 to the memory at an offset from a0, then returns.
- `toggle_cia_port_b_bit_seven`: Tests a flag at offset 24 of the structure in a6; if zero it clears bit 7 of the CIAB_PRB register, then writes a computed value (OR of two constants XORed with 127) back to that register.
- `frag_move_or_not_clr_rts_2`: Short code fragment that copies 255 to a fixed memory address, then copies a location in the code to d0, then merges a location in the code into d0, then inverts d0, then copies d0 to a fixed memory address, then clears the memory at an offset from a6, then copies 255 to a fixed memory address, then returns.
- `write_ciab_port_and_decrement_counter`: Computes the bitwise complement of the OR of constant 129, a global word at offset 4, and a global word at offset 908, then writes the result to CIAB_PRB. It toggles bit 0 of that value, writes it again to CIAB_PRB, calls another routine, and decrements a longword counter at a PC-relative address.
- `frag_move_andi_beq_bsr_bra_2`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 16, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_lea_clr_rts_2`: Short code fragment that loads the address of a location in the code into a0, then clears the memory at a0, then returns.
- `compare_two_strings_case_insensitively`: Reads bytes from two buffers pointed to by a0 and a1, converts any byte in the range 97–122 to uppercase by masking with 223, and compares them.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_move_not_dbra_rts_3`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_move_andi_beq_bset_rts_2`: Short code fragment that copies a fixed memory address to d1, then masks d1 with 4096, then branches if the last result was zero, then masks d0 with 255, then sets bit 9 of d0, then copies d0 to a fixed memory address, then returns.
- `chain_two_routine_calls_2`: Calls two other routines in sequence and returns.
- `frag_move_dbra_movem_rts`: Short code fragment that copies the memory at a4 (advancing a4) to the memory at a5 (advancing a5), then loops back while counting down d5, then copies the top of the stack to d0, then restores saved registers from the stack, then returns.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 880128-880640 (code never loaded by a reference run)

- `frag_move_tst_bne_rts_2`: Short code fragment that copies the top of the stack to d1, then tests d1, then branches if the last result was not zero, then returns.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown)

- `frag_lea_move_rts_3`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at an offset from a7 to the memory at a0, then returns.
- `frag_movea_move_movem_bsr_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `initialize_free_block_list`: Zeroes a number of longwords equal to d0 divided by 4 at the buffer pointed to by a0, then stores a0 into a global variable and builds a linked free-block header: it writes a self-pointer at offset 4, sets the size field at offset 8 to the original d0 minus 12, places the constant 12 at offset 2, and stores a pointer to the trailer node (at offset 12 from the buffer start) into the block.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown)

- `frag_lea_lsl_adda_jsr_rte_2`: Short code fragment that loads the address of a location in the code into a6, then loads the address of a location in the code into a1, then shifts d1 left by 2, then adds d1 to a1, then adds the memory at a1 to a1, then calls the routine whose address is in a1, then returns from the exception.
- `frag_tst_bne_move_movea_dbra_moveq_rts`: Short code fragment that tests d0, then branches if the last result was not zero, then copies 1539 to d0, then copies a location in the code to a1, then copies a location in the code to a0, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then loops back while counting down d0, then loads 0 into d0, then returns.
- `frag_move_lea_rts_2`: Short code fragment that copies d0 to the memory at a0, then loads the address of a location in the code into a0, then copies 65535 to the memory at a0, then returns.
- `accumulate_offsets_and_dispatch`: Loops over an index table pointed to by a1, adding the longword at each indexed offset in the base address held in a0 by the value in d2, then calls the function whose address is stored at the first longword of the base address and executes two supervisor-call traps with d1 set to 1.
