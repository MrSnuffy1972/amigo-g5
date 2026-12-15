# Game 5024 (Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05024). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 129 of 129 named (0 author symbols), 129 of 129 described (15 by rule, 75 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 113664 bytes, 98 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5232 of 5235 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 17427 |
| code | 18828 |
| data | 1762869 |
| padding | 44 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf:bootblock | 1 | 35 | 3 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock | 1 | 7 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf boot-block load | 1 | 280 | 20 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf boot-block load | 1 | 115 | 5 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load | 1 | 92 | 2 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 764416-777216 (code never loaded by a reference run) | 1 | 2208 | 46 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 777728-810496 (code never loaded by a reference run) | 1 | 1629 | 30 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 811520-815104 (code never loaded by a reference run) | 1 | 567 | 7 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 816128-877056 (code never loaded by a reference run) | 1 | 401 | 15 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 878080-879616 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 880128-880640 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1752 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: the boot block reads 14336 bytes from disk offset 881664 to an address (found statically); recovered as a unit
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: bytes 764416-777216 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: bytes 777728-810496 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: bytes 811520-815104 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: bytes 816128-877056 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: bytes 878080-879616 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: bytes 880128-880640 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: 8 logged loads cover 131072 bytes of the image
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: blocks 11-1492 (bytes 5632-764416) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.11)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: blocks 1518-1518 (bytes 777216-777728) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: blocks 1583-1584 (bytes 810496-811520) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: blocks 1592-1593 (bytes 815104-816128) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: blocks 1713-1714 (bytes 877056-878080) hold ASCII text
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 512 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 1024 bytes decode)
- Running Man, The (1989)(Grandslam)[cr WOW][h Robocop BBS][b release]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf: blocks 1750-1759 (bytes 896000-901120) hold ASCII text
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: 1 logged loads cover 3072 bytes of the image
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 11-23 (bytes 5632-12288) outside the filesystem hold data, not code (opcode density 0.014, entropy 5.55)
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 25-440 (bytes 12800-225792) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.15)
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 443-1759 (bytes 226816-901120) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.53)
- 5 never-loaded region(s), 64512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf:bootblock

- `configure_boot_block_segment`: Calls a routine to copy ROM and reset chip, then stores segment parameters into a structure pointed to by a1 including values of 2 at offset 28, 4608 at offset 36, an address at offset 40, and 1024 at offset 44.
- `copy_rom_and_reset_chip`: Disables interrupts, loads the supervisor stack pointer from a global vector, then copies longwords from chip memory at address a fixed address to RAM starting at 256 until the source reaches a fixed address.
- `configure_and_call_loaded_segment`: Sets fields in a structure pointed to by a1, including a 16-bit value of 2 at offset 28 and 32-bit values of 14336, an address, and an address at offsets 36, 40, and 44 respectively, then calls a routine via an offset in the base structure.

### Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 3072 to the memory at an offset from a1, then calls another routine (2 times in a row), then jumps to another point in the code.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf boot-block load

- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then masks d0 with d6, then masks d1 with d6, then shifts d0 left by 1, then merges d0 into d1, then returns.
- `compute_xor_checksum_masked`: XOR-accumulates d0+1 longwords read sequentially from the buffer in a0 into d1, then masks the result with a value in d6 and returns it in d0.
- `swap_buffer_longword_pairs`: Loops 128 times swapping longwords between two buffers pointed to by a0 and a1, advancing both pointers each iteration.
- `compare_strings_case_insensitive`: Compares two null-terminated strings pointed to by a0 and a1 byte-by-byte, converting lowercase letters (range 97 to 122) to uppercase by masking with 223 before comparing.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_boot_block_data`: Checks a global flag; if set it writes a repeating inverted pattern to the custom color register in a loop 20000 times.
- `calculate_and_store_boot_parameters`: Divides a value from a pointer in a1 by 6014, stores the result plus two in offset 12 of a6, stores the remainder of that division swapped into offset 20 of a6, copies a value from offset 4 of a1 to a6, calls another routine, and sets offset 8 of a6 to 1 before returning.
- `frag_move_not_dbra_rts`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_clr_move_bra`: Short code fragment that clears a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_rol_bcs_tst_bne_bset_clr`: Short code fragment that loads the address of a location in the code into a2, then copies 7 to d1, then rotates d0 left by 2, then branches if the carry flag is set, then tests the memory at a2, then branches if the last result was not zero, then sets bit 2 of d0, then clears the memory at a2, then jumps to another point in the code.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the memory at a2, then loops back while counting down d1, then returns.
- `interleave_bit_masked_words`: Reads d0+1 words from the source buffer in a0 and writes them to the destination in a1.
- `combine_alternating_bits`: Combines two word streams into a destination block using a bit mask of 21845, processing data in a loop until a counter reaches zero.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then copies 32770 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 16 to a fixed memory address, then copies 258 to a fixed memory address, then returns.
- `frag_bsr_move_bset_rts`: Short code fragment that calls another routine, then copies a location in the code to d0, then sets bit 15 of d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the stack, then copies 16384 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `initialize_disk_drive_direction`: Checks a 16-bit flag at offset 24 of the structure in a6; if zero, writes 127 to CIAPRB, then computes a direction byte by ORing a global value with 8, XORing with 127, and writing it back to CIAPRB. If the flag is still zero afterward, it sets the flag to 1 and calls a delay subroutine 20 times in a loop.
- `frag_move_or_not_clr_rts`: Short code fragment that copies 255 to a fixed memory address, then copies a location in the code to d0, then merges 8 into d0, then inverts d0, then copies d0 to a fixed memory address, then clears the memory at an offset from a6, then copies 255 to a fixed memory address, then returns.
- `pulse_disk_drive_stepper`: Writes a computed step-direction byte to CIAPRB by combining constants 129 and 8 with a global value, then inverts bit 0 and writes again to pulse the stepper motor.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf boot-block load

- `advance_periodic_event_counter`: Decrements an 8-bit countdown in a global variable; when it reaches zero, resets it to 6.
- `decrement_and_reload_counter`: Calls another routine, then decrements a global 16-bit counter at offset 704.
- `setup_blt_bitplane_copy`: Calls a setup subroutine with source and destination pointers near a fixed address, then configures the Custom blitter registers: clears BLTAMOD and BLTDMOD, sets BLTCON0 from a global value ORed with 2544 (enable copy mode), zeroes BLTCON1, loads BLTAPTH and BLTDPTH with the pointers, and writes 12824 to BLTSIZE to start a 50-longword by 2-bit-wide blit.
- `render_font_row_to_bitplane`: Searches a character index in a lookup table starting at a global address, then for each of 8 rows reads a font byte from the glyph data (spaced 40 bytes apart), tests a bit selected by a rotating offset in a global counter, and fills 32 longwords with either all-ones or all-zeros into the bitplane destination.
- `frag_lea_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load

- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `rotate_bitwise_xor_accumulate`: Loops sixteen times, shifting a value in d0 right through carry into d2 while XOR-ing each rotated bit into an accumulator in d5.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 764416-777216 (code never loaded by a reference run)

