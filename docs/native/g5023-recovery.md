# Game 5023 (Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05023). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1802240 top-level bytes in 2 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 11 raw-word lines |
| Functions named and described | pass, 129 of 129 named (0 author symbols), 129 of 129 described (25 by rule, 93 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 0 of 0 (0.00%) |
| Recovered without load address (counted in proof 1, flagged) | 113664 bytes, 98 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5331 of 5334 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 17427 |
| code | 18828 |
| data | 1762876 |
| padding | 37 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf:bootblock | 1 | 35 | 3 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock | 1 | 7 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf boot-block load | 1 | 280 | 20 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf boot-block load | 1 | 115 | 5 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load | 1 | 92 | 2 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 764416-777216 (code never loaded by a reference run) | 1 | 2208 | 46 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 777728-810496 (code never loaded by a reference run) | 1 | 1629 | 30 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 811520-815104 (code never loaded by a reference run) | 1 | 567 | 7 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 816128-877056 (code never loaded by a reference run) | 1 | 401 | 15 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 878080-879616 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 880128-880640 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1752 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: the boot block reads 14336 bytes from disk offset 881664 to an address (found statically); recovered as a unit
- running man, the (1989)(grandslam)(disk 2 of 2)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: bytes 764416-777216 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: bytes 777728-810496 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: bytes 811520-815104 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: bytes 816128-877056 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: bytes 878080-879616 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: bytes 880128-880640 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: 8 logged loads cover 131072 bytes of the image
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: blocks 11-1492 (bytes 5632-764416) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.11)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: blocks 1518-1518 (bytes 777216-777728) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: blocks 1583-1584 (bytes 810496-811520) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: blocks 1592-1593 (bytes 815104-816128) hold ASCII text
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: blocks 1713-1714 (bytes 877056-878080) hold ASCII text
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 512 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 1024 bytes decode)
- Running Man, The (1989)(Grandslam)[cr WOW][h ACU - TFS]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf: blocks 1750-1759 (bytes 896000-901120) hold ASCII text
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


### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf:bootblock

- `boot_block_init_and_jump_segment`: Calls a subroutine to copy chip ROM and initialize hardware, then stores 2 at offset 28 of the structure in a1.
- `copy_chip_rom_and_init_hardware`: Raises the interrupt priority to supervisor level 3, loads the stack pointer from a global variable and copies it to USP, then loops copying longwords from chip RAM at address a fixed address to address 256 until the source reaches a fixed address.
- `configure_and_jump_loaded_segment`: Stores 2 at offset 28 of the structure in a1, sets fields at offsets 36, 40 and 44 to segment parameters, calls a routine via an offset from a6, writes a value to the DMACON register enabling DMA channels, jumps to code at address an address (the loaded segment entry point), then restores DMACON to a minimal value before returning.

### Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 3072 to the memory at an offset from a1, then calls another routine (2 times in a row), then jumps to another point in the code.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf boot-block load

- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then masks d0 with d6, then masks d1 with d6, then shifts d0 left by 1, then merges d0 into d1, then returns.
- `compute_xor_checksum_of_block`: XORs successive longwords from a buffer pointed to by a0 for d0 iterations, accumulating the result in d1, then masks the final value with a global variable in d6 and returns it in d0.
- `swap_longword_blocks_in_place`: Swaps 128 longwords between two buffers pointed to by a0 and a1 using a loop that reads one longword, writes the other buffer's value into it, and advances both pointers.
- `compare_strings_case_insensitive`: Compares two null-terminated strings byte by byte, converting lowercase letters (range 97 to 122) to uppercase by masking with 223 before comparison.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_boot_screen_and_tables`: Checks a global flag at offset 8 of a table; if set it jumps to an alternate path that writes color registers in a loop.
- `calculate_and_store_boot_parameters`: Reads a longword from eight bytes before the pointer in a1, divides it by 6014, stores the quotient plus two as a sign-extended word at offset 12 of the structure in a6, and stores the swapped remainder at offset 20.
- `frag_move_not_dbra_rts`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_clr_move_bra`: Short code fragment that clears a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_rol_bcs_tst_bne_bset_clr`: Short code fragment that loads the address of a location in the code into a2, then copies 7 to d1, then rotates d0 left by 2, then branches if the carry flag is set, then tests the memory at a2, then branches if the last result was not zero, then sets bit 2 of d0, then clears the memory at a2, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the memory at a2, then loops back while counting down d1, then returns.
- `expand_bitmask_to_word_pairs`: Reads words from a source buffer pointed to by a0 and expands individual bits into separate 16-bit output words written through a1.
- `combine_alternating_bits`: Combines two word streams into a destination block using a bit mask of 21845, processing data in a loop until a counter reaches zero.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then copies 32770 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 16 to a fixed memory address, then copies 258 to a fixed memory address, then returns.
- `frag_bsr_move_bset_rts`: Short code fragment that calls another routine, then copies a location in the code to d0, then sets bit 15 of d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the stack, then copies 16384 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `initialize_disk_drive_direction`: Checks a word at offset 24 of the structure in a6; if zero, writes 127 to CIAB_PRB, then computes a direction byte by ORing a global value with 8 and XORing with 127, writing the result back to CIAB_PRB. If the flag is still zero it sets it to 1 and calls another routine 20 times in a loop.
- `frag_move_or_not_clr_rts`: Short code fragment that copies 255 to a fixed memory address, then copies a location in the code to d0, then merges 8 into d0, then inverts d0, then copies d0 to a fixed memory address, then clears the memory at an offset from a6, then copies 255 to a fixed memory address, then returns.
- `pulse_disk_drive_step_direction`: Writes a computed byte to CIAB_PRB by combining 129, bit 3, and a global value then inverting, followed by toggling bit 0 of the same register.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf boot-block load

- `advance_periodic_word_loader`: Decrements a byte counter in a global variable; when it reaches zero the counter is reset to 6 and a pointer from a global variable is dereferenced.
- `decrement_counter_and_advance_data`: Calls another routine, then decrements a global word counter at an absolute address.
- `configure_blt_for_display_window`: Calls another routine with addresses near chip memory a fixed address, then programs the Amiga blitter registers: clears BLTAMOD and BLTDMOD, sets BLTCON0 from a global value ORed with 2544, clears BLTCON1, sets BLTAPTH and BLTDPTH to the computed addresses, and writes 12824 to BLTSIZE to start a blit of 50 by 24 pixels.
- `render_bitmapped_character_rows`: Searches a character table for a match with a given byte value, then uses the found index to select a row from a font pattern.
- `frag_lea_btst_bne_rts`: Short code fragment that loads the address of a fixed memory address into a6, then tests bit 14 of the memory at an offset from a6, then branches if the last result was not zero, then returns.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load

- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `rotate_bits_with_carry`: Loops sixteen times, decrementing a counter in d1 each iteration.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 764416-777216 (code never loaded by a reference run)

- `frag_ori_nop_link_jsr_move_addq_unlk_rt`: Short code fragment that merges 200 into d0, then pauses for one no-operation step (2 times in a row), then creates a stack frame in a5, then calls another routine, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `poll_joystick_fire_button`: Sets CIA port B to all outputs, then writes a shifted bit pattern derived from a parameter word at offset 10 of the stack frame to select a direction.
- `initialize_bitmask_table_entries`: Iterates values from 1 to 3, calling another routine for each and storing a bitmask of eight left-shifted by the current value into consecutive words of a global table at a fixed address when the call returns nonzero; then clears the next entry, stores the count, and zeroes an adjacent word.
- `dispatch_trap_and_sum_results`: The first entry point loads d0 and d1 from the stack frame, calls an indirect routine at address 2aea, then passes the result and another argument to a helper.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_table_calling_handler_per_entry`: Loops from index 0 up to a count stored in a global variable, calling another routine on each stack-frame argument; if that call returns nonzero it exits with 1.
- `allocate_and_zero_memory_block`: Checks a word at offset 8 of the stack; if nonzero it makes a trap-zero call with d1=0 to allocate a block, then if the returned pointer is not -1 it loops over the block clearing each word to zero using a dbra loop.
- `invoke_two_trap_dispatch_functions`: Contains two sequential code paths: the first loads a pointer from offset 4 of a stack argument structure, saves registers d1-d7/a1-a6, sets d1 to 1, and executes trap 0; the second path saves the same registers, sets d1 to 2, and executes trap 0.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_three_trap_dispatch_functions`: Contains three sequential code paths: the first loads a pointer from offset 4 of the stack frame, reads a value from offset 8, sets d1 to 5, and executes trap 0; the second reads offset 8 into d0, sets d1 to 6, and traps; the third loads a pointer from offset 4, multiplies it by the unsigned word at offset 12, sets d1 to 7, and traps.
- `invoke_trap_nine_dispatch`: Saves all general-purpose and address registers d1 through d7 and a1 through a6 onto the stack, loads 9 into d1, executes trap 0 to make a system call, restores the saved registers, and returns.
- `splice_node_in_doubly_linked_list_2`: Reads a node pointer from offset 8 of the stack frame, dereferences its forward link, and if that differs from itself calls another routine to unlink it; then either stores the forward pointer directly into the second argument at offset 12 when that is null, or calls a relinking routine with both pointers.
- `traverse_and_process_linked_list_nodes`: Reads a head pointer from offset 8 of the stack frame and loops while its forward link differs from itself, calling another routine on each node followed by an indirect call through address 418 with the node and a second argument from offset 12; after the loop it processes the final node the same way and clears the head pointer at offset 8.
- `allocate_and_initialize_sized_block`: Calls an allocation routine at address 3c4 with size 24 decimal and a tag of 10002 decimal; if the result is nonzero it calls another routine on the pointer and returns it, otherwise returns zero.
- `free_first_node_if_not_self`: Loads a pointer from the argument structure at offset 8 into a0, dereferences its forward link, and compares it to the structure address; if they are equal it returns zero, otherwise it loads the forward pointer into a local variable, calls another routine on it, and returns that pointer.
- `allocate_six_blocks_and_link_them`: Calls an allocation routine once and stores the result in a global variable; if null it returns 0.
- `splice_node_in_doubly_linked_list`: Takes two node pointers from the stack frame (at offsets 8 and 12) and relinks them: copies the forward pointer of the first node into the second node's forward link, sets the first node's backward link to point to the second, updates the node after the second to point back to the first, and if the original head pointed to the first node it redirects the head to the second node.
- `unlink_node_from_doubly_linked_list`: Takes a single node pointer from offset 8 of the stack frame.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.
- `initialize_resources_and_clear_globals`: Calls an external routine at offset 1048 with a value of 20 decimal and a pointer loaded from a global address, then calls another routine.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (2 times in a row), then removes the stack frame held in a5, then returns.
- `frag_link_jsr_tst_bne_bra_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (3 times in a row), then tests d0, then branches if the last result was not zero, then jumps to another point in the code, then copies 1 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `open_file_read_write_close`: Calls a function at an absolute address with constant a fixed address and a filename pointer to open a file, storing the result.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `load_six_sound_effect_files`: Sequentially calls a file-loading routine six times with different size constants (8000, 3000, 3000, 3000, 5000, 3000 decimal), destination addresses in the 2040s range, and filename pointers referencing sound effect names; returns zero immediately if any load fails, or one after all six succeed.
- `free_six_memory_allocations`: Checks six global variables at offsets 8258, 8262, 8266, 8274, 8282, and 8270.
- `load_track_data_into_table`: Calls a function with constant a fixed address and a filename from offset 4 of a structure to open a file; on failure it prints an error string via another routine.
- `free_four_entry_pairs`: Loops over four entries indexed by a counter from 0 to 3, using each index multiplied by 32 as an offset into two global tables.
- `load_smus_music_file`: Opens a music file from a filename stored in a structure, validates the FORM header, reads a SHDR chunk into a global buffer at address 9056, then loops through sub-chunks (NAME, INS1, TRACK) dispatching each to appropriate handlers, clearing a four-entry track table at 8932 before processing.
- `compute_offset_from_table_entry`: Reads a byte from offset 11 of the caller's frame, masks it to get an index into a global word table at offset 2856, and loads that word.
- `initialize_four_word_tables`: Seeds a global word array starting at 2856 with the value 112, then fills entries 1 through 7 by halving the previous entry.
- `play_audio_sample_sequence`: Enables DMA for the audio channel specified at offset 16 of the input structure, then iterates through a sequence of entries in a sample table pointed to by offset 0.
- `initialize_audio_channels_and_allocate`: Writes 15 to DMACON and initializes three audio channel descriptor blocks in a global table with base addresses, sizes of 32 or 20 decimal, and channel numbers.
- `load_and_link_resource_entries`: Clears three global pointers and a word, then loops up to 4 times calling a loading routine; each successful result is spliced into a linked list headed by a global pointer via another routine.
- `traverse_list_invoke_node_handlers`: Walks a doubly-linked list starting from a global head pointer, incrementing a global counter each step.
- `load_address_and_call_handler`: Loads a global address into a4 and returns.
- `format_integer_as_decimal_string`: Converts a signed 32-bit integer to its decimal ASCII representation by repeatedly dividing by 10 via another routine, storing each digit character into a buffer from right to left using a digit lookup table at offset 8266, and prepending a minus sign when the result is negative.
- `divide_unsigned_64_bit_values`: Divides a 64-bit value in d0-d1 by a divisor, using repeated shift-and-subtract with a loop of up to 16 iterations when the upper word of d1 is nonzero, otherwise performing two successive 32-bit unsigned divisions via divu.
- `dispose_resource_nodes_in_table_range`: Saves registers d2, d3, a2, and a6 on the stack, then loads the address of a global table at 8446 into a2.
- `dispose_resource_node_fields`: Takes a pointer to a resource node from the caller's frame and, if its status byte at offset 12 is nonzero, conditionally frees sub-allocations: bit 2 triggers a local helper call, a byte at offset 13 is sign-extended and passed to an external routine, bit 1 frees the pointer at offset 8, and bit 5 frees the pointer at offset 18 then frees that same pointer again.
- `write_byte_to_file_stream`: Stores a handler address into a global variable, then checks bit 4 of a flags byte at offset 12 of the structure in a2; if set it returns negative one.
- `free_linked_list_of_nodes`: Walks a linked list starting from a global head pointer.
- `allocate_linked_list_node`: Stores a local routine address into a global function-pointer variable, allocates eight bytes past the caller's argument via an external allocator, and if successful links the new node into a singly linked list by writing the old head pointer into offset 0, the original argument into offset 4, and updating the global head.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 777728-810496 (code never loaded by a reference run)

