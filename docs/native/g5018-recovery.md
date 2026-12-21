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
| asset | 7273 |
| code | 43060 |
| data | 1778453 |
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
- runtime segment an address (play-lgpc01): 1126 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-lgpc01): 219 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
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

- `allocate_aligned_block_and_init`: Computes an aligned size by adding 15 to the value at offset 8 of the frame, shifting right by 3, masking to clear bit 0, then calls an allocation routine with that size and a count from offset 12; passes the returned pointer to an initialization routine before returning.
- `round_size_and_call_handler`: Takes a byte count from its third argument, adds 15, shifts right by 3, then masks off bit 0 to round the value down to an even number.
- `clear_array_elements`: Clears array elements by iterating through them with a loop that shifts a counter right by one bit and uses it as an index to clear words in memory.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `build_linked_list_and_sum`: Calls a lookup routine with a string constant and a parameter, then builds a chain of nodes by calling a list-insertion routine three times with type 4 or 1, calls another routine on the first node's data, and iterates from 0 to a count stored in a local variable accumulating values at indexed offsets into a running total before freeing the head node.
- `process_linked_list_nodes`: Calls a routine with three arguments, then enters a loop that adds a value from a structure to a memory location pointed to by another structure member, incrementing a counter until it reaches a limit, and finally calls another routine.
- `iterate_table_checking_entries`: Loops from 0 up to a count stored in a global variable, calling a check routine on each iteration's argument.
- `allocate_and_zero_memory_block_4`: Checks a flag at offset 8 on the stack; if nonzero it calls a trap with function number 0 in d1 and a pointer from offset 4, then if the result is not -1 it computes half the size minus one and clears that many words at the returned pointer using a dbra loop.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `execute_trap_two`: Saves all registers to the stack, executes a software interrupt with d1 set to 2, and restores all registers before returning.
- `execute_trap_with_fixed_d1`: Sets d1 to a constant value, calls a trap, and returns.
- `execute_trap_interrupt`: Saves all registers to the stack, executes a software interrupt, and restores all registers before returning.
- `load_address_and_trap`: Loads a pointer from a local variable into a0, loads a value from a local variable into d0, and calls a trap with d1 set to 5.
- `execute_trap_six`: Loads a value from the stack into d0, saves all registers, executes a software interrupt with d1 set to 6, and restores all registers before returning.
- `multiply_and_trap`: Loads a pointer into a0, performs an unsigned 16-bit by 32-bit multiplication using a local variable, and calls a trap with d1 set to 7.
- `invoke_system_call_nine`: Saves registers d1 through d7 and a1 through a6 on the stack, loads the constant 9 into d1 as a trap function number, executes a supervisor call trap, restores all saved registers, and returns.
- `load_halfword_and_trap`: Loads a 16-bit value from a local variable into d0 and calls a trap with d1 set to 10.
- `execute_trap_only`: Calls a trap with d1 set to 11.
- `clear_sprite_data_registers`: Writes 32 to the DMACON register at address a fixed address, then loops eight times clearing paired 16-bit words in two sets of hardware sprite data registers (at offsets from a fixed address and a fixed address), incrementing a local counter each iteration until it reaches 8.
- `init_interrupts_and_dma`: Clears d5, disables all interrupts by writing 32767 to the interrupt enable register, pulses bit 15 of the interrupt request register to clear pending requests, and sets the disk DMA control register to value 33472.
- `frag_jsr_move_tst_bne_bra`: Short code fragment that calls another routine, then copies 384 to a fixed memory address, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_addq_tst_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `initialize_game_and_run_loop`: Initializes the game by loading resources, setting up copper lists for display, configuring interrupts via CIAA and custom registers, allocating memory blocks, and registering initialization handlers.
- `frag_link_move_clr_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then clears a fixed memory address (2 times in a row), then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 10, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_2`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 5, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_3`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 6, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_indexed_table_entries`: Loops from index 0 to 4 in d4, clearing a longword at each entry of a table based at address 33994 indexed by d4 times 4; after the loop clears two additional longwords at fixed addresses 34014 and 34978, resets d4 to 0, and branches onward.
- `clears_eighteen_word_array_entries`: Loops from index 0 to 17 in d4, clearing a longword at each entry of a table indexed by d4 times 4 based at a fixed address.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_4`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 11, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_ten_word_array_entries`: Loops from index 0 to 9 in d4, clearing a longword at each entry of a table based at a fixed address using d4 times 4 as offset.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_5`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 14, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_twenty_word_array_entries`: Loops from index 0 to 19 in d4, clearing a longword at each entry of a table based at a fixed address using d4 times 4 as offset.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_6`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 31, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_7`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 8, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_8`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 3, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_four_word_array_entries`: Loops from index 0 to 3 in d4, clearing a longword at each entry of a table based at a fixed address using d4 times 4 as offset.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_9`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 26, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_four_entries_and_returns`: Loops from index 0 to 3 in d4, clearing a longword at each entry of a table based at a fixed address using d4 times 4 as offset.
- `allocate_two_display_buffers`: Calls an allocation routine twice with parameters 320, 200, 4, and 255, storing the first result into a global variable and the second into another global; returns 0 if either allocation fails or 1 if both succeed.
- `allocate_two_wider_buffers`: Calls an allocation routine twice with parameters 320, 200, 5, and 255, storing the first result into a global variable and the second into another global; returns 0 if either allocation fails or 1 if both succeed.
- `load_copper_list_and_set_colors`: Checks whether a global pointer is zero and if so calls an allocation routine; then sets the copper list high register to point at a coplist table, disables DMA, copies sixteen 16-bit color values from a global palette table into the display buffer at offset 6 using a counted loop, and registers the buffer with another routine.
- `load_chunked_ilyg_resources`: Loads two chunked ILYG resources into chip memory, sets up COPPER display lists for each, enables DMA, and waits in a loop until the last word of the second resource's data matches its initial value before disabling DMA and storing a pointer.
- `copies_four_word_pairs_from_source`: Reads four consecutive longwords starting at offset 8 of the structure pointed to by a global pointer, splitting each into two 16-bit halves.
- `copies_five_word_pairs_from_source`: Reads five consecutive longwords starting at offset 8 of the structure pointed to by a global pointer, splitting each into two 16-bit halves.
- `copy_three_words_offset`: Copies three 32-bit words from a source table to a destination table starting at an offset of 74 from the destination pointer, splitting each word into two 16-bit parts.
- `register_initialization_entries`: Calls a registration routine seven times with pairs of a global data address and a count (31, 8, 3, 4, 26, 4), interleaving one call to a second registration routine with count 1.
- `copies_words_between_buffers`: Reads a source pointer from offset 4 of the stack frame, a destination pointer from offset 8, and a word count from offset 12.
- `allocate_and_initialize_entry_array`: Allocates a block of 40 bytes from memory tag 65538; if allocation fails it returns 0.
- `iterate_entries_and_invoke_handler`: Reads a count from offset 0 of the structure in a0, shifts it left by 3 to compute a size, then loops over each entry in the table pointed to by offset 8.
- `allocate_and_initialize_entry`: Allocates a 20-byte block, then conditionally allocates an aligned buffer based on dimensions from the input structure and calls a secondary initialization routine with calculated parameters.
- `free_entry_table_chain`: Loops over a count of pointer-sized entries, and for each non-null entry calls a free routine on the first field, then if the second field is non-zero calls another routine passing that field as a handler with two 16-bit values from offsets 8 and 10 of the entry as arguments, then calls a deallocation routine with the entry pointer and a size constant of 20.
- `dispatch_single_pending_entry`: Checks whether the long value at offset 4 of the structure in a0 is nonzero; if so, it pushes two word-sized values from offsets 10 and 8 as arguments along with the pointer at offset 4, calls another routine, then clears the long at offset 4 to zero before returning.
- `calls_library_function_with_parameter`: Sets up a stack frame, loads a 16-bit argument from the frame into d0, pushes it, and calls a routine via jsr.
- `copies_word_array_via_frame`: Loops to copy 16-bit words from a source array pointer stored at offset 8 of the stack frame to a destination array pointer at offset negative 8, using an index at offset negative 10 doubled for byte addressing.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_link_pea_jsr_addq_move_bne_moveq_u`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `allocate_block_and_initialize_structure`: Calls a routine with the pointer from the stack frame, then allocates a memory block of 12 bytes at address a fixed address by calling an allocation routine.
- `stores_parameters_into_structure_fields`: Loads a pointer from the stack frame into a0 and another into a1, then reads a base pointer from offset 24 of a1 into a6.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `free_two_pointers_via_trap`: Loads a pointer from offset 8 of the frame in a5, checks whether the long at offset 36 of that structure is nonzero, and if so pushes constant 12 and that value onto the stack and calls a trap routine.
- `frag_link_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `free_nested_pointer_table_entries`: Iterates over an array of long pointers from a table at offset 8 of the frame, skipping null entries.
- `allocate_audio_packet_with_size_2`: Calls an allocation routine requesting type 2 with a size of 12 bytes; if the returned pointer is null it prints an error message via a string-output routine and returns zero, otherwise it calls the same allocation routine again with type 2 using the caller-supplied size parameter, stores the result into the first field of the previously allocated packet, and on failure prints the error message and returns zero.
- `allocate_audio_packet_with_size`: Calls an allocation routine with a size taken from offset 14 of the frame and type 2, stores the result pointer through the address at offset -4 of the frame; on failure it prints an error message and returns zero, otherwise it copies fields from a source structure into the allocated packet.
- `copy_fields_between_structures`: Copies a word from offset 6 of the source structure (pointed to by the first stack argument) into offset 6 of the destination structure (pointed to by the second stack argument), then shifts the word at offset 14 of the frame right by 1 and stores it at offset 4 of the destination.
- `free_pointer_array_with_sub_allocation`: Walks an array of long pointers starting at offset 8 of the frame, advancing by 4 bytes each iteration up to a count at offset 14.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_lea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49280 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 128 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `dma_interrupt_handler`: Clears bits 0 through 2 of a global event-flag byte, acknowledges interrupt request bit 5 in the custom chip's interrupt-request register, and dispatches to one of four handlers based on which flag bit was set.
- `dispatch_dma_interrupt_events`: Saves all registers, acknowledges interrupt request bit 5 via INTREQ (writing 32 after an initial 32800), then reads a global event-flag byte and dispatches to sub-handlers based on bits 0 through 3.
- `copy_long_words_to_table_entries`: Reads a source pointer from a global variable and sets up a destination pointer into a global table at offset 170.
- `copy_word_table_and_update_state`: Copies 32 consecutive 16-bit words from a source table into a destination array at stride 4 bytes, then conditionally copies longwords from another global table when bit 0 of the flag byte in D1 is set, resets a counter and pointer when bit 2 is set, and performs a circular shift on an indexed word array when bit 3 is set, finally storing bits 3 through 7 of the flag byte into a global variable.
- `frag_moveq_move_lsl_addq_add_bra`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address, then copies a fixed memory address to d0, then shifts d0 left by 2, then adds 6 to d0, then adds 45824 to d0, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `frag_move_addq_cmp_bge_bra`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `rotate_linked_list_entries`: Clears a global word counter, then reads a global count of entries; if nonzero, it loops from the head of a linked list pointed to by another global, copying each node's second word into the previous node's first-word slot while advancing both pointers by 4 bytes.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 128 to a fixed memory address, then tests bit 7 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_move_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32896 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_subq_bcs_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the carry flag is set, then returns.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32896 to a fixed memory address, then copies 128 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `start_audio_channel_zero_dma`: Looks up a four-word audio descriptor from a table indexed by a parameter, then if a global flag is zero sets it to 2 and stores a volume byte.
- `load_object_from_file`: Opens a file by name, reads and validates a sequence of tagged resource sections (TOTL header, COLR color data, then repeated BMFO bitmap entries each followed by a 20-byte sub-record), allocating memory for each section.
- `read_and_validate_plane_resource`: Reads 8 bytes from a file handle into a global buffer via a read routine, then compares the first four bytes against the identifier PLNE; if they do not match it prints an error message, and in either case calls another routine passing the file handle, a pointer to data after the header at offset 4 of the buffer, and a size argument.
- `read_byte_from_ring_buffer`: Checks whether a buffer fill count at offset 16 of the frame equals 512; if so it refills the global buffer by calling another routine to read either 512 bytes or a partial amount from a file handle, then resets the count to zero.
- `transfer_buffered_bytes`: Fetches bytes from a source via a routine call and writes them to a destination buffer, using a loop to handle multiple bytes or a specific count, and calls another routine to refill the buffer when necessary.
- `open_file_print_error_on_failure`: Opens the file whose path is passed as an argument by calling another routine, storing the resulting handle in a local stack variable at offset minus 6.
- `validate_totl_header_and_load_packets`: Reads an 8-byte header record from a file handle stored at offset -6 of the stack frame into a global buffer, then checks whether the first four bytes match the ASCII tag 'TOTL'.
- `load_audio_packet_file_entries`: Reads 8 bytes from a file into a global buffer and checks whether the result is minus one; if so it prints an error message and returns zero, otherwise it enters a loop that reads successive APDK and an address tagged chunks from the file, allocating memory for each data chunk and storing pointers into an output array.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `validate_adpk_chunk_header`: Reads eight bytes into a global tag field from the file handle at offset negative six, then seeks past a record using a global offset value.
- `validate_adat_chunk_header`: Reads one record from the file handle at offset negative six into a global buffer, then reads eight bytes into a separate global tag field.
- `allocate_audio_packet_or_error`: Computes an even-aligned size from a global value by adding one and clearing bit zero, then calls an allocation routine with that size and a type constant.
- `read_file_entry_and_store_pointer`: Reads one record from the file handle at offset negative six of the stack frame into a global buffer, then stores the pointer to that buffer through an output pointer at offset twelve of the frame.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_adda_addq_moveq_ori`: Short code fragment that adds a fixed memory address to a6, then adds 5 to an indexed entry from a4, then loads 220 into d1, then merges 162 into d2, then merges 6 into d2, then merges 154 into d2, then merges 100 into d2, then merges 130 into d2, then merges 4 into d2.
- `invoke_dispatch_with_context`: Stores its first argument into a global variable relative to a4, then calls through a function pointer also stored relative to a4 passing itself, the second argument, and a stack address.
- `frag_link_movea_addq_move_ext_and_unlk`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then sign-extends d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `blit_sprite_pair_copper_synced`: Waits for the vertical blank bit in DMACONR, then computes horizontal overlap between two sprite descriptors and sets up the Amiga blitter with appropriate modulo, first/last minterm, and control registers.
- `format_and_output_string`: Pushes nine long arguments from its stack frame onto the machine stack in reverse order, pushes a global format-string address, calls a formatting routine to produce a string, discards the argument area, then pushes the same format-string address and calls an output routine to display or transmit the result.
- `allocate_mask_blocks_for_tables`: Initializes state flags and counters, then iterates over three pointer tables (of 5, 6, and 5 entries respectively) plus one standalone entry, allocating a memory block for each based on width and height fields at offsets 8 and 10 of each descriptor structure; on allocation failure it prints an error message referencing the mask index and returns, otherwise it stores the pointer into offset 4 of each descriptor.
- `dispatch_sprite_animation_frames`: Reads a byte index from a global variable to look up an entry in a pointer table three times, pushing the looked-up pointer along with two immediate constants (17/73, 67/54, 147/69) and a second pointer resolved through another indexed table onto the stack for each call to a shared dispatch routine.
- `advance_sprite_animation_frame`: Increments a sub-frame counter and compares it against a byte in a table indexed by the current frame number, returning early if they do not match.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_single_blitter_transfer`: Calculates a blitter size from a table, sets blitter control registers using a pointer in a0, and calls another routine.
- `setup_single_blitter_transfers`: Computes a blitter size from two words at the parameter table, sets BLTCON0 to 256 and clears BLTDMOD and BLTDPTH, then calls another routine four times, each time writing a different source pointer from offsets 8, 12, 16, and 20 of the table into BLTDPTH along with the computed size in BLTSIZE.
- `setup_three_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine three times using offsets 8, 12, and 16 from a0.
- `setup_five_blitter_transfers`: Calculates a blitter size from a table, sets blitter control registers, and calls another routine five times using offsets 8, 12, 16, 20, and 24 from a0.
- `copy_three_blocks_with_masks`: Saves register a2 to a global variable, computes a blitter size from two words at the first parameter, sets BLTCON0 to 2536 with full word masks in BLTAFWM and BLTALWM, then calls another routine three times using source pointers from offsets 8, 12, and 16 of both parameter tables and the computed size.
- `copy_four_blocks_with_masks`: Saves register a2 to a global variable, computes a blitter size from two words at the first parameter, sets BLTCON0 to 2536 with full word masks in BLTAFWM and BLTALWM, then calls another routine four times using source pointers from offsets 8, 12, 16, and 20 of both parameter tables and the computed size.
- `copy_five_blocks_with_masks`: Saves register a2 to a global variable, computes a blitter size from two words at the first parameter, sets BLTCON0 to 2536 with full word masks in BLTAFWM and BLTALWM, then calls another routine five times using source pointers from offsets 8, 12, 16, 20, and 24 of both parameter tables and the computed size.
- `format_chip_fast_key_debug`: Calls an input routine twice with arguments 2 and 4, divides each returned value by ten via a logical right shift of 10 bits, then formats and outputs a debug string reading "chipK = %d fastK = %d" using the two scaled values and a pointer passed as its first argument.
- `run_level_animation_sequence`: Loads a level descriptor from a table indexed by a global index, allocates a mask buffer (displaying an error string on failure), and initializes copper-synced sprite blitting state.
- `frag_movem_move_andi_beq_lea_addq_jsr_r`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `initialize_level_graphics_data`: Calls a setup routine with the current entry from a global pointer table, then calls a blitter transfer routine passing a bitmask of 7, a pointer at offset 8 within that entry, and a global address.
- `parse_chunked_ilyg_resource`: Opens a resource via a file-handle lookup, then validates and parses it in stages by reading 8-byte or larger tags (fourcc identifiers) from the data stream using a seek-and-read helper.
- `decompress_rows_into_buffer`: Iterates over three rows using a counter in d6, reading row lengths as words from the first parameter and source pointers from the second parameter.
- `decompress_selected_rows_into_buffer`: Takes a bitmask in d1 to select which rows to decompress, iterating bit by bit from the least significant end.
- `dispatch_blit_composition_mode`: Reads a byte at offset 16 of the structure pointed to by a0, masks it to 4 bits and shifts left by 2 to index a jump table; also computes a value from two words in a sub-structure by halving one word, multiplying by another, and subtracting 1, then tail-jumps through the selected table entry.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_move_dbra_bra`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_move_or_dbra_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 (advancing a0) to d2, then merges the memory at a2 (advancing a2) into d2, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `or_words_into_output_buffer`: Reads three pointers from offsets 0, 4, and 8 of the structure in a0, then loops d1 times: each iteration reads a word from each of the three source pointers, ORs them together into d2, stores the result as a word through a1 with post-increment, and decrements the loop counter.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_6`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_7`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_8`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_9`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_10`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_11`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `or_words_across_four_pointers`: Loads four pointers from offsets 0, 4, 8, and 12 of the structure in a0, then reads one word from each pointer, ORs all four words together, and stores the result through a1 with post-increment.
- `blit_with_inline_wait_loop`: Sets BLTCON0 to 496, writes 65535 to BLTADAT, clears BLTDMOD, loads BLTDPTH from offset 4 of the parameter table, then selects a word from a local jump table indexed by the low nibble of offset 8 and writes it to BLTALWM.
- `load_all_game_resources`: Sequentially loads all game resource files by calling two loader routines with filename strings, allocating buffers for each loaded resource, and returns 1 on success or 0 if any single load fails.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_link_pea_jsr_addq_tst_bne_moveq_un`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `clear_word_and_invoke_handler`: Loads a global address into a0, clears the word at offset 8 of that structure, then reads the word at offset 4 as an argument and pushes it along with the long value at offset 0 onto the stack before calling another routine via bsr.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (subq.w, addq.b) and then falls through into the code that follows, with no return of its own.
- `frag_link_movem_move_add_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then loads 0 into d4, then jumps to another point in the code.
- `frag_movea_move_tst_ble_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d5, then tests d5, then branches if the comparison was less or equal, then compares d5 with 64, then branches if the comparison was less, then copies the memory at an offset from a5 to a0, then copies 127 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_asl_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d5 to d0, then shifts d0 left by 1, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_tst_bge_cmp_bgt_movea_move_bra`: Short code fragment that tests d5, then branches if the comparison was greater or equal, then compares d5 with 191, then branches if the comparison was greater, then copies the memory at an offset from a5 to a0, then copies 128 to the memory at a0, then jumps to another point in the code.
- `store_byte_and_advance_counter`: Reads a pointer from offset 8 of the structure in a5, adds d5 to itself into d0, stores d0 as a byte through that pointer, increments the longword at offset 8 of the structure by one and increments d4 by one, then compares d4 against the word at offset 14 of the structure and branches backward if below.
- `register_second_batch_entries`: Calls a registration routine four times with counts 5, 6, 5, and 1 against successive global data addresses, then calls a second registration routine eight times with counts 18, 1, 1, 14, 20, 10, 11, and 1 against other global addresses, interleaving one more call to the first registration routine with count 1.
- `load_all_level_resources`: Sequentially loads all graphic resources for a level by repeatedly calling a file-check routine with resource names (such as ACandG.pkt, CGTunnel.Pkt, Choice_Bob.Pkt, FRM.pkt, Launch.pkt, LnchMask.Pkt, LnchScr.pkt, Ltrs.pkt, NRM.pkt, SledTunnel.Pkt, View.pkt) and a chunked ILYG resource loader with associated destination buffers.
- `allocate_and_clear_sprite_tables`: Allocates memory for three separate sprite descriptor tables (31, 8, and 3 entries) by calling an allocation routine with width and height parameters from each entry, then frees all previously allocated entries in those tables if any allocation fails.
- `run_camera_scroll_sequence`: Loops through two phases of camera scrolling, each iteration calling a blit routine with parameters from indexed tables while decrementing a vertical offset by 4 per step, reading VHPOSR to synchronize frame transitions, and toggling a global flag bit after each scroll step.
- `execute_four_blt_transfers_with_wait`: Enables DMA by writing 32768 to DMACON, then sets BLTCON0 to 256 with BLTDMOD at 27 and a blitter size of 6919, loading BLTDPTH from the first pointer plus 1814.
- `blit_sprite_pair_copper`: Waits for vertical blank by polling bit 14 of DMACONR, then computes source clipping offsets from two sprite descriptors and programs the Amiga blitter to copy a rectangular region between two chip-memory sources into a destination buffer.
- `initialize_level_and_run_frame_loop_2`: Allocates a launch bitmap, initializes four entries from a descriptor table at a global pointer array (freeing them on failure), sets up copper-list blit parameters including a sprite pair and scroll offsets, then enters a main loop that updates scrolling coordinates with wrapping arithmetic, calls a blit routine to compose the display, toggles a double-buffer flag, and waits for vertical blank before repeating.
- `calculate_signed_differences`: Calculates two signed differences from values in a structure, updates two pointers with sign-based 16-bit values, and then performs conditional data movement and arithmetic based on which difference is smaller.
- `run_level_sequence_loop`: Allocates a block of 320 bytes, initializes level data via helper routines, then loops through up to 15 stages checking a global frame counter, loading sprite descriptors from a table indexed by stage number, shifting a scroll offset array, setting audio channel volume, and toggling a state flag between two values each iteration.
- `initialize_level_and_run_frame_loop`: Allocates a 320-by-200 block with five sub-blocks, then loads four sprite descriptors from a table of pointers, allocating chip memory for each and copying word data into them.
- `switch_frame_and_reinitialize_state`: Clears a global word at offset 28F2, then reads a byte index from a global variable, uses it to look up an entry in a table of pointers at a global address (index scaled by four), and pushes that pointer along with a value from the frame onto the stack before calling another routine.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 130 to a fixed memory address, then copies 125 to a fixed memory address, then copies 200 to a fixed memory address, then copies 55 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `frag_movem_move_andi_beq_addq_jsr_rte`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `advance_frame_and_dispatch_blit`: Reads a byte index from a global variable, scales it by 4 to look up an entry in a table of pointers, and calls another routine with that entry as argument.
- `clears_memory_and_requests_supervisor`: Calls another routine, then zeroes 620 longwords starting at a global buffer using a counted loop.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `format_string_via_callback`: Stores the first argument from the stack frame into a global output pointer, then calls a formatting routine passing the second argument, a callback address, and a pointer to the remaining arguments on the stack.
- `writes_byte_to_output_stream`: Reads a byte from offset 11 of the stack frame into d0, stores it at the address held in a global pointer, increments that global pointer by one, sign-extends and masks d0 to a full longword, then returns.
- `formats_signed_integer_as_string`: Converts a signed 32-bit integer into its decimal ASCII representation written backward into a buffer pointed to by a parameter.
- `format_printf_style_string`: Parses a printf-style format string character by character, handling percent signs with flags (minus for left-justify, zero-pad), width (numeric or star from argument pointer), precision after a dot, and conversion specifiers c, d/i, o, s, u, x.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `compute_signed_division_with_sign`: Saves registers d1 and d4, takes the absolute value of d0 and d1 while counting sign corrections in d4, then calls a routine to perform the division.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divides_32_bit_unsigned_integers`: Performs a 32-by-16 bit unsigned division when the upper word of d1 is zero by splitting d0 into two halves and applying divu twice.
- `multiply_32_bit_values`: Multiplies two 32-bit register values by splitting each into 16-bit halves and summing the cross products with the low-half product, which yields the low 32 bits of the full product.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_position_from_table`: Extracts a value from a table using a masked and shifted byte from the stack, calls a routine to modify it, and then adds the result to a global value stored at an offset in a structure.
- `fill_tables_with_processed_data`: Initializes a table with halved values from another table, then enters four successive loops that call two routines to fetch data and store it into different table locations.
- `play_audio_channel_sequence_2`: Reads command bytes from a sequence table pointed to by the structure at frame pointer offset -4, setting audio sample pointer, length, volume, and period registers for an Amiga audio channel via DMACON writes, then recursively calls itself when encountering opcode 129 with a sub-command byte selecting one of several preset parameter sets.
- `set_audio_channel_parameters`: Stores a sample pointer from a global address into offset 20 of the structure at frame pointer minus 4, sets the volume word at offset 30 to 45 and the length word at offset 24 to 1500, stores a sequence table address from a global location into offset 26, then branches into a shared audio playback routine.
- `set_alternate_audio_parameters`: Stores a different sample pointer from another global address into offset 20 of the structure at frame pointer minus 4, sets the volume word at offset 30 to 60 and the length word at offset 24 to 1500, stores the same sequence table address into offset 26, then branches into a shared audio playback routine.
- `set_third_audio_parameters`: Stores a sample pointer from yet another global address into offset 20 of the structure at frame pointer minus 4, sets the volume word at offset 30 to 40 and the length word at offset 24 to 1500, stores the same sequence table address into offset 26, then branches into a shared audio playback routine.
- `set_low_volume_audio_parameters`: Stores a sample pointer from a global address into offset 20 of the structure at frame pointer minus 4, sets the volume word at offset 30 to 10 and the length word at offset 24 to 2500, stores a different sequence table address from another global location into offset 26, then branches into a shared audio playback routine.
- `play_audio_channel_sequence`: Reads command bytes from a sequence table pointed to by the structure at frame pointer offset -4, setting audio sample pointer, length, volume, and period fields in that structure for each command type via a switch on values 0 through 6.
- `traverses_linked_list_calling_handlers`: Checks a global flag and increments a global counter, then walks a doubly-linked list starting from a global head pointer.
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