- `frag_ori_nop_link_jsr_move_addq_unlk_rt`: Short code fragment that merges 200 into d0, then pauses for one no-operation step (2 times in a row), then creates a stack frame in a5, then calls another routine, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `read_disk_track_sector_data`: Sets CIAPRB to 255, calls a delay routine, then computes a track-select byte from a parameter shifted left by 8 and writes its complement to CIAPRB. It loops up to 82 times reading CIAA_PRA bit 4 (track zero); if that bit is never seen, it performs additional step pulses with delays and returns 1, otherwise it resets the drive and returns 0.
- `initialize_audio_channel_table`: Contains multiple sequential sub-functions: the first stores 8 into a global word and loops calling another routine for indices 1 through 3, storing shifted values of 8 into a table at offset 8964 when the call returns nonzero, then terminates the table with a zero entry.
- `process_table_entries_recursive`: Calls an external function with values from the stack frame, then allocates memory via another routine, iterates over entries calling itself recursively with parameters one and four, accumulates results into a buffer indexed by a counter compared against a limit at offset negative sixteen of the frame, frees the allocated block, and returns the buffer pointer.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_table_call_handler`: Iterates over a table of word-sized entries starting at a global base address, using an index stored in a second global variable that wraps to zero when it reaches the count stored in a third global variable.
- `allocate_and_zero_memory_block`: Calls the memory allocation trap with function 0 to allocate a block of a given size; if allocation fails (result is -1), pushes 1 and returns.
- `invoke_memory_trap_variants`: Contains two sequential code paths: the first reads a pointer from offset 4 and a value from offset 8 of the caller's frame, saves registers d1-d7/a1-a6, sets d1 to 1, and executes trap 0; the second path saves the same registers, sets d1 to 2, and executes trap 0.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_memory_trap_functions_five_six`: Contains three sequential code paths that each save registers d1-d7/a1-a6, set d1 to a different constant (5, 6, or 7), and execute trap 0.
- `invoke_system_call_nine`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `manage_doubly_linked_list_nodes`: Contains three sequential routines: the first two are thin wrappers that save registers, invoke the Exec supervisor vector with function 10 or 11 respectively, and return.
- `free_all_nodes_in_circular_list`: Reads a node pointer from offset 8 of the stack frame and exits if it is null.
- `allocate_and_initialize_list_node`: Calls an allocation routine with size 24 and a memory type constant, storing the result in a local variable.
- `free_first_node_in_list`: Reads a list head pointer from offset 8 of the stack frame.
- `build_linked_list_of_nodes`: Calls an allocation routine to create a head node and stores the result in a global variable at offset 8294.
- `splice_node_into_doubly_linked_list`: Inserts a new node (from offset 12 of the frame) into a doubly linked list at the position of an existing node (from offset 8).
- `unlink_node_from_list`: Reads a node pointer from offset 8 on the stack frame, copies the next pointer of that node into the forward link field of the following node, and copies the previous pointer into the backward link field of the preceding node, effectively removing the target node from a doubly linked list.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.
- `free_resources_and_clear_globals`: Pushes a constant of 20, reads a global pointer at offset 10342, and calls a system vector to free it.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (2 times in a row), then removes the stack frame held in a5, then returns.
- `frag_link_jsr_tst_bne_bra_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (3 times in a row), then tests d0, then branches if the last result was not zero, then jumps to another point in the code, then copies 1 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `load_and_read_music_file_chunk`: Allocates a 24-byte block via an allocation routine using memory type a fixed address, stores the result through a pointer at offset 12, and returns 0 on failure.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `load_six_sound_effect_chunks`: Calls another routine six times in sequence, each time passing a size constant (8000, 3000, 3000, 3000, 5000, or 3000), a pointer to a global variable at successive offsets starting at 8258, and a pointer to a name string.
- `free_six_memory_blocks`: Tests six global variables at consecutive offsets starting from an absolute address; for each nonzero pointer, it pushes a size constant onto the stack along with the pointer and calls a deallocation routine.
- `load_track_data_into_table`: Calls an external function with a mode constant and a filename from a structure at offset 16 on the stack to open a file.
- `free_four_table_entries_via_callback`: Loops four times over a local index, checking each slot in a global table at address 8932 (with 32-byte stride).
- `load_music_file_and_parse_chunks`: Opens a music file by calling another routine with two filename strings, reads and validates the FORM header, then loops reading chunk headers.
- `compute_audio_sample_offset`: Reads the low three bits of a byte at offset 11 of the frame, uses it as an index into a word table to obtain a sample value in d4, then optionally calls another routine with that value and divisor 3 and shifts the result right by one.
- `initialize_four_word_tables`: Initializes an 8-entry word table starting with 112, where each subsequent entry is half the previous one.
- `play_audio_sample_sequence`: Loops through a sequence of audio sample entries indexed by a counter stored at offset 12 of the input structure, resetting the counter when it reaches the total count at offset 4.
- `initialize_audio_channels_and_spawn_voice`: Writes 15 to the DMA control register to enable audio DMA, then initializes three channel structures in global memory at offsets 8432, 8464, and 8496 with pointers to a shared buffer at offset 9062 and period values of 32, 32, and 20.
- `allocate_and_link_resource_nodes`: Clears three global pointers and a counter, then loops up to 4 times allocating nodes via another routine; each successful allocation is spliced into a linked list headed by a global pointer.
- `process_timed_event_queue`: Checks a global flag; if nonzero it increments a counter and walks a linked list of event nodes, calling each node's handler function at offset 12 when the node's timestamp field is not greater than the counter.
- `set_data_pointer_and_call`: Loads the address of a global data area into register a4 and returns.
- `format_integer_as_decimal_string`: Converts a signed 32-bit integer into its decimal ASCII representation by repeatedly dividing by 10 via another routine and storing each digit character from a lookup table at offset 8202 backwards into a buffer.
- `divide_32bit_unsigned_pair`: Divides two 16-bit unsigned values packed in d0 and d1 by a third value; if the divisor is nonzero it performs two successive divu instructions to produce quotient and remainder pairs, otherwise it shifts and subtracts in a loop of up to sixteen iterations to perform a long division, returning the result packed across d0 and d1.
- `release_resource_table_entries`: Loads the address of a global table at offset 8318 into a0, then iterates forward in steps of 22 bytes calling another routine on each entry.
- `release_and_reset_resource_node`: Reads a pointer from offset 8 of its frame and returns minus one if null.
- `write_byte_to_resource_node`: Writes a single byte into a resource node's buffer, handling flush-on-full for type-1 nodes via an output call, and marks the node as errored on failure.
- `free_linked_list_chain`: Walks a linked list starting from a global head pointer.
- `allocate_and_push_linked_node`: Allocates memory for a node, stores its own address as the first field of the node and the caller-supplied pointer at offset four, then prepends the node to a singly-linked list via a global head pointer.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 777728-810496 (code never loaded by a reference run)

- `initialize_and_dispatch_with_argument`: Sets the low byte of d0 to an immediate value of 112, then calls another routine via PC-relative jsr.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_2`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `send_disk_step_pulses`: Writes to CIAB_PRB to select a drive side, then loops up to 82 times pulsing the step line via CIAA_PRA bit 4 checks and CIAB_PRB writes derived from a parameter at offset 10 of the frame.
- `build_disk_drive_table`: Loops up to three times, calling another routine for each iteration; on success stores a value of eight shifted left by the loop index into successive 16-bit entries of a global table starting at an absolute address.
- `process_table_entries_recursive_copy`: Calls an external function with values from the stack frame at offsets twelve and sixteen, then allocates memory via another routine, iterates over entries calling itself recursively with parameters one and four, accumulates results into a buffer indexed by a counter compared against a limit at offset negative sixteen of the frame, frees the allocated block, and returns the buffer pointer.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_and_process_table_entries`: Loops over a global table whose length is stored in one global word, calling another routine on each entry's value; if that call returns nonzero it returns immediately with one.
- `allocate_and_zero_memory_block_2`: Calls trap zero with function code zero to allocate a memory block of the size given on the stack.
- `invoke_trap_one_or_two`: A two-entry routine: the first entry loads a size from offset 8 and a pointer from offset 4 of the frame, saves registers d1 through d7 and a1 through a6, then executes trap zero with function code one in d1.
- `execute_trap_with_fixed_d1_2`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_2`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_trap_five_six_seven`: A three-entry routine that dispatches to trap zero with function codes five, six, or seven in d1.
- `invoke_system_call_nine_2`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `invoke_trap_ten_eleven`: A two-entry routine: the first entry loads a word from offset 6 of the frame into d0, saves registers d1 through d7 and a1 through a6, then executes trap zero with function code ten in d1.
- `initialize_display_and_audio_systems`: Clears DMA control to disable all channels, then loops 8 times zeroing pairs of sprite data words in chip memory.
- `clear_all_global_data_tables`: Sequentially zeroes approximately fourteen separate global arrays of four-byte elements at fixed addresses, using indexed loops with counts ranging from three to thirty-one entries each.
- `allocate_two_chip_memory_blocks`: Calls another routine twice with arguments 320, 200, 4, and 255 pushed on the stack to allocate two chip memory blocks.
- `allocate_two_blocks_size_five`: Identical in structure to the previous routine but passes 5 instead of 4 as the third argument when calling another routine with parameters 320, 200, 5, and 255.
- `load_copper_list_and_palette`: Checks whether a global pointer is nonzero; if zero it calls another routine that may allocate chip memory blocks.
- `load_cop_display_resources`: Allocates chip memory for a COPPER display list and blits data from a packet into it, then allocates a second buffer and copies data into it.
- `copy_four_words_to_buffer`: Reads four consecutive 32-bit values starting at offset 8 of the structure pointed to by a global variable and writes each as two 16-bit halves (high word first, then low word) into a fixed destination table starting at an absolute address, advancing the destination pointer by 8 bytes per source word.
- `copy_five_words_to_buffer`: Reads five consecutive 32-bit values starting at offset 8 of the structure pointed to by a global variable and writes each as two 16-bit halves (high word first, then low word) into a fixed destination table starting at an absolute address, advancing the destination pointer by 8 bytes per source word.
- `copy_three_words_offset`: Copies three 32-bit words from a source table to a destination table starting at an offset of 74 from the destination pointer, splitting each word into two 16-bit parts.
- `register_resource_table_entries`: Calls another routine seven times in sequence, each time passing a different data-table address and a small integer constant (31, 8, 3, 4, 1, 26, 4), registering entries from the table into an internal list, then returns 1.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `allocate_audio_channel_group`: Allocates a structure of 40 bytes in chip memory tagged with type 65538; if allocation fails it returns zero, otherwise it initializes the structure via an external call, then loops over channels selected by bits in a mask byte at offset twenty-three, allocating audio resources for each set bit and failing by freeing the whole structure if any allocation returns zero.
- `free_audio_packet_chain_2`: Reads a word count from offset 0 of the structure in a0, shifts it left by 3 to compute a byte size, then loops over an array of longword pointers at offset 8.
- `free_audio_packet_chain`: Loops over an array of pointers advancing by four bytes each iteration; for each nonzero pointer it dereferences a sub-structure, frees its internal data via another routine if present, calls a system function with width and height fields from offsets eight and ten, then frees the outer structure itself.
- `free_audio_packet_memory`: Checks whether a pointer at offset 8 of the frame is nonzero; if so and if a sub-allocation exists at offset 36, it frees that sub-allocation with size 12 and then frees the main block of size 40 via another routine.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 811520-815104 (code never loaded by a reference run)

- `draw_sprite_strip_sequence`: Iterates through sprite strip data, calling a drawing routine for each strip at successive vertical positions stepping by 8 from -50 to 119, then draws six additional strips at position 119 with delays of 10 frames each, then cycles through seven offsets in steps of 7 from 135 to 359 while wrapping the offset index back after exceeding 14.
- `invoke_callback_function_pointers`: Calls three function pointers stored at offsets 12, 8, and 16 of the stack frame, passing data values from offsets 20, 24, 30, 34, 42 and a constant 127 as arguments, then toggles bit 0 of a global byte at an absolute address by subtracting its current value from 1.
- `wait_vpos_range_and_init`: Loops param_1 times, each iteration waiting for the vertical beam position from VHPOSR to pass through two ranges (20-30 and 50-60 scanlines).
- `load_and_initialize_main_port`: Allocates chip memory sized as 6 times a global count, initializes fields in the returned structure including setting word values at offsets 10 and 16 to 1.
- `parse_command_line_into_argv`: Allocates memory for a command-line string, copies an embedded template into it, appends a caller-supplied argument via a string-copy helper, then tokenizes the result by splitting on whitespace and handling double-quoted segments (including escaped quotes).
- `open_window_via_icon_library`: Opens the icon.library using another routine and stores the handle in a global variable; if successful, it retrieves disk-object information, looks up a resource with identifier 1005, allocates memory for an attribute array, fills fields at offsets 156, 160, and 164 of a structure pointed to by a2, then closes the icon-library handle and clears the global variable.
- `dispatch_callback_and_call_helper`: Copies d0 into d5, sets up a stack frame, and tests a global function pointer at an absolute address.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h Robocop BBS][b release].adf bytes 816128-877056 (code never loaded by a reference run)

- `initialize_disk_drive_table`: Sets the immediate value 56 into d0, sets up a stack frame, calls another routine to build a disk drive table (looping up to three times), pushes the return value, then calls a second routine before restoring the stack and returning.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_3`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `poll_cia_fire_button`: Selects a bit via the parallel port register, then polls bit 4 of the joystick port register up to 82 times while it is set, calling delay routines between reads, and returns whether the button was released before the count limit.
- `build_disk_sector_table`: Initializes a global table with 8 as the first entry, then loops up to 3 times calling another routine for each index; when that call returns nonzero it stores a shifted value into the next table slot.
- `allocate_fill_and_sum_block`: Allocates a memory block via a helper, fills it by repeatedly calling a sub-routine with type and size parameters, then loops over the entries summing their values into an accumulator buffer before freeing the block and returning the accumulated total.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `search_and_advance_disk_table`: Loops over a global count of entries, calling another routine with the frame argument each iteration; if that call returns nonzero it exits returning 1.
- `allocate_and_zero_memory_block_3`: Calls the operating system via a trap to allocate or query memory, then if successful zeroes out the allocated block word by word in a loop using a count derived from the size parameter at offset 4 of the stack frame.
- `invoke_trap_dispatch`: Saves register A0, reads a 32-bit value from offset 8 of the stack frame and replaces A0 with the pointer at offset 4, then saves D1-D7/A1-A6, sets D1 to 1, executes trap instruction 0, restores all registers and returns.
- `execute_trap_with_fixed_d1_3`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_3`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `dispatch_supervisor_trap_calls`: Contains three trap-dispatch stubs reached by fall-through or jump; each saves registers d1-d7 and a1-a6, loads parameters into a0 and d0 (the third also multiplies the value at offset 4 of the stack frame by the word at offset 12), sets d1 to five, six, or seven respectively, executes a supervisor-call trap, restores the saved registers, and returns.
- `invoke_system_call_nine_3`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `traps_and_concatenates_parameters`: Executes a trap instruction with vector zero, then returns a 32-bit value formed by concatenating the 16-bit parameter in the low word and the current contents of data register d1 in the high word.