- `initialize_and_dispatch_with_argument`: Sets the upper nibble of d0 to 7, executes three NOP instructions, creates a stack frame, calls another routine, pushes the longword at offset 8 of the caller's frame onto the stack, and calls an external routine at address 1300 with that argument before returning.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_2`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `poll_disk_drive_until_ready`: Writes 255 to the CIA B peripheral data register and pulses a helper routine, then computes a mask from a parameter shifted left by 8 bits combined with 128, inverts it, and writes it back.
- `probe_disk_drives_for_ready`: Initializes a word at a global table to 8 and two local counters to 1, then loops over drive numbers 1 through 3 calling a helper for each.
- `dispatch_trap_and_sum_results_alt`: The first entry point loads d0 and d1 from the stack frame, calls an indirect routine at address 6dfe, then passes the result and another argument to a helper.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `retry_ready_drives_round_robin`: Loops up to the number of entries stored in a global count variable, calling a helper for each entry.
- `allocate_or_free_memory_block`: Checks a word at offset 8 of the stack frame to select between two paths.
- `dispatch_two_trap_calls`: Saves a0 on the stack and reads two longs from offsets 4 and 8 of the caller's frame into d0 and a0.
- `execute_trap_with_fixed_d1_2`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_2`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `dispatch_three_trap_calls`: Contains three sequential entry points that each save registers d1-d7 and a1-a6 before executing a supervisor trap.
- `invoke_system_call_nine`: Saves all general-purpose and address registers d1 through d7 and a1 through a6 onto the stack, loads 9 into d1, executes a supervisor trap, restores the saved registers, and returns.
- `invoke_two_trap_dispatches`: Saves registers d1-d7 and a1-a6, issues trap number 10 with the word at offset 6 of the stack pointer in d0, restores registers, then repeats the save-and-restore pattern for trap number 11 before returning.
- `initialize_system_and_load_game_data`: Clears eight pairs of sprite data registers via DMACON-gated writes in a loop.
- `clear_multiple_global_arrays`: Clears two standalone longword globals and then sequentially zeroes fourteen separate global arrays of varying lengths (from 3 to 31 entries each) by iterating with an index in d4, computing a byte offset via left-shift by 2, and writing zero through a0.
- `allocate_two_audio_packets_type_four`: Calls another routine twice with arguments (255, 4, 200, 320) to allocate two audio packets of type 4, storing the first result in a global variable and the second in another global.
- `allocate_two_audio_packets_type_five`: Calls another routine twice with arguments (255, 5, 200, 320) to allocate two audio packets of type 5, storing the first result in a global variable and the second in another global.
- `load_audio_packet_to_dma`: Checks whether a global pointer is null and if so calls a setup routine; then loads a local buffer address into COP1LCH, calls an external routine to prepare audio data, writes 384 to DMACON to enable DMA channels, copies sixteen words from a global table at offset 11650 into the buffer starting at offset 6, calls two more external routines with the result, and returns 1 on success or 0 on failure.
- `initialize_dual_audio_dma_channels`: Calls an external routine to prepare a packet, then allocates chip memory of size 65538 and stores the address at offset 12 of a global structure.
- `copy_four_words_to_table_a`: Reads four consecutive 32-bit words starting at offset 8 of the structure pointed to by a global variable and writes each word as two 16-bit halves (high half first, then low half) into a destination table starting at a fixed address, advancing the destination pointer by 8 bytes per source word.
- `copy_five_words_to_table_b`: Reads five consecutive 32-bit words starting at offset 8 of the structure pointed to by a global variable and writes each word as two 16-bit halves (high half first, then low half) into a destination table starting at a fixed address, advancing the destination pointer by 8 bytes per source word.
- `copy_three_words_at_offset`: Reads three consecutive 32-bit words from offset 8 of the structure pointed to by the first stack argument and writes each as two 16-bit halves (high half first, then low half) into a destination table starting at offset 74 from the pointer given in the second stack argument.
- `initialize_arrays_via_subroutine`: Calls another routine seven times with different count and address pairs to initialize global arrays of sizes 31, 8, 3, 4, 1, 26, and 4.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `allocate_audio_packet_array`: Allocates a block of 40 bytes with tag 10002 via an external routine, initializes it with three parameters from the stack frame, then loops over each index checking whether the corresponding bit is set in a bitmask byte at offset 23.
- `free_audio_packet_array_entries_2`: Reads a count word from offset 0 of the structure in a0, shifts it left by 3 to get total bytes, then loops over each entry checking a bitmask byte at offset 4 and a nonzero pointer at offset 8.
- `free_audio_packet_array_entries`: Iterates over an array of pointers given by a count parameter, advancing four bytes per entry.
- `free_audio_packet_resources`: Checks whether a pointer at offset 8 of the frame is null and returns if so; otherwise frees a sub-allocation referenced at offset 36 of that structure, then frees the structure itself.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 811520-815104 (code never loaded by a reference run)

- `render_sprite_rows_with_delays`: Iterates through multiple passes drawing horizontal bands at incrementing vertical offsets from a source data table, calling a rendering routine for each row followed by a delay routine; the number of rows per pass and the starting offset vary across three sequential loops controlled by counters.
- `invoke_four_callbacks_toggle_flag`: Calls four function pointers stored at offsets 12, 8, 8, and 16 of the frame structure, passing various parameters from the frame including two sign-extended words, a constant 127, and data pointers.
- `wait_for_vertical_blank_ranges`: Loops a counter from zero up to a value at offset 10 of the stack frame.
- `allocate_and_initialize_main_structure`: Allocates a block of memory sized by multiplying a global word at 2822 by 6 and stores the result in a global pointer.
- `parse_command_line_into_argv`: Allocates memory for a command line buffer, copies it along with an embedded template string, then tokenizes the result by splitting on whitespace and handling double-quoted segments.
- `open_icon_library_and_load_object`: Calls an external library-opening routine with a name string and stores the result in a global; if it fails the routine returns.
- `call_optional_hook_and_dispatch`: Copies d0 to d5, sets up a stack frame, and tests a global function pointer at an absolute address.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW][h ACU - TFS].adf bytes 816128-877056 (code never loaded by a reference run)

- `probe_disk_drives_for_ready_3`: Sets byte register d0 to 56, creates a stack frame, calls another routine, pushes the longword at offset 8 of the frame onto the stack, then calls an absolute-address routine at 63c, cleans up and returns.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_3`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `poll_cia_port_with_delay_loop`: Sets CIA port B data register to all-ones, computes a bit pattern by shifting 8 left by the low bits of a parameter word from the stack, inverts it, and writes it to the port B data register.
- `probe_disk_drives_for_ready_2`: Initializes a word at a global table to 8 and two local counters to 1, then loops over drive numbers 1 through 3 calling a helper for each.
- `dispatch_trap_and_sum_results_boot`: The first entry point loads d0 and d1 from the stack frame, calls an indirect routine at address d414, then passes the result and another argument to a helper.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_table_call_handler`: Loops from zero up to a global count, calling a helper on each 16-bit table entry and another routine per iteration; if the first helper returns nonzero it exits early returning one, otherwise returns zero after exhausting all entries.
- `allocate_and_zero_memory_block_2`: Checks a word at offset 8 on the stack; if nonzero it takes a different path.
- `invoke_two_trap_dispatch_functions_2`: Pushes a0 onto the stack and adjusts it to access caller arguments.
- `execute_trap_with_fixed_d1_3`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_3`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `dispatch_three_trap_service_calls`: Contains three sequential entry points that each save registers, set d1 to a different value (5, 6, or 7), make a supervisor trap call, and restore registers.
- `invoke_trap_nine_service`: Saves all general-purpose and address registers d1 through d7 and a1 through a6, loads the value 9 into d1, makes a supervisor trap call, restores the saved registers, and returns.
- `invoke_trap_with_word_argument`: Makes a single supervisor trap call with a word-sized argument passed in the low bits of d1, saves and restores general-purpose and address registers around the call, and returns the result from d0.
