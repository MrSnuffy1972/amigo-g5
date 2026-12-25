# Game 5018 (Running Man, The (1989)(Grandslam)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05018). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1831904 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 13 of 13 units identical (bytes and relocations), 21 raw-word lines |
| Functions named and described | pass, 315 of 315 named (0 author symbols), 315 of 315 described (85 by rule, 177 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1345 of 1345 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 100352 bytes, 98 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11751 of 11755 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 7272 |
| code | 43060 |
| data | 1778454 |
| padding | 46 |
| unused | 3072 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf:bootblock | 1 | 22 | 2 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock | 1 | 7 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf boot-block load | 1 | 280 | 20 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load | 1 | 92 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6213 | 182 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 336 | 10 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 764416-777216 (code never loaded by a reference run) | 1 | 2208 | 46 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 777728-805376 (code never loaded by a reference run) | 1 | 1629 | 30 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 811520-815104 (code never loaded by a reference run) | 1 | 567 | 7 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 816128-869888 (code never loaded by a reference run) | 1 | 401 | 15 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 878080-879616 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 880128-880640 (code never loaded by a reference run) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |

## Cases handled

- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: custom-format (non-DOS) disk, 1758 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: custom-format (non-DOS) disk, 1752 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: the boot block reads 4608 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: the boot block reads 3072 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-deep-dl-click): 1126 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-deep-dl-click): 219 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: bytes 764416-777216 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: bytes 777728-805376 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: bytes 811520-815104 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: bytes 816128-869888 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: bytes 878080-879616 look like code no run loaded: recovered position-independently (load address unknown)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: bytes 880128-880640 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 call target, 1 immediate+displacement, 1 address
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: 7 logged loads cover 104448 bytes of the image
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: 2 track-loaded blocks found in recovered runtime segments and classified through them
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: blocks 11-1492 (bytes 5632-764416) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.11)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: blocks 1518-1518 (bytes 777216-777728) hold ASCII text
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: blocks 1574-1584 (bytes 805888-811520) outside the filesystem hold data, not code (opcode density 0.022, entropy 4.62)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: blocks 1592-1593 (bytes 815104-816128) hold ASCII text
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: blocks 1700-1714 (bytes 870400-878080) outside the filesystem hold data, not code (opcode density 0.009, entropy 4.78)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf blocks 1718-1718 (bytes 879616-880128) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 512 bytes decode)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf: blocks 1720-1759 (bytes 880640-901120) hold ASCII text
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: 1 logged loads cover 3072 bytes of the image
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 11-23 (bytes 5632-12288) outside the filesystem hold data, not code (opcode density 0.014, entropy 5.55)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 25-440 (bytes 12800-225792) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.15)
- Running Man, The (1989)(Grandslam)/Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf: blocks 443-1759 (bytes 226816-901120) outside the filesystem hold data, not code (opcode density 0.008, entropy 5.53)
- 4 never-loaded region(s), 56320 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf:bootblock

- `initialize_hardware_and_copy_vector`: Writes configuration values to four offsets in the Kickstart ROM area via a1 (offsets 28, 36, 40, and 44 decimal), calls a routine through a negative offset from a6 to copy the boot block and reset CIA interrupts, clears both custom interrupt-enable and interrupt-request registers at a fixed address and a fixed address by writing 32767, then loads a pc-relative address into a0 and stores it at offset 32 in chip RAM.
- `copy_boot_block_and_reset_cia`: Disables interrupts, loads the supervisor stack pointer from a global variable at address a fixed address and copies it to USP, then copies 512 longwords in a loop from chip RAM at a fixed address to fast RAM starting at 256 until the source reaches a fixed address.

### Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 3072 to the memory at an offset from a1, then calls another routine (2 times in a row), then jumps to another point in the code.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf boot-block load

- `frag_move_and_lsl_or_rts`: Short code fragment that copies the memory at a0 to d0, then copies the memory at an offset from a0 to d1, then masks d0 with d6, then masks d1 with d6, then shifts d0 left by 1, then merges d0 into d1, then returns.
- `compute_xor_checksum_and_swap_table`: The first half XORs d+1 longwords from the buffer in a0 into d1 and masks the result with a global value in d6.
- `swap_longwords_between_buffers`: Loops 128 times swapping longwords between two buffers pointed to by a0 and a1 using a temporary in d2.
- `compare_lowercase_strings_case`: Reads bytes from two strings pointed to by a0 and a1, converts each lowercase letter (range 97-122) to uppercase by masking with 223, then compares them.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `validate_and_compare_header_entries`: Pushes a0 on the stack, sets d0 to minus one, loads a data table via PC-relative LEA, and tests a longword at offset 8 of that table.
- `parse_header_and_swap_buffers`: Reads a longword from eight bytes before the pointer in a1, divides by 6046 to get a quotient and remainder, adds two to the quotient, then stores the quotient as a sign-extended word at offset 12 of the structure in a6 and the swapped remainder as a sign-extended word at offset 20.
- `frag_move_not_dbra_rts`: Short code fragment that copies 20000 to d2, then copies 3840 to d0, then copies d0 to a fixed memory address, then inverts d0, then loops back while counting down d2, then returns.
- `frag_clr_move_bra`: Short code fragment that clears a fixed memory address, then copies 4095 to a fixed memory address, then jumps to another point in the code.
- `frag_lea_move_rol_bcs_tst_bne_bset_clr`: Short code fragment that loads the address of a location in the code into a2, then copies 7 to d1, then rotates d0 left by 2, then branches if the carry flag is set, then tests the memory at a2, then branches if the last result was not zero, then sets bit 2 of d0, then clears the memory at a2, then jumps to another point in the code.
- `frag_move_dbra_rts`: Short code fragment that copies d0 to the memory at a2, then loops back while counting down d1, then returns.
- `unpack_interleaved_bitplanes_via`: Reads words from the source buffer in a0, extracts alternating bit groups using a 21845 mask and right-shift, then calls another routine to transform each extracted value before storing the result as a word into the output buffer in a1.
- `interleave_two_bitplane_buffers`: Loops d0 times, reading a word from the source at a0 and another from a position offset by twice d0 bytes ahead (a2), masks each with 21845 to extract alternating bits, shifts the first left by 1, ORs them together, and writes the combined word to the destination in a1.
- `frag_move_andi_beq_rts`: Short code fragment that copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then copies 32770 to a fixed memory address, then copies 2 to a fixed memory address, then returns.
- `frag_lea_move_rts`: Short code fragment that loads the address of a location in the code into a0, then copies a fixed memory address to the memory at a0, then copies 16 to a fixed memory address, then copies 258 to a fixed memory address, then returns.
- `frag_bsr_move_bset_rts`: Short code fragment that calls another routine, then copies a location in the code to d0, then sets bit 15 of d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies d0 to the stack, then copies 12288 to d0, then loops back while counting down d0, then copies the top of the stack to d0, then returns.
- `initialize_disk_control_and_reset_drive`: Checks a flag at offset 24 of the structure in a6; if zero, writes 127 then a modified value from a global word to the CIA partner data register at a fixed address.
- `frag_move_or_not_clr_rts`: Short code fragment that copies 255 to a fixed memory address, then copies a location in the code to d0, then merges 8 into d0, then inverts d0, then copies d0 to a fixed memory address, then clears the memory at an offset from a6, then copies 255 to a fixed memory address, then returns.
- `toggle_disk_side_and_step_drive`: Reads the CIA partner data register at a fixed address, combines it with bit 3 and a global value, inverts the result, writes it back, then toggles bit 0 and writes again.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2).adf boot-block load

