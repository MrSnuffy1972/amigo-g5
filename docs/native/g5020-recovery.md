# Game 5020 (Running Man, The (1989)(Grandslam)[cr WOW]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05020). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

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
| data | 1762869 |
| padding | 44 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf:bootblock | 1 | 35 | 3 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock | 1 | 7 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf boot-block load | 1 | 280 | 20 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf boot-block load | 1 | 115 | 5 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load | 1 | 92 | 2 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 764416-777216 (code never loaded by a reference run) | 1 | 2208 | 46 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 777728-810496 (code never loaded by a reference run) | 1 | 1629 | 30 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 811520-815104 (code never loaded by a reference run) | 1 | 567 | 7 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 816128-877056 (code never loaded by a reference run) | 1 | 401 | 15 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 878080-879616 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 880128-880640 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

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
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 512 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf blocks 1720-1721 (bytes 880640-881664) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 1024 bytes decode)
- Running Man, The (1989)(Grandslam)[cr WOW]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf: blocks 1750-1759 (bytes 896000-901120) hold ASCII text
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
- `frag_move_or_not_clr_rts`: Short code fragment that copies 255 to a fixed memory address, then copies a location in the code to d0, then merges 8 into d0, then inverts d0, then copies d0 to a fixed memory address, then clears the memory at an offset from a6, then copies 255 to a fixed memory address, then returns.
- `pulse_disk_drive_step_direction`: Computes a control byte by ORing a global value with 137, inverting it, and writing it to the CIA Parallel Register B port twice (with bit 0 toggled between writes) to generate a step pulse.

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

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr WOW].adf bytes 811520-815104 (code never loaded by a reference run)

- `render_rows_with_callback_dispatch`: Iterates over rows from offset -50 to 119 in steps of 8 and then additional rows in steps of 7, calling a callback through a dispatch table for each row with parameters including a color value of 127.
- `invoke_callback_dispatch_table`: Calls three function pointers stored at offsets 12, 8, and 16 of the stack frame, passing data from offsets 24, 34, 30, 20, 42, and a constant 127 as arguments.
- `wait_for_vertical_blank_bands`: Loops a number of times given by a parameter at offset 10 of the stack frame.
- `load_and_initialize_manx_module`: Allocates memory sized by multiplying a global value at b06 by 6, storing the result in a global pointer.
- `parse_string_buffer_into_tokens`: Allocates memory for a string constructed from a source pointer and an offset, copies it into the new buffer, then parses that buffer into whitespace-delimited tokens (handling double-quoted strings) and builds an array of pointers to each token in a separate allocation.
- `open_icon_window_interface`: Calls an icon.library function to open a window handle stored in a global variable, then retrieves a disk-object pointer from offset 36 of the second stack argument, looks up a named object via two library calls, allocates memory for an attribute array sized by the returned count, stores the result into fields at offsets 156 and 164 of the structure in a2, registers a callback, and releases the disk object.
- `dispatch_callback_and_call_helper`: Copies d0 into d5, sets up a stack frame, and tests a global function pointer at an absolute address.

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
