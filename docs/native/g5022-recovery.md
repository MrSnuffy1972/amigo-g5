# Game 5022 (Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05022). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1832016 top-level bytes in 4 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 4 of 4 units identical (bytes and relocations), 10 raw-word lines |
| Functions named and described | pass, 199 of 199 named (0 author symbols), 199 of 199 described (66 by rule, 105 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2213 of 2213 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 6700 of 6701 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 6711 |
| code | 24304 |
| data | 1654105 |
| padding | 976 |
| unused | 145920 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf:bootblock | 1 | 6 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf boot-block load | 1 | 85 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6274 | 186 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 336 | 10 |

## Cases handled

- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: custom-format (non-DOS) disk, 1619 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: custom-format (non-DOS) disk, 1612 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: the boot block reads 4096 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- runtime segment an address (play-rs-m1500): 1994 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 219 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 2 call target
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 1 logged loads cover 4096 bytes of the image
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: blocks 11-1621 (bytes 5632-830464) outside the filesystem hold data, not code (opcode density 0.012, entropy 6.24)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 2-23 (bytes 1024-12288) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.81)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 25-992 (bytes 12800-508416) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.67)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 994-994 (bytes 508928-509440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 997-997 (bytes 510464-510976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 1000-1000 (bytes 512000-512512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 1003-1621 (bytes 513536-830464) outside the filesystem hold data, not code (opcode density 0.014, entropy 5.53)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf:bootblock

- `frag_move_jsr_jmp`: Short code fragment that copies 2 to the memory at an offset from a1, then copies 1024 to the memory at an offset from a1, then copies an address to the memory at an offset from a1, then copies 4096 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf boot-block load

- `bk_refill_bit_buffer`: Depacker bit reader refill: fetches the previous longword of the packed stream, folds it into the checksum and shifts out its lowest bit with a marker bit entering at the top.
- `bk_read_bits`: Depacker bit reader: collects the number of bits given in D1 from the bit buffer into D2, most significant first, refilling from the packed stream whenever the buffer runs empty.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_or_clr_unlk_rts`: Short code fragment that merges the memory at a4 (advancing a4) into d2, then clears a fixed memory address, then removes the stack frame held in a5, then returns.
- `initialize_structure_and_clear_slots`: Computes a value from a parameter word by adding 15, shifting right by 3, and masking to an even number, then stores it along with two other parameters into the structure pointed to by the first argument.
- `allocate_and_initialize_block`: Computes a size from a parameter by adding 15, shifting right by 3, and masking off the low bit, then calls an allocation routine with that size and a constant of 2.
- `compute_size_and_call_helper`: Computes an aligned size from a parameter by adding 15, shifting right by 3, and masking to an even value, then passes that result and another parameter through a multiplication routine.
- `clear_word_array_elements`: Clears an array of 16-bit words by iterating from zero up to half of a count parameter, writing zero at each successive word offset in the buffer pointed to by the first argument.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `build_and_process_node_list`: Calls a helper to create a node from a parameter, then repeatedly calls another routine with type 4 and count 1 to allocate entries, storing results in local variables.
- `process_nodes_in_loop`: Calls a helper routine with three arguments (1, 4, and a pointer to a local variable) in a loop body, then adds a stride value from the frame to a memory location pointed to by a base pointer stored in the frame.
- `iterate_ring_buffer_entries`: Loops over entries in a global ring buffer, calling a check routine on the first argument each iteration.
- `allocate_and_zero_memory_block`: Checks a condition on the stack; if not met, calls trap function 0 to allocate memory of a given size.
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
- `clear_sprite_data_registers`: Writes 32 to the DMACON register at address a fixed address, then loops eight times clearing one word from each of two sprite data register arrays (at offsets corresponding to a fixed address and a fixed address with stride 8) by zeroing them via computed addresses.
- `disable_interrupts_and_call`: Disables all custom interrupts by writing 32767 to the interrupt enable register, acknowledges and clears any pending interrupt via the interrupt request registers, sets DMA control to 33856, then calls another routine; if it returns zero the routine branches into an infinite loop, otherwise it falls through to a second branch target.
- `frag_jsr_move_tst_bne_bra`: Short code fragment that calls another routine, then copies 384 to a fixed memory address, then calls another routine, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_pea_jsr_addq_tst_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then jumps to another point in the code.
- `run_main_game_loop`: Initializes display resources by setting COP1LCH and DMACON, allocates memory via resource manager using SMusic.Obj tag, loads graphics subsystems through sequential subroutine calls, then enters a main loop that polls CIAA_PRA for joystick fire button input to exit.
- `frag_link_move_clr_moveq_bra`: Short code fragment that creates a stack frame in a5, then copies d4 to the stack, then clears a fixed memory address (2 times in a row), then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 10, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_2`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 5, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_3`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 6, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clear_word_table_entries`: Loops from index 0 to 4 in register d4, clearing each 32-bit element of a global table at base address with the index scaled by 4.
- `clears_word_array_and_globals`: Loops 18 times using a counter in d4, clearing each 32-bit element of a table at base address with index scaled by 4.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_4`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 11, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_ten_word_elements`: Loops 10 times using a counter in d4, clearing each 32-bit element of a table at a fixed base address with the index scaled by 4.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_5`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 14, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_twenty_word_elements`: Loops 20 times using a counter in d4, clearing each 32-bit element of a table at a fixed base address with the index scaled by 4.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_6`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 31, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_7`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 8, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_8`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 3, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_four_word_elements`: Loops 4 times using a counter in d4, clearing each 32-bit element of a table at a fixed base address with the index scaled by 4.
- `frag_moveq_move_asl_lea_clr_addq_cmp_bc_9`: Short code fragment that loads 0 into d0, then copies d4 to d0, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then clears an indexed entry from a0, then adds 1 to d4, then compares d4 with 26, then branches if the carry flag is set, then loads 0 into d4, then jumps to another point in the code.
- `clears_elements_and_returns`: Loops 4 times using a counter in d4, clearing each 32-bit element of a table at a fixed base address with the index scaled by 4.
- `allocate_paired_entry_blocks`: Calls an allocation routine twice with parameters mask 255, count 4, size 200 and element size 320, storing the first result in a global variable and the second in another global; returns zero if either allocation fails, otherwise returns one.
- `allocate_paired_blocks_count_five`: Calls an allocation routine twice with parameters mask 255, count 5, size 200 and element size 320, storing the first result in a global variable and the second in another global; returns zero if either allocation fails, otherwise returns one.
- `initialize_and_load_display_resources`: Checks a global pointer and calls an initialization routine if it is zero, then writes to COP1LCH and DMACON registers to configure custom chip display settings.
- `load_chipset_display_resources`: Opens a named resource by tag, allocates chip memory for two data blocks using sizes from global variables, copies three-word descriptors into them, sets the COP jumper length register to the first block address, enables DMA with value 32896 in DMACON, stores the second block address as a blitter wait target, then re-enables DMA with value 33024 and copies a word from a global table into the structure at offset 8.
- `copies_four_words_to_buffer`: Loads a pointer from a global variable, skips its first 8 bytes, then copies four consecutive 32-bit values into a destination buffer starting at a fixed address.
- `copies_five_words_to_buffer`: Loads a pointer from a global variable, skips its first 8 bytes, then copies five consecutive 32-bit values into a destination buffer starting at a fixed address.
- `copy_three_words_offset`: Copies three 32-bit words from a source table to a destination table starting at an offset of 74 from the destination pointer, splitting each word into two 16-bit parts.
- `free_all_resource_arrays`: Calls a free routine seven times in sequence for different global pointer arrays with counts 31, 8, 3, 4, 1, 26 and 4, then returns one to indicate success.
- `frag_movea_move_subq_dbra_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to d0, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `allocate_and_initialize_child_entries`: Allocates a structure of size 40 bytes, then loops over a count from the frame, testing each index bit against a mask parameter and allocating or initializing child entries for matching indices.
- `iterate_child_entries_with_mask`: Reads a count from offset 0 of a structure in a0, multiplies it by 8 for a total size, then loops over child entries indexed by a counter.
- `frag_link_pea_jsr_addq_move_bne_moveq_u`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_movea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to a0, then copies the memory at an offset from a5 to a1, then copies the memory at a0 to the memory at an offset from a1, then copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_pea_move_jsr_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `allocate_small_block_with_check`: Calls an allocation routine with size parameter 8 and tag a fixed address, storing the returned pointer into a local frame variable.
- `allocate_block_and_store_pointer`: Computes an aligned size from a word at offset 10 of the frame by adding 15, shifting right by 3, and masking to an even value, then calls a helper with that size and a word from offset 14.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then jumps to another point in the code.
- `frag_link_tst_bne_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frees_linked_list_nodes`: Loads a pointer from the stack frame at offset 8, tests it for zero, and if nonzero calls another routine twice: first with two arguments read from the pointed-to structure (field at offset 4 and field at offset 0), then with that same pointer and the constant 8.
- `create_bitmap_entry_structure`: Allocates a 20-byte control block, then branches on a type byte at offset 9 of the input descriptor: if type is one it computes a pixel-data size from width and height fields, allocates chip memory for it, and also allocates child entries; otherwise it directly allocates child entries.
- `free_child_entry_arrays`: Loops over a count of pointer slots from the stack frame, advancing by 4 bytes each iteration.
- `free_child_pointer_and_clear`: Checks whether offset 4 of a structure passed on the stack is nonzero; if so, it pushes three arguments (the pointer at offset 4, a word from offset 8, and a word from offset 10) onto the stack and calls another routine to free or release it.
- `allocate_buffer_and_save_source`: Calls a library stub at an absolute address with a word count from offset 14 of the frame to allocate a buffer, storing the returned pointer in a local variable.
- `copies_word_array_by_count`: Loops copying 16-bit words from a source array (pointer at offset 8 of the stack frame) to a destination array (pointer at offset -8 of the stack frame), using an index at offset -10 scaled by 2.
- `frag_link_tst_bne_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a5, then branches if the last result was not zero, then removes the stack frame held in a5, then returns.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_link_pea_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `frees_nested_pointer_structures`: Iterates over an array of pointers (count from offset 14 of the stack frame).
- `allocate_small_audio_packet_block`: Allocates a 12-byte block of memory type 2 by calling an allocation routine.
- `allocate_audio_packet_with_fields`: Calls an allocation routine with a size taken from offset 14 of the stack frame and memory type 2, storing the returned pointer into the caller's output location.
- `copy_fields_between_structures`: Copies three 16-bit fields from a source structure (at offsets 6, 8, and 14) to a destination structure (at the same offsets), where the value written to offset 4 of the destination is half of the source word at offset 14 obtained by a logical right shift.
- `free_linked_node_list`: Iterates over an array of pointers, and for each non-null entry whose own first field is also non-null, reads a 16-bit count at offset 4 of that child node, doubles it, and calls another routine twice to free the child's data block and then the child node itself.
- `frag_link_lea_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49184 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_lea_move_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_lea_move_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then loads the address of a location in the code into a0, then copies a0 to a fixed memory address, then copies 49280 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies 128 to a fixed memory address, then removes the stack frame held in a5, then returns.
- `handle_audio_dma_interrupt`: Saves all registers, clears the CIA-A interrupt request bit 5 in the custom chip INTREQ register, then dispatches on bits 0 through 3 of a global flag byte.
- `dma_transfer_interrupt_handler`: Saves all registers, clears the CIA-A interrupt request bit 5 in INTREQ, then re-enables DMA via DMACON.
- `frag_move_addq_cmp_bge_bra`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then compares d0 with a fixed memory address, then branches if the comparison was greater or equal, then copies d0 to a fixed memory address, then jumps to another point in the code.
- `rotate_word_queue_entries`: Clears a global word to zero, then if a global count is nonzero shifts all entries in a queue one position forward using a dbra loop, copying each word to the next slot and wrapping the first entry to the end.
- `frag_movem_move_btst_beq_bsr_rte`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then copies 128 to a fixed memory address, then tests bit 7 of d0, then branches if the last result was zero, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `frag_lea_move_cmpi_bne_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32896 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then compares a fixed memory address with 0, then branches if the last result was not zero, then returns.
- `frag_cmpi_beq_move_rts`: Short code fragment that compares a fixed memory address with 1, then branches if the last result was zero, then copies 1 to a fixed memory address, then returns.
- `frag_subq_bcs_rts`: Short code fragment that subtracts 1 from a fixed memory address, then branches if the carry flag is set, then returns.
- `frag_move_rts_2`: Short code fragment that copies 0 to a fixed memory address, then copies 1 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32896 to a fixed memory address, then copies 128 to a fixed memory address (2 times in a row), then copies 1 to a fixed memory address, then copies 0 to a fixed memory address (2 times in a row), then returns.
- `start_audio_channel_zero`: Looks up a sound descriptor pointer from a table indexed by the first parameter, and if a global state byte is zero, sets it to 2, stores a volume byte from the second parameter, then checks bit 7 of the custom CIA-1 initialization register.
- `load_object_from_file`: Opens a file by name, reads and validates a sequence of four-character chunk tags (TOTL, COLR, BMFO) from it, allocates a 20-byte control block for each object via a creation routine, then iterates over bitmap entries checking a bitmask at offset 16 of the object header to selectively load sub-elements by calling a processing routine with element pointers and the file handle.
- `read_and_validate_bitplane_chunk`: Calls a file-reading routine to fetch 8 bytes from a global file handle into a local buffer, then compares the result against the four-character tag 'PLNE'. If the tag does not match it displays an error message; otherwise it calls another routine passing the read data size and the original caller's parameters to process the bitplane chunk.
- `read_buffered_byte_refill`: Checks whether a buffer position counter equals 512; if so, it calls another routine to refill the global buffer from a source pointer, reading either 512 bytes or fewer depending on remaining count, then resets the counter to zero.
- `transfer_buffered_bytes`: Fetches bytes from a source via a routine call and writes them to a destination buffer, using a loop to handle multiple bytes or a specific count, and calls another routine to refill the buffer when necessary.
- `open_file_or_report_error`: Attempts to open a file using a filename pointer stored at offset negative 46 of the frame pointer, calling another routine with the file handle argument and the filename.
- `check_totl_header_and_load_audio_packets`: Reads 12 bytes from a file handle stored in the stack frame, then reads an 8-byte header into a global buffer and checks whether it matches the four-character tag 'TOTL'.
- `load_audio_packet_file_chunks`: Reads 8 bytes from a global file handle into a buffer and checks for an error return of minus one, displaying a load error message if so.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `verify_adpk_chunk_header`: Reads eight bytes from the file into a global buffer, seeks forward by a global offset value, then reads another eight-byte header.
- `verify_adat_chunk_header`: Reads a chunk header from the file into a global buffer and then reads eight bytes of data from that same buffer.
- `allocate_audio_packet_block`: Computes an even-aligned size from a global value, calls an allocation routine with that size and a memory type constant, and stores the result at offset negative ten of the frame.
- `read_audio_packet_entry`: Reads one entry from the file at offset zero of a global file position into a buffer, stores that value through a pointer at offset negative ten of the frame, increments a word counter at offset negative two and advances an output pointer at offset twelve by four bytes.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_moveq_ori`: Short code fragment that loads 162 into d1, then merges 104 into d2, then merges 204 into d2, then merges 96 into d2, then merges 42 into d2, then merges 72 into d2, then merges 202 into d2.
- `invoke_callback_with_context`: Stores a context pointer into a global variable relative to a4, calls a function pointer also stored relative to a4 passing the context and a second parameter along with a stack argument, then clears the global context pointer back to zero and returns the result of the callback.
- `frag_link_movea_addq_move_ext_and_unlk`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a4 to a0, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies d0 to the memory at a0, then sign-extends d0, then masks d0 with 255, then removes the stack frame held in a5, then returns.
- `blit_sprite_pair_copper`: Waits for vertical blank by polling DMACONR bit 14, then computes a clipped blit region between two sprite descriptors using their widths, heights and offsets.
- `format_and_display_message`: Pushes nine long parameters from the stack frame onto the stack along with a pointer to a format string in a global variable, calls a printf-style formatting routine that stores the buffer pointer globally, then calls a second routine with the same format string pointer before returning.
- `allocate_mask_arrays_and_run_loop`: Allocates chip memory for mask descriptors across four groups (5, 6, 5 entries from tables at offsets 9748, 9768, 9792, and a single entry at 9812), displaying an error message and returning on allocation failure.
- `draw_three_sprite_pairs`: Reads a byte index from a global variable and uses it to look up a descriptor pointer from a table at offset 2B88.
- `advance_animation_frame_and_blit`: Increments a frame counter and checks it against an expected value from a table; if they match, it performs two blit operations using descriptors from a global-indexed table at coordinates 124 and 217, updates a pointer from the descriptor offset 8, toggles bit 0 of a global byte, and advances frame indices with wraparound at 18.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `setup_single_blitter_transfer`: Computes a blitter size from two words in the parameter table pointed to by a0, sets BLTCON0 to 256 and clears BLTCON1 and BLTDMOD, writes the destination pointer from offset 8 of the table into BLTDPTH and the computed size into BLTSIZE, then calls another routine to start the transfer.
- `setup_multiple_blitter_transfers`: Calculates a blitter size word from two values in the parameter structure by shifting one left by 6 bits and the other right by 1, then OR-ing them.
- `setup_three_blitter_transfers`: Computes a blitter size from two words in the parameter table pointed to by a0, sets BLTCON0 to 256 and clears BLTCON1 and BLTDMOD, then performs three sequential blitter transfers by writing destination pointers from offsets 8, 12, and 16 of the table into BLTDPTH with the same size in BLTSIZE, calling another routine after each transfer.
- `setup_five_blitter_transfers`: Computes a blitter size from two words in the parameter table pointed to by a0, sets BLTCON0 to 256 and clears BLTCON1 and BLTDMOD, then performs five sequential blitter transfers by writing destination pointers from offsets 8, 12, 16, 20, and 24 of the table into BLTDPTH with the same size in BLTSIZE, calling another routine after each transfer.
- `configure_blit_descriptors`: Saves a register, computes a blitter control word from two source fields, programs fixed first-word/last-mask and modulo values, then writes three blitter descriptor pairs of source pointer, destination pointer, and control word at offsets 80, 84, and 88.
- `configure_blit_copr_registers`: Saves a register, computes a blitter size word from two fields of a structure passed on the stack, writes fixed values to several Coprocessor control registers, then programs four blit pairs by writing source and destination addresses and the computed size into offsets 80, 84, and 88 of the Coprocessor register block.
- `configure_blit_dma_list`: Saves a register, computes a blitter size word from two values at the first pointer argument, then programs the custom chip's blitter control registers (BLTCON0 to 2544, BLTCON1 and BLTDMOD/BLTAMOD to zero, BLTAFWM/BLTALWM to 65535).
- `display_chip_fast_k_values`: Reads two values via trap 2 (offsets 2 and 4), divides each by 10 using a right shift, then formats and displays them along with a caller-supplied pointer using the format string "%s chipK = %d fastK = %d".
- `process_frame_and_decode_blocks`: Selects an entry from a pointer table by a global index, decodes RLE block data for three blocks, and configures blitter transfers using word values from lookup tables indexed by a loop counter.
- `frag_movem_move_andi_beq_lea_addq_jsr_r`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `initialize_current_scene_data`: Looks up a descriptor pointer from a table indexed by a global byte at offset 2276 and passes it to another routine, then calls a second routine with that pointer plus an offset of 8 bytes into the descriptor, a value from a global at offset 2A38, and the constant 7.
- `parse_chunk_and_build_entries`: Opens a named resource via a lookup routine, then reads a sequence of four-character tags from it to validate the structure: a top-level tag, a color tag, a format tag, and per-entry panel tags.
- `decode_rle_block_data`: Decodes compressed block data for three blocks by iterating over a command table at offset 10 of the first parameter structure and a pointer list from the second parameter.
- `decode_rle_bitmask_data`: Decodes compressed block data selected by individual bits of a bitmask in d1, processing up to three blocks.
- `dispatch_blit_composition_mode`: Reads a composition-mode nibble at offset 16 of the input structure, computes a pixel count from two words in a sub-structure pointed to by the first field (halving one word, multiplying by another, subtracting one), and tail-jumps through a 16-entry jump table indexed by that nibble.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movea_move_dbra_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_move_or_dbra_bra`: Short code fragment that copies the memory at a0 to a0, then copies the memory at a0 (advancing a0) to d2, then merges the memory at a2 (advancing a2) into d2, then copies d2 to the memory at a1 (advancing a1), then loops back while counting down d1, then jumps to another point in the code.
- `frag_movea_bra_2`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `or_words_into_output_buffer`: Loops d1 times, each iteration loading a word from the pointer at offset 0 of the structure in a0, OR-ing it with successive words from the structures pointed to by a2 and a3, storing the result through a1, then branching back to repeat.
- `frag_movea_bra_5`: Short code fragment that copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_6`: Short code fragment that copies the memory at an offset from a0 to a2, then jumps to another point in the code.
- `frag_movea_bra_7`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_8`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_9`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `frag_movea_bra_10`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then jumps to another point in the code.
- `frag_movea_bra_11`: Short code fragment that copies the memory at an offset from a0 to a2, then copies the memory at an offset from a0 to a3, then copies the memory at an offset from a0 to a0, then jumps to another point in the code.
- `or_four_word_sources_into_destination`: Loads four source pointers from offsets 4, 8, 12, and 0 of the structure in a0, then loops d1 times reading one word from each source, OR-ing them together, and writing the result to successive words at the pointer in a1.
- `configure_blt_transfer`: Configures Blitter control registers, sets source address and mask from a parameter structure, computes a combined width-height value from two words at the dereferenced pointer, waits for bit 6 of the DMA request register to clear, then returns that value.
- `load_all_level_resources`: Sequentially loads all resource files for a level by calling file-loading routines with string names referencing packet data such as border, bob, fireball, girlies, killian, sub-zero and camera packets, allocating bitmap entries of size 32 via a bitmap allocation routine between groups of loads.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_link_pea_jsr_addq_tst_bne_moveq_un`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine, then adds 8 to a7, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `clear_field_and_invoke_callback`: Loads a global base address into a0, clears the word at offset 8 of that structure, then pushes the word at offset 4 and the longword at offset 0 onto the stack and calls another routine via bsr.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (subq.w, addq.b) and then falls through into the code that follows, with no return of its own.
- `frag_link_movem_move_add_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to d0, then adds d0 to the memory at an offset from a5, then loads 0 into d4, then jumps to another point in the code.
- `frag_movea_move_tst_ble_cmp_blt_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to d5, then tests d5, then branches if the comparison was less or equal, then compares d5 with 64, then branches if the comparison was less, then copies the memory at an offset from a5 to a0, then copies 127 to the memory at a0, then jumps to another point in the code.
- `frag_movea_move_asl_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies d5 to d0, then shifts d0 left by 1, then copies d0 to the memory at a0, then jumps to another point in the code.
- `frag_tst_bge_cmp_bgt_movea_move_bra`: Short code fragment that tests d5, then branches if the comparison was greater or equal, then compares d5 with 191, then branches if the comparison was greater, then copies the memory at an offset from a5 to a0, then copies 128 to the memory at a0, then jumps to another point in the code.
- `store_byte_and_advance_pointer`: Reads a byte from a global variable, adds another byte value to it, stores the result through a pointer loaded from offset 8 of the structure in a5, then increments that pointer by one and a counter in d4 by one.
- `free_all_child_pointer_arrays`: Calls two deallocation helpers thirteen times in sequence, passing a pointer to a global table entry and an element count each time, to release all child pointer arrays associated with the game's data structures before returning.
- `load_all_level_resources_2`: Sequentially loads all resource files for a level by calling a file-loading routine and a chunk-parsing routine for each named packet (including ACandG.pkt, CGTunnel.Pkt, Choice_Bob.Pkt, FRM.pkt, Launch.pkt, LnchMask.Pkt, LnchScr.pkt, Ltrs.pkt, NRM.pkt, SledTunnel.Pkt, View.pkt), returning 0 on the first failure or 1 after all resources are successfully loaded.
- `initialize_sprite_arrays_and_fill`: Allocates chip memory for three sprite descriptor arrays (31, 8, and 3 entries) by calling an allocation routine with width and height from each entry, stores the returned pointers, then fills a screen region with 255 bytes in decreasing-width rows and calls a blit composition routine to transfer them.
- `run_level_scroll_sequence`: Runs a timed scrolling sequence by looping through frames: each iteration advances a pointer table entry, calls a blit routine with parameters derived from a vertical position counter that decrements by 4 each frame, conditionally triggers additional blits at specific counter thresholds, toggles a double-buffer index in a global variable, and waits for the vertical blank via VHPOSR before proceeding.
- `execute_multiple_blit_transfers`: Enables DMA via DMACON, then performs up to four Blitter transfers by setting BLTDMOD, BLTDPTH (derived from pointers in a0 plus constants 1814 or 2568), and BLTSIZE registers.
- `blit_bitmap_with_scroll_offset`: Waits for the blitter busy bit to clear, then computes horizontal and vertical scroll offsets from two source descriptors and configures the Amiga blitter with first-word masks, modulo values, and pointer registers derived from a lookup table.
- `allocate_bitmaps_start_main_loop`: Allocates four bitmaps of size 320 by 200, then iterates over a table of four entries computing chip memory for each and storing the result at offset 4, freeing all on failure.
- `calculate_signed_differences`: Computes two signed differences from pairs of values in the stack frame, negates each if negative and stores a sign flag of -1 or 1 through pointers at offsets 24 and 28.
- `run_level_sequence_loop`: Allocates a 320x200x5x255 structure, initializes sprite data for 26 entries via subroutines, sets audio volume to 5 and toggles a state flag.
- `initialize_level_and_run_frame_loop`: Allocates a display buffer via a memory allocation routine, initializes four sprite descriptors by computing their dimensions and loading them into a global table, then sets up animation parameters from global variables.
- `advance_child_entry_and_reinitialize`: Advances a pointer by 8 bytes into the child entry indexed by d0 within the structure in a0, stores it to a global variable, sets a global byte to 3, and toggles bit 0 of another global byte.
- `frag_move_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 130 to a fixed memory address, then copies 125 to a fixed memory address, then copies 200 to a fixed memory address, then copies 55 to a fixed memory address, then copies the memory at an offset from a7 to a fixed memory address, then returns.
- `frag_movem_move_andi_beq_addq_jsr_rte`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `process_indexed_entry_and_toggle_flag`: Reads a byte index from a global variable, scales it by 4, and uses it to look up an entry in a global table.
- `initialize_and_supervise_startup`: Calls another routine, then zeroes 616 longwords starting at a global buffer using a counted loop.
- `frag_lea_jsr_move_bne_bra`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was not zero, then copies an address to d7, then calls another routine, then jumps to another point in the code.
- `frag_jsr_addq_rts`: Short code fragment that calls another routine, then adds 8 to a7, then returns.
- `frag_lea_rts`: Short code fragment that loads the address of a fixed memory address into a4, then returns.
- `format_string_with_callback`: Saves a buffer pointer from the stack frame into a global variable, then calls a printf-style formatting routine with a callback function pointer and argument list.
- `store_byte_and_advance_pointer_2`: Stores the low byte of a parameter from the stack frame into the global buffer at address 33870, then increments that global pointer by one and returns the stored byte sign-extended to long.
- `format_signed_integer_to_string`: Converts a signed 32-bit integer to its decimal string representation by repeatedly dividing it with two helper routines, storing each remainder digit from a lookup table into a buffer pointed to by a parameter at offset 16 and writing backwards.
- `format_printf_style_string`: Parses a printf-style format string character by character: non-percent characters are passed through a callback function pointer, while percent sequences are parsed for optional minus flag, zero padding, width (digit or star from an argument pointer array), precision after a dot, and a conversion specifier among c, d, o, s, u, x.
- `perform_signed_division`: Checks the signs of d0 and d1, calls another routine, and optionally negates the result before combining it with d1 into a 32-bit value.
- `multiply_signed_16bit_values`: Takes the absolute values of two signed 16-bit integers in d0 and d1, counting how many were negative in d4, then calls a routine to multiply them.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `frag_move_bsr_tst_rts_2`: Short code fragment that copies d1 to the stack, then calls another routine, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32_bit_unsigned_values`: Performs unsigned division of a 32-bit value in d0 by a 32-bit value in d1.
- `multiply_32_bit_values`: Multiplies two 32-bit register values by splitting each into 16-bit halves and summing the cross products with the low-half product, which yields the low 32 bits of the full product.
- `call_library_vector_462`: Library stub: loads a library base from a global variable and calls the library function at offset minus 462 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_position_from_table`: Extracts a word from a global table at a fixed address using bits 0 through 2 of a byte parameter shifted left by one as an index.
- `fill_tables_with_processed_data`: Initializes a word table at a fixed address by storing halved values from the preceding entry for indices 1 through 7.
- `play_audio_sample_sequence_2`: Reads control bytes from a sample table indexed by a counter stored in the structure pointed to by frame pointer minus four, writes a DMA channel enable bit to DMACON, and for each control byte equal to 129 configures audio channel length, period, and volume registers before enabling DMA playback.
- `initialize_audio_playback_entry`: Stores a long from a global variable at offset 20 of the structure pointed to by the frame pointer minus four, sets the word at offset 30 to 45 and the word at offset 24 to 1500, stores the address of a data table at offset 26, then branches into shared code.
- `initialize_second_audio_entry`: Stores a long from a global variable at offset 20 of the structure pointed to by the frame pointer minus four, sets the word at offset 30 to 60 and the word at offset 24 to 1500, stores the address of a data table at offset 26, then branches into shared code.
- `initialize_third_audio_entry`: Stores a long from a global variable at offset 20 of the structure pointed to by the frame pointer minus four, sets the word at offset 30 to 40 and the word at offset 24 to 1500, stores the address of a data table at offset 26, then branches into shared code.
- `initialize_alternate_audio_entry`: Stores a long from a global variable at offset 20 of the structure pointed to by the frame pointer minus four, sets the word at offset 30 to 10 and the word at offset 24 to 2500, stores the address of a different data table at offset 26, then branches into shared code.
- `play_audio_sample_sequence`: Reads a sequence of control bytes from a table indexed by a counter stored in the structure pointed to by frame pointer minus four, and for each byte writes audio sample address, length, period (looked up from a secondary table via update_position_from_table), and volume into chip audio registers at offsets computed from a channel number stored at offset sixteen of the structure.
- `iterate_linked_list_calling_handlers`: Checks a global flag; if nonzero, increments a global counter at a fixed address, then walks a circular linked list starting from the head pointer stored in a global variable.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