- `frag_move_eor_roxr_rts`: Short code fragment that copies the memory just below a0 (moving a0 down) to d0, then exclusive-ors d0 into d5, then copies 16 to the condition codes, then rotates d0 right through the extend flag by 1, then returns.
- `rotate_and_xor_accumulator`: Loops over a count in d1, shifting the value in d0 right one bit per iteration and XOR-ing it into an accumulator in d5.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_aligned_memory_block`: Computes an aligned size from a stack parameter by adding 15, shifting right by 3, and masking with 65534, then calls a memory allocation routine with that size and a type of 2.
- `compute_aligned_size_and_call_handler`: Reads a 32-bit value from the caller's stack at offset 12, adds 15, shifts right by 3, and masks with 65534 to compute an aligned size.
- `clear_array_elements`: Clears array elements by iterating through them with a loop that shifts a counter right by one bit and uses it as an index to clear words in memory.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `build_and_process_data_structure`: Calls a routine to obtain a base structure from a parameter, then makes several calls to another routine with type 1 and size 4 to allocate sub-structures.
- `process_linked_list_nodes`: Calls a routine with three arguments, then enters a loop that adds a value from a structure to a memory location pointed to by another structure member, incrementing a counter until it reaches a limit, and finally calls another routine.
- `iterate_table_entries_checking_condition`: Loops from zero up to a count stored in a global variable, calling a check routine each iteration.
- `allocate_memory_and_zero_block`: Checks whether a value at offset 8 on the stack is nonzero; if zero it calls a trap with d1 set to 0 and returns 1 on failure.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `execute_trap_two`: Saves all registers to the stack, executes a software interrupt with d1 set to 2, and restores all registers before returning.
- `frag_movea_movem_moveq_trap_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then saves registers on the stack, then loads 3 into d1, then raises software trap 0, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_trap_rts`: Short code fragment that saves registers on the stack, then loads 4 into d1, then raises software trap 0, then restores saved registers from the stack, then returns.
- `load_address_and_trap`: Loads a pointer from a local variable into a0, loads a value from a local variable into d0, and calls a trap with d1 set to 5.
- `execute_trap_six`: Loads a value from the stack into d0, saves all registers, executes a software interrupt with d1 set to 6, and restores all registers before returning.
- `multiply_and_trap`: Loads a pointer into a0, performs an unsigned 16-bit by 32-bit multiplication using a local variable, and calls a trap with d1 set to 7.
- `frag_movem_moveq_trap_rts_2`: Short code fragment that saves registers on the stack, then loads 9 into d1, then raises software trap 0, then restores saved registers from the stack, then returns.
- `load_halfword_and_trap`: Loads a 16-bit value from a local variable into d0 and calls a trap with d1 set to 10.
- `execute_trap_only`: Calls a trap with d1 set to 11.
- `clear_sprite_data_registers`: Writes 32 to the DMACON register at address a fixed address, then loops eight times clearing paired 16-bit words in two sets of hardware sprite data registers (at offsets from a fixed address and a fixed address), incrementing a local counter each iteration until it reaches 8.
- `init_interrupts_dma_and_call`: Disables all interrupts by writing 32767 to the interrupt enable register, pulses bit 15 of the interrupt request register to clear pending requests, sets DMA audio to 33856, then calls a routine and branches based on its return value: if zero it loops forever, otherwise it falls through to the next code fragment.
- `frag_jsr_move_tst_bne_bra`: Short code fragment that calls another routine, then copies 384 to a fixed memory address, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_addq_tst_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_game_and_run_main_loop`: Initializes display hardware by setting COP1LC and DMACON, allocates chip memory for graphics descriptors, loads palette data from a referenced object, enables CIA interrupts, and then enters a main loop that polls the fire button on CIAA port A while calling multiple subsystem routines each frame until a quit condition is met, after which it frees allocated resources and disables DMA.
- `frag_link_move_clr_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then clears a fixed memory address (2 times in a row), then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 10, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_2`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 5, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_3`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 6, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_table_entries_and_counters`: Loops five times using d4 as an index, clearing one longword at each entry of a table based at global address 33994 indexed by d4 times 4.
- `clears_eighteen_word_table_entries`: Loops from index 0 to 17 in d4, clearing a longword at each entry of a table based at a fixed address indexed by d4 times four.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_4`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 11, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_ten_word_table_entries`: Loops from index 0 to 9 in d4, clearing a longword at each entry of a table based at a fixed address indexed by d4 times four.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_5`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 14, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_twenty_word_table_entries`: Loops from index 0 to 19 in d4, clearing a longword at each entry of a table based at a fixed address indexed by d4 times four.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_6`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 31, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_7`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 8, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_8`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 3, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_four_word_table_entries`: Loops from index 0 to 3 in d4, clearing a longword at each entry of a table based at a fixed address indexed by d4 times four.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_9`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 26, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_four_entries_and_returns`: Loops from index 0 to 3 in d4, clearing a longword at each entry of a table based at a fixed address indexed by d4 times four.
- `allocate_two_descriptor_arrays`: Calls an allocation routine twice with parameters 320, 200, 4, and 255, storing the first result in a global variable and the second in another global; returns 1 only if both allocations succeed, otherwise returns 0.
- `allocate_two_descriptor_arrays_variant`: Calls an allocation routine twice with parameters 320, 200, 5, and 255, storing the first result in a global variable and the second in another global; returns 1 only if both allocations succeed, otherwise returns 0.
- `initialize_display_and_load_palette`: Checks a global pointer and calls an initialization routine if it is null, then sets the COP1LC hardware register to 45668.
- `setup_display_bitmaps`: Allocates two chip memory bitmaps via subroutines, stores their pointers and dimensions in a descriptor structure at offsets 12 through 28, sets the copper list high-water mark to the first bitmap, enables DMA with value 32896, waits in a loop for the last word of the second bitmap to stabilize, then disables DMA with 33024 and copies a pointer from a global table into offset 8 of the descriptor.
- `copies_four_words_from_source_struct`: Loads a pointer from a global variable, skips past its first 8 bytes, then copies four consecutive longwords into a destination buffer at a fixed address.
- `copies_five_words_from_source_struct`: Loads a pointer from a global variable, skips past its first 8 bytes, then copies five consecutive longwords into a destination buffer at a fixed address.
- `copy_three_words_offset`: Copies three 32-bit words from a source table to a destination table starting at an offset of 74 from the destination pointer, splitting each word into two 16-bit parts.
- `free_all_descriptor_chains`: Calls a free routine seven times with different global table pointers and counts (31, 8, 3, 4, 1, 26, and 4), then returns 1 unconditionally.
- `copies_words_between_buffers`: Reads a source pointer from offset 4 of the stack frame, a destination pointer from offset 8, and a count from offset 12.
- `allocate_and_initialize_descriptor_array`: Allocates a 40-byte header block, then calls an external routine passing the header pointer and three 16-bit parameters from the stack.
- `iterate_descriptor_entries_and_dispatch`: Reads a count from offset 0 of a descriptor structure pointed to by the caller's parameter, multiplies it by 8, and stores the result locally.
- `allocate_sprite_descriptor`: Allocates a 20-byte descriptor block, then if a type flag at offset 9 of the input structure equals 1, allocates an aligned pixel buffer and initializes it before also allocating a separate data array; on success copies width, height, x-offset, y-offset, and two byte fields from the input structure into the descriptor.
- `free_descriptor_entry_chain`: Iterates over an array of longword pointers for a count given as a 16-bit parameter, advancing by 4 bytes each iteration.
- `free_structure_and_clear_pointer`: Checks whether offset 4 of the structure pointed to by the caller's parameter is nonzero.
- `calls_library_function_with_argument`: Creates a stack frame, reads a word argument from offset 14 of the frame into d0, pushes it on the stack, and calls a routine at a fixed address.
- `copies_word_array_via_frame`: Loops to copy 16-bit words from a source array pointer stored at offset 8 of the stack frame to a destination array pointer at offset negative 8, using an index at offset negative 10 doubled for byte addressing.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_link_pea_jsr_addq_move_bne_moveq_u`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `allocate_block_and_store_pointer`: Calls a routine at an absolute address, then allocates 12 bytes of memory by pushing a chip-RAM flag and size onto the stack and calling another routine.
- `stores_parameters_into_structures`: Reads a pointer from offset 8 of the stack frame into a0 and another from offset negative 4 into a1.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `free_linked_pair_of_blocks`: Reads a pointer from offset 8 of the frame in a5 and checks the longword at offset 36 of that structure.
- `frag_link_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `free_nested_pointer_table`: Iterates over a table of pointers from the argument in a5, and for each non-null entry loops up to five sub-entries reading a word count at offset 0 and a pointer at offset 10 of each sub-entry structure.
- `allocate_audio_packet_with_header`: Allocates a 14-byte block by calling an allocation routine with size parameters of 2 and 12.
- `allocate_audio_packet_with_data_size`: Reads a word from offset 14 of the frame pointer in a5 as a data size, calls an allocation routine requesting 2 bytes plus that size, and stores the returned pointer into the output parameter at offset -4 of a5.
- `copy_fields_between_structures`: Copies a word from offset 6 of the source structure (pointed to by the stack parameter) into offset 6 of the destination structure, then shifts the word at offset 14 of the frame right by one bit and stores the result at offset 4 of the destination.
- `free_pointer_array_entries`: Loops over an array of pointers from the argument in a5 for a count given at offset 14.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_lea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49280 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 128 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `handle_vblank_interrupt_events`: Clears the VBI bit in INTREQ and saves all registers.
- `dispatch_blitter_flags_and_rte`: Saves all registers, clears bits 15 and 5 of INTREQ, then reads a global flags byte; if bit 7 is clear it skips to the end.
- `unpack_word_pairs_to_table`: Reads five consecutive longwords from a global source table via a0 and splits each into two words, storing the low word at offset 4 and the high word at offset 0 of successive 8-byte entries in a destination table starting at offset 170 of a global base address.
- `copy_sprite_data_apply_flags`: Copies 32 consecutive 16-bit words from a source table into a destination buffer at stride 4 bytes, then conditionally copies additional 32-bit values from another global pointer when bit 0 of the flag byte in D1 is set.
- `frag_moveq_move_lsl_addq_add_bra`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address, then copies a fixed memory address to d0, then shifts d0 left by 2, then adds 6 to d0, then adds 45824 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_addq_cmp_bge_bra`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `rotate_word_array_elements`: Clears a global counter, reads a count from another global, then loops that many times copying each successive word from a pointer table one position forward, and finally stores the saved first word at the end of the array.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 128 to a fixed memory address, then tests bit 7 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_move_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32896 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_subq_bcs_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the carry flag is set, then returns.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32896 to a fixed memory address, then copies 128 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `start_audio_dma_channel_zero`: Looks up a four-word descriptor from a global table indexed by a parameter, checks a global flag byte, and if zero sets it to 2 and stores a volume byte.
- `load_object_from_file`: Opens a file by name, reads and validates a sequence of chunks: first a 12-byte header, then checks for a 'TOTL' tag, reads an optional secondary chunk, verifies a 'COLR' color table tag, then loops over the total count reading 'BMFO' bitmap object entries.
- `read_and_validate_ilbm_plane_chunk`: Calls a chunk-reading routine with parameters 1 and 8 into a global buffer, then compares the fourcc tag at that buffer against the value for 'PLNE'. If the tag does not match it prints an error message via another routine; otherwise it calls a transfer routine passing the data pointer from offset 12 of a5, the payload size from offset 4 of the global buffer, and the destination pointer from offset 8 of a5.
- `read_byte_from_buffered_stream`: Checks whether a buffer position counter at offset 16 of the frame equals 512.
- `transfer_buffered_bytes`: Fetches bytes from a source via a routine call and writes them to a destination buffer, using a loop to handle multiple bytes or a specific count, and calls another routine to refill the buffer when necessary.
- `open_audio_packet_file`: Opens a file by name passed on the stack using a global error message string, and if opening fails prints that message and returns zero.
- `load_totl_audio_packet_chunks`: Reads an 8-byte header from a file descriptor passed on the stack into a global buffer, then checks whether the first four bytes match the ASCII tag 'TOTL'; if not, it prints an error message and returns zero.
- `load_audio_packet_file_chunks`: Calls a chunk-reading routine with parameters 1 and 8 into a global buffer; if the result is -1 it prints an error message and returns 0.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `validate_adpk_chunk_header`: Reads eight bytes from the file into a global buffer, seeks forward by the value stored in that global variable using a separate seek call, then reads another eight bytes and compares them against the four-character tag for ADPK. If the tag matches it branches to another routine; otherwise it prints an error message with the current packet counter and returns zero.
- `validate_adat_chunk_header`: Reads eight bytes from the file into a global buffer, then compares that buffer against the four-character tag for ADAT. If the tag matches it branches to another routine; otherwise it prints an error message with the current packet counter and returns zero.
- `allocate_audio_packet_buffer`: Reads a global variable, increments it, clears bit zero to round it up to an even value, then calls an allocation routine with that size and a pointer to a global data block.
- `read_audio_packet_entry`: Reads one longword from the file handle at offset negative ten of the frame into a global variable, stores that value through a pointer at offset twelve of the frame, increments a word counter at offset negative two and advances the output pointer by four.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_adda_addq_moveq_ori`: Short code fragment that adds a fixed memory address to a6, then adds 5 to an indexed entry from a4, then loads 220 into d1, then merges 162 into d2, then merges 6 into d2, then merges 154 into d2, then merges 100 into d2, then merges 130 into d2, then merges 4 into d2.
- `invoke_callback_with_context`: Stores its first argument into a global variable relative to a4, then calls a function pointer retrieved from another location relative to a4 passing the stored value, a second argument, and a stack address.
- `frag_link_movea_addq_move_ext_and_unlk`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then sign-extends d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `blit_copper_list_pair`: Waits for the copper not busy bit, computes the horizontal overlap between two blitter objects described by parameter structures, then programs the blitter with source, destination and mask addresses derived from those structures along with modulo, first/last-word and control registers.
- `forward_ten_arguments_and_dispatch`: Pushes ten longword arguments from the caller's stack frame onto the stack, pushes a pointer to a global data block, and calls another routine.
- `allocate_and_release_mask_sets`: Allocates chip memory for multiple mask descriptor sets (5 entries from one table, 6 from another, then 1 standalone), storing each returned pointer at offset 4 of its descriptor and displaying an error message if any allocation fails.
- `queue_three_graphic_transfers`: Reads a scene index from a global byte and uses it to look up pointers in two tables, then pushes arguments onto the stack and calls a transfer-setup routine three times with constant pairs (73/17, 54/67, 147/69) and the looked-up table entries.
- `advance_scene_and_dispatch_transfers`: Increments a sub-scene counter and compares it against an entry in a table indexed by the current scene number, returning early if they do not match.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_single_blitter_transfer`: Calculates a blitter size from a table, sets blitter control registers using a pointer in a0, and calls another routine.
- `blit_four_destination_copies`: Computes a blitter size from the width and height in the parameter structure, configures BLTCON0 to 256 and clears BLTDMOD, then issues four separate blits that each write only to the destination pointer (BLTDPTH) taken from offsets 8, 12, 16, and 20 of the parameter structure, waiting for the blitter between each.
- `setup_three_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine three times using offsets 8, 12, and 16 from a0.
- `setup_five_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine five times using offsets 8, 12, 16, 20, and 24 from a0.
- `blit_three_source_dest_pairs`: Saves a2 to a global variable, computes a blitter size from the parameter structure, sets BLTCON0 to 2544 with full first and last word masks, then performs three blits copying from source pointers at offsets 8, 12, and 16 of the first parameter to destination pointers at the same offsets of the second parameter (a2), waiting for the blitter between each, and restores a2 before returning.
- `blit_four_source_dest_pairs`: Saves a2 to a global variable, computes a blitter size from the parameter structure, sets BLTCON0 to 2544 with full first and last word masks, then performs four blits copying from source pointers at offsets 8, 12, 16, and 20 of the first parameter to destination pointers at the same offsets of the second parameter (a2), waiting for the blitter between each, and restores a2 before returning.
- `blit_five_source_dest_pairs`: Saves a2 to a global variable, computes a blitter size from the parameter structure, sets BLTCON0 to 2544 with full first and last word masks, then performs five blits copying from source pointers at offsets 8, 12, 16, 20, and 24 of the first parameter to destination pointers at the same offsets of the second parameter (a2), waiting for the blitter between each, and restores a2 before returning.
- `format_chip_fast_key_values`: Reads two 16-bit values by calling a helper routine with arguments 2 and 4, right-shifts each result by 10 bits, then formats them into the string "chipK = %d fastK = %d" along with a caller-supplied pointer argument and passes all three to a printf-style output routine.
- `render_sprite_frames_with_blitter`: Selects a descriptor from a table indexed by a global index, loads its data pointer into a working variable, toggles the low bit of the index to alternate between two descriptors, and calls a routine with width and height values read from offsets 8 and 10 of a structure pointed to by another global.
- `frag_movem_move_andi_beq_lea_addq_jsr_r`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `initialize_scene_display_state`: Reads a global byte as an index into a pointer table, calls a setup routine with that entry, then calls a decompression routine passing a pointer at offset 8 of the same entry and a global value.
- `parse_chunked_iltc_object`: Parses an ILBM chunk structure by validating fourcc tags (FORM, ILBM, COLR, BMHD, PLNE) via a tag-reading helper, then iterates over color-map entries to allocate and populate each entry's palette data.
- `decompress_blocks_to_bitplane`: Iterates over three blocks using a pointer table and a list of source offsets, decoding RLE-style data from each block: positive control bytes indicate literal byte copies into the destination bitplane buffer (advancing by 24 bytes per row), while negative control bytes indicate repeated-byte fills; a zero control byte skips to the next block.
- `decompress_bitmask_to_bitplane`: Processes a bitmask in d1 one bit at a time, selecting destination pointers from a table and source data from a pointer array; for each set bit it decodes RLE-style compressed data with positive control bytes copying literal bytes and negative control bytes repeating a single byte into the destination buffer, advancing by 4 bytes per row.
- `dispatch_blit_composition_mode`: Reads a byte at offset 16 of the structure pointed to by a0, masks it to 4 bits and shifts left by 2 to index a jump table; also computes a value from two words in a sub-structure by halving one word, multiplying by another, and subtracting 1, then tail-jumps through the selected table entry.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_move_or_dbra_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 (advancing a0) to d2, then merges the memory at a2 (advancing a2) into d2, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `or_word_arrays_loop`: ORs together words from three separate arrays pointed to by registers a0, a2, and a3, accumulating the result in d2, then stores each word to a destination buffer via a1; it loops using dbra on d1 and branches back into another routine at the end.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_6`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_7`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_8`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_9`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_10`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_11`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `or_accumulate_four_word_arrays`: Loads four pointers from offsets 0, 4, 8, and 12 of the structure in a0, then ORs together one word from each array into d2 per iteration.
- `blit_with_data_and_size_wait`: Configures the blitter with BLTCON0 set to 496, sets BLTADAT to 65535, selects a first-word mask from a lookup table indexed by the low nibble of a parameter, loads BLTDPTH and BLTSIZE from the parameter structure, then polls bit 6 of DMACONR in a loop until the blitter is no longer busy before returning.
- `load_all_level_assets`: Sequentially loads multiple named packet files (border, character sprites, digi-frames, fireball, etc.) via file-loading and sprite-allocation helpers, allocating bitplane buffers of size 32 for three groups, setting a global counter byte to 1 and incrementing an adjacent counter, then returns 1 on full success or 0 if any load fails.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_link_pea_jsr_addq_tst_bne_moveq_un`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `invoke_callback_from_global_table`: Clears the 16-bit field at offset 8 of a global structure, then pushes the constant 0 and the function pointer stored at offset 0 of that same structure onto the stack and calls another routine via bsr.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (subq.w, addq.b) and then falls through into the code that follows, with no return of its own.
- `frag_link_movem_move_add_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then loads 0 into d4, then jumps to another point in the code.
- `frag_movea_move_tst_ble_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d5, then tests d5, then branches if the comparison was less or equal, then compares d5 with 64, then branches if the comparison was less, then copies the memory at an offset from a5 to a0, then copies 127 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_asl_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d5 to d0, then shifts d0 left by 1, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_tst_bge_cmp_bgt_movea_move_bra`: Short code fragment that tests d5, then branches if the comparison was greater or equal, then compares d5 with 191, then branches if the comparison was greater, then copies the memory at an offset from a5 to a0, then copies 128 to the memory at a0, then jumps to another point in the code.
- `store_byte_and_compare_counter`: Adds d5 to itself after moving it into d0, stores the result as a byte at the address held at offset 8 of the frame in a5, increments a long at that same offset and a word counter in d4, then compares the counter against a limit at offset 14 of the frame; if below, it branches back, otherwise it restores registers and returns.
- `register_descriptor_table_entries`: Makes thirteen sequential calls, each time pushing a small integer constant (values 1, 5, 6, 10, 11, 14, 18, or 20) and a pointer to a distinct data block in memory.
- `load_all_level_assets_2`: Sequentially loads multiple asset files by name string using two different loader routines, one of which copies data into a 32-byte buffer before loading.
- `allocate_and_clear_sprite_bitmaps`: Allocates chip memory for three tables of sprite descriptors (31, 8, and 3 entries) by calling an allocation routine with width and height fields from each descriptor, freeing previously allocated blocks on failure.
- `run_level_scroll_frame_loop`: Runs a frame loop that decrements a vertical scroll counter starting at 350, cycling through eight background descriptor entries from a table while calling a blit routine with each entry and two fixed parameters.
- `blit_four_fixed_size_regions`: Enables DMA via DMACON with value 32768, then performs four blits: the first uses BLTDMOD of 27 and size 6919 with a destination offset of 1814 added to the first pointer in the parameter list, while the remaining three use BLTDMOD of 0 and size 5716 with an offset of 2600 added to successive pointers; each blit is followed by polling bit 6 of DMACONR until the blitter finishes.
- `blit_sprite_pair_copper_wait`: Waits until the copper is not busy by polling bit 14 of DMACONR, then computes horizontal clipping offsets for two sprite descriptors against a source width and destination width stored in caller structures.
- `allocate_bitmaps_init_blitter`: Allocates a bitmap of dimensions 320 by 200, then iterates over four entries from a descriptor table to allocate additional bitmaps using width and height values stored at offsets 8 and 10 of each entry.
- `calculate_signed_differences`: Calculates two signed differences from values in a structure, updates two pointers with sign-based 16-bit values, and then performs conditional data movement and arithmetic based on which difference is smaller.
- `run_level_frame_loop`: Allocates a frame descriptor, initializes a pointer table indexed by a global counter, then loops through 26 entries checking offsets 8 and 10 for validity before freeing or storing.
- `initialize_level_and_run_frame_loop`: Allocates a 320-by-200-bytes-by-5-deep bitmap block, then for each of four entries in a descriptor table at a global pointer array allocates a plane buffer sized from two signed word fields and frees the old buffer.
- `advance_descriptor_and_reinitialize_state`: Reads a byte index from a global variable, uses it to look up a pointer in a table at a global address, pushes that pointer along with the frame pointer onto the stack and calls another routine.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 130 to a fixed memory address, then copies 125 to a fixed memory address, then copies 200 to a fixed memory address, then copies 55 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `frag_movem_move_andi_beq_addq_jsr_rte`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `advance_and_dispatch_next_frame`: Reads a byte index from a global variable, uses it to look up an entry in a pointer table, and calls two routines: first with the table entry as argument, then with the entry plus offset 8 and a constant of 7.
- `initialize_and_supervise_task`: Calls another routine, then zeroes 620 longwords starting at a global buffer address.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `format_string_into_global_buffer`: Stores its first pointer argument into a global variable, then calls a printf-style formatting routine passing a callback address, the second pointer argument, and a stack-based parameter block.
- `store_byte_to_global_buffer`: Reads a byte from offset 11 of the stack frame, stores it into the global buffer pointed to by a long variable at address 33928, increments that pointer by one, sign-extends and masks the byte into d0, then returns.
- `format_signed_integer_to_string`: Converts a signed 32-bit value into its decimal string representation written backward into a buffer.
- `format_printf_style_string`: Parses a printf-style format string character by character, passing non-format characters through via a callback function pointer.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `compute_absolute_value_pair`: Saves registers d1 and d4, takes the absolute values of d0 and d1 by negating each if negative, incrementing a counter in d4 for each negation.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32bit_by_16bit_or_32bit`: Performs unsigned division of a 32-bit value in d0 by a divisor whose width is determined by the upper word of d1.
- `multiply_32_bit_values`: Multiplies two 32-bit register values by splitting each into 16-bit halves and summing the cross products with the low-half product, which yields the low 32 bits of the full product.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_position_from_table`: Extracts a value from a table using a masked and shifted byte from the stack, calls a routine to modify it, and then adds the result to a global value stored at an offset in a structure.
- `fill_tables_with_processed_data`: Initializes a table with halved values from another table, then enters four successive loops that call two routines to fetch data and store it into different table locations.
- `play_audio_channel_sequence_2`: Reads bytes sequentially from a sequence table indexed by a counter stored in a channel structure, treating each byte as an index into parallel period tables; when a byte equals 129 it loads a new note's period and volume from a switch on the next byte, otherwise it writes the period, length, and volume to the corresponding Amiga audio channel registers and enables DMA for that channel.
- `set_audio_sequence_parameters`: Stores a longword from a global variable into offset 20 of the frame structure, sets word at offset 30 to 45 and word at offset 24 to 1500, stores a pointer to a data table at offset 26, then branches into shared continuation code.
- `set_alternate_audio_parameters`: Stores a longword from a different global variable into offset 20 of the frame structure, sets word at offset 30 to 60 and word at offset 24 to 1500, stores the same data table pointer at offset 26, then branches into shared continuation code.
- `set_third_audio_parameters`: Stores a longword from another global variable into offset 20 of the frame structure, sets word at offset 30 to 40 and word at offset 24 to 1500, stores the same data table pointer at offset 26, then branches into shared continuation code.
- `set_fourth_audio_parameters`: Stores a longword from a distinct global variable into offset 20 of the frame structure, sets word at offset 30 to 10 and word at offset 24 to 2500, stores a pointer to a different data table at offset 26, then branches into shared continuation code.
- `play_audio_channel_sequence`: Reads bytes from a sequence table pointed to by the frame structure, using each byte as an index into two parallel tables at chip memory offsets for audio sample pointer, length, period, and volume.
- `process_linked_list_callbacks`: Checks a global flag word; if nonzero, increments a global counter, then walks a linked list starting from a global head pointer.
- `empty_c_function_3`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 764416-777216 (code never loaded by a reference run)

- `frag_ori_nop_link_jsr_move_addq_unlk_rt`: Short code fragment that merges 200 into d0, then pauses for one no-operation step (2 times in a row), then creates a stack frame in a5, then calls another routine, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `pulse_disk_drive_data_lines`: Toggles the data lines at the CIAA data port register by writing computed values derived from a word at offset 10 of the frame pointer, calling a delay routine between each write.
- `dispatch_bltcon_operations`: A multi-entry routine that initializes bitplane word tables by calling a helper in a loop up to four times, then provides separate entry points for setting bltcon parameters (computing byte counts and storing width, height, and depth fields), allocating memory via a library call at offset 42aea, freeing memory through the same library vector, and clearing an array of words up to half a given count.
- `build_linked_list_from_segments`: Calls an initialization helper with a callback address and a pointer from the frame, then repeatedly calls itself to allocate segment descriptors of type 1 and size 4.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_and_process_table_entries`: Loops from zero up to a count stored in a global variable, processing each entry by reading a word pointer from a table at a fixed address indexed by the loop counter.
- `allocate_and_zero_memory_block`: Issues a trap with function code 0 to allocate memory; if allocation fails it returns 1 on the stack.
- `dispatch_memory_trap_functions`: Reads a function code from offset 8 of the caller's argument area and an address from offset 4, then issues trap 0 with those values in d0 and a0.
- `invoke_trap_function_three`: Loads an address from the caller's stack frame into a0, saves registers d1 through d7 and a1 through a6, issues trap 0 with function code 3 in d1, then restores the saved registers and returns.
- `invoke_trap_function_four`: Saves registers d1 through d7 and a1 through a6 on the stack, issues trap 0 with function code 4 in d1, then restores the saved registers and returns without modifying any argument registers.
- `dispatch_memory_trap_functions_multi`: Contains three entry points issuing trap 0 with function codes 5, 6, and 7 respectively.
- `invoke_trap_function_nine`: Saves registers d1 through d7 and a1 through a6 on the stack, issues trap 0 with function code 9 in d1, then restores the saved registers and returns without modifying any argument registers.
- `remove_node_from_doubly_linked_list`: Contains two trap-based stubs for operations 10 and 11, then a main path that reads a node pointer from the argument at offset 8, checks if it is null or is the list head, unlinks it by calling another routine, and either stores the result directly into the output pointer at offset 12 or calls a splice routine to reconnect neighbors.
- `unlink_and_free_list_node`: Reads a node pointer from the argument at offset 8, returns if null or if the node is the list head.
- `allocate_and_initialize_node`: Calls a memory allocation function via an absolute address at 3c4 requesting 24 bytes of type 65538.
- `free_head_node_and_return`: Reads a pointer from the argument at offset 8, dereferences it, and checks whether the result equals the original pointer.
- `allocate_linked_node_chain`: Calls an allocation routine to create a head node stored in a global variable, returning zero on failure.
- `unlink_doubly_linked_node`: Removes a node from a doubly linked list by updating the forward pointer of the previous node and the backward pointer of the next node using pointers stored at offsets 4 and 8 of the frame.
- `splice_doubly_linked_node`: Updates two adjacent nodes' pointers: copies the forward pointer of the first node into the backward pointer field of the second node's successor, and copies the backward pointer of the first node into the forward pointer field of the second node's predecessor.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at an offset from a0, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to the memory at a0, then removes the stack frame held in a5, then returns.
- `initialize_and_register_global_pointers`: Calls an indirect function through a jump table at address 418 with a size of twenty and a global pointer, then calls another routine via bsr.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (2 times in a row), then removes the stack frame held in a5, then returns.
- `frag_link_jsr_tst_bne_bra_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then calls another routine (3 times in a row), then tests d0, then branches if the last result was not zero, then jumps to another point in the code, then copies 1 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `allocate_and_initialize_resource`: Calls an allocation routine with a type constant and a handle from the caller's arguments; on failure returns zero.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `load_six_sound_resources`: Calls an allocation-and-initialize routine six times in sequence, each time passing a different size constant (8000 or 3000 decimal), a different global handle address from 2042 through 205a, and a different data pointer.
- `free_multiple_memory_blocks`: Tests six global variables at offsets 8258 through 8302 for nonzero values; for each nonzero entry it pushes a size constant and the block pointer onto the stack and calls a memory-free routine.
- `load_disk_track_to_buffer`: Calls a disk-read routine to load one track into a buffer from a parameter structure; on failure it prints a load-error message.
- `free_four_track_buffers`: Loops four times over an index from zero to three, checking each entry in a table at global address 8932 for nonzero.
- `parse_ea_music_file_chunks`: Opens a music file by calling a file-open routine, then reads chunks in a loop: it checks for FORM, SHDR, NAME, INS1, and TRAK chunk identifiers, reading headers into a local buffer and track data via another routine.
- `compute_sprite_word_offset`: Reads bits zero through two of byte eleven in the argument frame to index into a word table at global address 10326, loading a base value.
- `initialize_four_sprite_word_tables`: First fills eight word entries in a table at global address 10326 by halving each successive prior value.
- `render_sprite_frame`: Computes a bitplane pointer from a sprite index shifted by a frame number stored at offset sixteen of the argument structure, writes it to the DMA configuration register, then reads a command byte from the indexed sprite data table and branches on its value.
- `setup_display_and_create_sprite_node`: Writes fifteen to the DMACON register to enable DMA, then initializes three sprite descriptor structures at fixed addresses with pointers to a shared data block and dimension values of thirty-two by thirty-two and twenty by twenty.
- `allocate_and_link_resource_nodes`: Clears three global longwords and a global word used as an index, then loops calling an allocation routine.
- `initialize_device_and_open_dos_library`: Allocates a 20-byte structure of type 65538 via an absolute call, stores the pointer in a global variable, and fills four function-pointer fields at offsets 0, 4, 8, and 12 with PC-relative addresses along with a pointer to a global word at offset 16.
- `set_data_a4_and_call_handler`: The first instruction loads a global address into a4 and returns immediately.
- `parse_format_string_and_render`: Contains two sub-routines: the first converts a signed integer to its digit characters using division by 10 via an external routine, prepends a minus sign when negative, and writes into a caller-supplied buffer.
- `dispatch_utility_sub_functions`: Contains multiple sub-routines: one performs 32-bit unsigned division by splitting operands into high and low 16-bit halves; another shifts a 64-bit value left up to 15 times until it exceeds a threshold, counting iterations.
- `process_object_chain_from_base`: Saves registers d2, d3, a2, and a6 on the stack, then loads the address of a global object array into a0 and copies it to a2.
- `process_and_clear_object_state`: Reads the object pointer from stack offset 8 and returns minus one if null.
- `manage_object_state_and_allocate_buffer`: Takes an object pointer from the frame, stores a handler address in a global variable, then checks bits 4 and 2 of a flags byte at offset 12.
- `free_linked_list_of_nodes`: Walks a linked list starting from a global head pointer at address 8896, saving each node's next pointer before calling a free routine with the node and its size field plus eight.
- `manage_linked_list_and_audio_packets`: Allocates a node, stores a callback address into a global variable, and inserts the node at the head of a linked list via a global pointer.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 777728-805376 (code never loaded by a reference run)

- `initialize_and_dispatch_with_argument`: Sets the low byte of d0 to an immediate value of 112, then calls another routine via PC-relative jsr.
- `empty_c_function_4`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_2`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `probes_floppy_disk_drive_hardware`: Selects a drive by writing to CIAB_PRB and issues step pulses through CIAA_PRA and CIAB_PRB registers.
- `probe_disk_drive_builtins`: Initializes a word in a global variable to 8, then loops through indices 1 to 3 calling a probe subroutine for each; when the probe returns nonzero it stores a bitmask value (8 shifted left by the index) into a table starting at a global address and increments a count.
- `allocate_and_copy_data_block`: Allocates memory via a trap call, then iterates copying data from a source buffer into the allocated block using repeated calls to another routine with type and size parameters, freeing the source when done.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_and_process_table_entries_2`: Loops from zero up to a count stored in a global variable, calling another routine on each table entry pointed to by the argument.
- `allocate_and_zero_memory_block_2`: Checks whether a word at offset 8 of the stack is nonzero; if zero it calls a trap with d1 set to 0 and a size argument from the stack, and if the result is not negative one it pushes 1 and returns; otherwise it calls the same trap again, and on success computes (size+1)>>1 minus 1 iterations, clearing each word in the returned pointer via a dbra loop.
- `invoke_trap_dispatch_pair`: Reads a value from offset 8 of the stack frame into d0, loads a pointer from offset 4 into a0, saves registers d1 through d7 and a1 through a6, sets d1 to 1, executes a system trap, restores registers, and returns.
- `execute_trap_with_fixed_d1_2`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_2`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_trap_with_multiple_ops`: Contains three sequential trap-0 dispatch paths: the first loads a pointer from offset 4 of the stack and a long from offset 8 into d0, sets d1 to 5, traps, and returns; the second loads a long from offset 8 into d0, sets d1 to 6, traps, and returns; the third loads a pointer from offset 4, multiplies it by a word at offset 12 of the stack, sets d1 to 7, traps, and returns.
- `invoke_system_call_nine_2`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `dispatches_trap_zero_system_call`: Reads a word from offset 6 of the stack into d0, saves registers d1 through d7 and a1 through a6 on the stack, loads either 10 or 11 into d1 depending on which path is taken, executes trap #0 to invoke a supervisor system call, then restores the saved registers and returns.
- `clear_sprite_data_registers_2`: Disables DMA by writing 32 to DMACON, then loops eight times clearing two consecutive words in the sprite data register area of custom chips (at offsets corresponding to SPR0DATB and SPR0DATA) by computing an index multiplied by three added to a base address.
- `clears_all_global_data_arrays`: Zeroes out numerous global longword arrays of varying sizes by iterating through each with a counted loop that stores zero at successive four-byte offsets.
- `allocates_two_memory_blocks_via_library`: Calls a library routine twice with arguments (320, 200, 4, 255) to allocate two memory blocks.
- `allocates_two_blocks_with_size_five`: Calls a library routine twice with arguments (320, 200, 5, 255) to allocate two memory blocks.
- `initialize_copperlist_display_buffer`: Checks whether a global pointer is zero; if so it allocates memory and returns 0 on failure.
- `load_and_wait_dma_transfer`: Loads two data blocks into chip memory using an allocation routine, sets copper list high registers to point to them, enables DMA with a specific control word, and waits in a loop until the hardware transfer counter reaches zero before disabling DMA.
- `copy_four_words_to_buffer`: Reads four consecutive 32-bit values starting at offset 8 of the structure pointed to by a global variable and writes each as two 16-bit halves (high word first, then low word) into a fixed destination table starting at an absolute address, advancing the destination pointer by 8 bytes per source word.
- `copy_five_words_to_buffer`: Reads five consecutive 32-bit values starting at offset 8 of the structure pointed to by a global variable and writes each as two 16-bit halves (high word first, then low word) into a fixed destination table starting at an absolute address, advancing the destination pointer by 8 bytes per source word.
- `copy_three_words_offset_2`: Copies three 32-bit words from a source table to a destination table starting at an offset of 74 from the destination pointer, splitting each word into two 16-bit parts.
- `register_seven_data_entries`: Calls a registration routine six times with pairs of a word constant and a longword address from a table in chip memory, calls another routine once with the value 1 and an address further into that table, then returns 1 in d0.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `allocate_and_initialize_resource_array`: Allocates 40 bytes from memory pool a fixed address, then loops over a count of entries checking each bit in a bitmask byte at offset 23; for each set bit it allocates a resource via a library call and stores the pointer into the array at successive four-byte offsets starting at offset 8, freeing the entire array on allocation failure.
- `free_array_of_resource_entries_2`: Reads a count from offset 0 of the structure in a0, shifts it left by 3 to compute byte size, then loops over each entry checking a bitmask at offset 4 and a flag byte at offset 5; for each selected non-null entry it calls a free routine with the pointer at offset 8 of that entry, and finally frees the entire array structure itself.
- `free_array_of_resource_entries`: Iterates over an array of pointers for a given count; for each non-null entry it frees a sub-allocation at offset 0 of the pointed structure, then if offset 4 is nonzero calls a handler with that value and two 16-bit fields from offsets 8 and 10, then frees the entry itself with size 20.
- `free_audio_packet_resources`: If a pointer at offset 8 of the stack frame is nonzero and offset 36 of the pointed structure is nonzero, frees both the sub-allocation at offset 36 (size 12) and the parent block (size 40) via a memory-free routine; otherwise prints an error message and returns.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 811520-815104 (code never loaded by a reference run)

- `initialize_graphics_display_region`: A large initialization routine that calls graphics blit functions through function pointers stored at offsets 8, 12, and 16 of a parameter block, and polls the vertical beam position register while opening a device by looping up to a limit passed as a 16-bit argument at offset 10 from the frame pointer.
- `invoke_graphics_blit_functions`: Calls four function pointers stored at offsets 12, 8, 8, and 16 of a parameter block passed via the frame pointer, passing coordinate and dimension values from offsets 20 through 42 as arguments, then complements a byte in a global variable at 2832 by subtracting it from 1.
- `poll_vposr_and_open_dos`: Loops up to a limit passed as a 16-bit argument at offset 10 from the frame pointer, reading the vertical beam position register at each iteration and comparing the upper byte against thresholds of 20, 30, 50, 60 and 64 to select which iterations continue or exit.
- `load_and_initialize_main_module`: Allocates a block whose size is a global word at b06 multiplied by six via an absolute call, storing the result in a global pointer.
- `parse_string_table_and_build_pointers`: Copies a string from a source buffer into an allocated block via a copy helper, then scans the copied text skipping whitespace and tab characters while handling double-quote-delimited substrings by copying their contents verbatim.
- `copy_strings_and_load_icon`: Contains two string copy helpers that use byte-move loops with dbeq.
- `call_optional_handler_with_arg`: Saves d0 into d5, checks whether a global function pointer at 2882 is nonzero, and if so calls that function then passes the value at offset 8 of the frame to another routine; otherwise it skips both calls and returns.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2).adf bytes 816128-869888 (code never loaded by a reference run)

- `invoke_routine_with_argument`: Sets processor flags with ori.b then links a stack frame, calls a local subroutine via jsr with pc-relative offset, pushes the word at offset 8 of the frame as an argument, and calls a far routine at address 1596 before returning.
- `empty_c_function_5`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_move_moveq_addq_cmp_bcs_unlk_3`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then loads 0 into d4, then adds 1 to d4, then compares d4 with 2000, then branches if the carry flag is set, then copies the top of the stack to d4, then removes the stack frame held in a5, then returns.
- `step_disk_drive_motor`: Writes to CIA register a fixed address (CIAB_PRB) to select a track based on a parameter at offset 10 of the frame, then loops up to 82 times checking bit 4 of CIAA_PRA (a fixed address); each iteration toggles motor and direction lines via CIAB_PRB writes and calls helper subroutines.
- `probe_and_build_disk_bitmask_table`: Stores 8 into a global table at offset 0, then loops from index 1 to 3 calling another routine with each index.
- `allocate_and_copy_data_block_2`: Calls an external routine to obtain a size or handle, then calls another routine to copy data using the source pointer from the stack frame and the returned value; the caller uses this as a building block in a loop that allocates multiple sub-blocks, copies data into each, and accumulates them into a contiguous buffer.
- `fall_through_entry_5`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `iterate_table_call_handler`: Iterates through a table of word entries using a global index, calling a helper routine for each entry's value and another routine after each call, until the iteration count reaches a global limit or a helper returns nonzero.
- `allocate_and_zero_memory_block_3`: Checks whether a word at offset 8 of the stack is nonzero; if zero it calls a trap with d1 set to 0 and a size argument from the stack, and if the result is not negative one it pushes 1 and returns; otherwise it calls the same trap again, and on success computes (size+1)>>1 minus 1 iterations, clearing each word in the returned pointer via a dbra loop.
- `invoke_trap_dispatch_pair_2`: Reads a value from offset 8 of the stack frame into d0, loads a pointer from offset 4 into a0, saves registers d1 through d7 and a1 through a6, sets d1 to 1, executes a system trap, restores registers, and returns.
- `execute_trap_with_fixed_d1_3`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt_3`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `invoke_trap_with_multiple_ops_2`: Contains three sequential trap-0 dispatch paths: the first loads a pointer from offset 4 and a long from offset 8 of the stack, sets d1 to 5, traps, and returns; the second loads a long from offset 8 into d0, sets d1 to 6, traps, and returns; the third loads a pointer from offset 4, multiplies it by a word at offset 12, sets d1 to 7, traps, and returns.
- `invoke_system_call_nine_3`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `trap_and_combine_params`: Executes a software trap instruction, then combines the lower 8 bits of d1 with the 24-bit value in param_1 and returns the result.
