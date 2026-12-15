# Game 5022 (Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05022). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (1808092 top-level bytes in 21 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 37 of 37 units identical (bytes and relocations), 19 raw-word lines |
| Functions named and described | pass, 68 of 68 named (0 author symbols), 68 of 68 described (17 by rule, 46 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1328 of 1333 (99.62%) |
| Recovered without load address (counted in proof 1, flagged) | 149952 bytes, 12 functions |
| Independent decoder cross-check (Ghidra against capstone) | 2447 of 2481 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 3493 |
| code | 8982 |
| data | 1648641 |
| padding | 1056 |
| unused | 145920 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf:bootblock | 1 | 6 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf boot-block load | 1 | 85 | 2 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf | 1 | 54 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf | 1 | 51 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf | 1 | 27 | 5 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf | 1 | 22 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf | 1 | 24 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf | 1 | 14 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf | 1 | 15 | 1 |
| logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf | 1 | 15 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 26 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 3 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 48 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 68 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 65 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 40 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 148 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 180 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 38 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 222 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 139 | 5 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 59 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 41 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 3 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 22 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 179 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 28 | 1 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf bytes 727552-727968 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf bytes 735232-735584 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 58 | 1 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1422-1435 (bytes 728064-735232) (code never loaded by a reference run, load address unknown) | 1 | 27 | 1 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1437-1465 (bytes 735744-750592) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1468-1498 (bytes 751616-767488) (code never loaded by a reference run, load address unknown) | 1 | 351 | 4 |
| Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1500-1621 (bytes 768000-830464) (code never loaded by a reference run, load address unknown) | 1 | 0 | 0 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf bytes 781632-781824 beside a logged load (code never loaded by a reference run, load address unknown) | 1 | 43 | 2 |
| Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf blocks 1527-1621 (bytes 781824-830464) (code never loaded by a reference run, load address unknown) | 1 | 342 | 4 |

## Cases handled

- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: custom-format (non-DOS) disk, 1619 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: custom-format (non-DOS) disk, 1612 non-empty blocks: matched against track-loaded segments
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: the boot block reads 4096 bytes from disk offset 1024 to an address (found statically); recovered as a unit
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 25 executed PCs whose RAM was overwritten before any snapshot match its bytes 751024-751232: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 45 executed PCs whose RAM was overwritten before any snapshot match its bytes 767600-767792: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 13 executed PCs whose RAM was overwritten before any snapshot match its bytes 727968-728064: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 18 executed PCs whose RAM was overwritten before any snapshot match its bytes 735584-735696: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 10 executed PCs whose RAM was overwritten before any snapshot match its bytes 735584-735680: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: 3 executed PCs whose RAM was overwritten before any snapshot match its bytes 781520-781584: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: 6 executed PCs whose RAM was overwritten before any snapshot match its bytes 781520-781600: recovered as a unit run at an address
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: 6 executed PCs whose RAM was overwritten before any snapshot match its bytes 781536-781632: recovered as a unit run at an address
- 1207 executed PCs ran code that was later overwritten: recovered from their logged first-execution bytes as 19 first-run image unit(s) in 1 version group(s); 1436 unexecuted gap bytes taken from the RAM snapshot; 0 not decodable
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf bytes 727552-727968 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 416 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf bytes 735232-735584 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 190 of 352 bytes decode)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: 8 logged loads cover 4704 bytes of the image
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf: blocks 11-1420 (bytes 5632-727552) outside the filesystem hold data, not code (opcode density 0.004, entropy 6.15)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1422-1435 (bytes 728064-735232) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 132 of 7168 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1437-1465 (bytes 735744-750592) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 14848 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1468-1498 (bytes 751616-767488) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 1246 of 15872 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1500-1621 (bytes 768000-830464) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 0 of 62464 bytes decode)
- Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf bytes 781632-781824 beside a logged load (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 174 of 192 bytes decode)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: 4 logged loads cover 112 bytes of the image
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 2-23 (bytes 1024-12288) outside the filesystem hold data, not code (opcode density 0.008, entropy 6.81)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 25-992 (bytes 12800-508416) outside the filesystem hold data, not code (opcode density 0.002, entropy 5.67)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 994-994 (bytes 508928-509440) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 997-997 (bytes 510464-510976) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 1000-1000 (bytes 512000-512512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.06)
- Running Man, The (1989)(Grandslam)[cr AFL][t +2 AFL]/Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf: blocks 1003-1525 (bytes 513536-781312) outside the filesystem hold data, not code (opcode density 0.001, entropy 5.31)
- Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf blocks 1527-1621 (bytes 781824-830464) (code never loaded by a reference run, load address unknown): never-loaded code-like bytes recovered position-independently (load address unknown, 1196 of 48640 bytes decode)
- 5 never-loaded region(s), 133536 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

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

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf

- `set_blitter_paths_and_control`: Reads two flag bytes from offsets 16 and 17 of the structure in a1 to select source pointers from tables pointed to by a2 and a3, computes BltApth, BltBpth, BltCpth, and BltDpth addresses by adding base registers a4 and a5, then writes these paths along with BLTCON0 and BLTSIZE to the custom chip registers.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf

- `process_sub_entries_with_bitmask`: Reads a word from the structure pointed to by the parameter at offset 8, shifts it left by three, and stores the result locally.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf

- `multiply_32_bit_values`: Computes the full 64-bit product of two 32-bit values using the cross terms of their 16-bit halves.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf

- `copy_interleaved_word_blocks`: Loops indefinitely, copying eleven 16-bit words from a source block of 24 bytes pointed to by a1 into a destination block of 48 bytes pointed to by a0.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf

- `copy_word_stride_block`: Loops copying 12-byte blocks from a source buffer in a1 to a destination buffer in a0, writing each block as six word-sized stores at consecutive offsets within the destination.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf

- `configure_blt_mode_registers`: Stores a2 into a global variable, then reads two words from a descriptor pointed to by a stack argument: shifts the word at offset 2 left by 6 bits and ORs it with the word at offset 0 shifted right by 1.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf

- `set_blt_paths_and_control`: Reads two words from a descriptor in a0 (shifting offset 2 left by 6 and ORing with offset 0 shifted right by 1), then writes zeros and constants to Blitter control registers at offsets 64-102 from chip memory base.

### logged disk load from Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf

- `configure_blt_copper_list`: Sets up the blitter for a single pass with first-word masking on both alpha and logic masks, zero modulo on source A and destination, then writes three consecutive sets of copper-list pointers (source address from offsets 8, 12, and 16 of the structure in a0, destination address from offsets 8, 12, and 16 of the structure in a2) along with the same word value from d1 as the BLTSIZE for each set.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `allocate_aligned_block`: Computes an aligned size by adding 15 to the first argument, shifting right by 3, and masking with 65534, then calls a memory allocation routine at address 51936 via jsr with that size and the second argument.
- `allocate_block_with_dimensions`: Computes an aligned size from the third argument by adding 15, shifting right by 3, and masking with 65534, then calls a memory allocation routine at address 51936 via jsr with that size and the fourth argument.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `invoke_exec_library_function_2`: Calls an Exec library function by loading its address from offset 4 on the stack into a0, saving registers d1 through d7 and a1 through a6 onto the stack, setting d1 to 3 as the operation code, and executing trap 0.
- `execute_trap_with_args`: Pushes a pointer to the stack, calls a trap, and returns with a value from the stack.
- `invoke_exec_library_function`: Loads the return address from offset 4 on the stack into a0, saves registers d1 through d7 and a1 through a6 onto the stack, sets d1 to 3 as an operation code, and executes a trap #0 to dispatch an Exec library call.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_jsr`: Short code fragment that calls another routine (4 times in a row).

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_move_jsr_ori`: Short code fragment that copies the memory at an offset from a0 to the stack, then calls another routine, then merges 0 into d0 (7 times in a row).
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `free_linked_node_tree_entries`: Loops over an array of pointers at offset 8 of the frame for a count given at offset 14.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `free_nested_sub_object_arrays`: Loops over an array of pointers for a count at offset 14 of the frame.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `clear_interrupt_and_copy_bitfield`: Clears bit 5 of the custom interrupt request register, then conditionally copies words from a source structure pointed to by a global pointer into several fixed memory locations based on bitmask flags in that global variable.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `look_up_table_entry_by_index`: Reads a word argument from the stack, sign-extends and doubles it to form an index into a global pointer table at 35296, then stores the fetched long value into a local variable.
- `frag_link_pea_move_jsr`: Short code fragment that creates a stack frame in a5, then pushes the address of a location in the code onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_blitter_idle_compute_size`: Polls bit 14 of the DMACONR register in a loop until the blitter is not busy, then subtracts a word value at offset 14 of the structure pointed to by the first argument from the third argument and returns the result combined with the upper halfword of the saved DMACONR value.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `wait_for_timer_thresholds`: Loops while a global counter is nonzero, checking whether it has reached two separate threshold values held in d5 and d6.
- `issue_three_blit_operations`: Uses a byte at global address 32966 as an index into a pointer table at 35288 to obtain a destination address, then makes three calls to another routine at 36354 with different source pointers from tables at 33912, 33892, and 33936 and distinct coordinate pairs.
- `advance_animation_frame_state`: Increments a frame counter and compares it against a table entry at offset 0 of the structure in a0; if they match, issues two blit operations using pointers from tables indexed by a global byte, stores a new destination address into a global variable, toggles bit 0 of another global byte, then conditionally calls another routine and increments a sub-counter.
- `wait_for_blitter`: Waits until the blitter has finished its current operation by polling the blitter-busy bit of DMACONR in a loop, then returns.
- `frag_movea_ori`: Short code fragment that copies the memory at an offset from a7 to a0, then merges 0 into d0 (4 times in a row).
- `queue_four_blit_commands`: Clears two words at offsets 66 and 102 of the structure in a1, writes 256 to offset 64, then copies four longs from offsets 8, 12, 16, and 20 of the structure in a0 into offset 84 of the structure in a1 while writing d1 into offset 88 each time.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `queue_blits_with_two_sources`: Saves a2 into a global variable at 33094, then computes a control word by shifting d0 left by 6 and OR-ing it with half of the word at offset 0 of a0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `process_level_object_sequence`: Reads a level index from a global variable, looks up the corresponding entry in a table at offset 35288, initializes display pointers and flags, then iterates through sequences of objects defined by coordinate tables (at offsets 33098, 33106, 33114) and object pointer arrays (at offset 33122), calling subroutines to place or update each object on screen while advancing a scroll counter at 33708.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_tiles_with_bitmask_fill`: Iterates up to two entries from a descriptor table, reading a signed control byte at each entry's data pointer.
- `copy_tiles_by_bitmask_select`: Takes a bitmask in the third parameter and iterates through descriptor entries, testing each bit of the mask against successive entries.
- `dispatch_bitwise_composition_mode`: Reads a mode byte at offset 16 of the argument structure, masks it to four bits, shifts left by two for a word-indexed lookup, and loads a jump-table address from a local table.
- `or_word_arrays_into_buffer`: Loops d1 times, each iteration loading a word from the pointer at offset 4 of a0, ORing it with a word from the pointer at offset 8 of a0, then ORing both results into a running value in d2 and storing d2 as a word to the buffer pointed to by a1.
- `configure_blt_transfer`: Configures Blitter control registers, sets source address and mask from a parameter structure, computes a combined width-height value from two words at the dereferenced pointer, waits for bit 6 of the DMA request register to clear, then returns that value.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `register_display_resources_batch`: Calls two different library routines repeatedly with pairs of immediate values and absolute memory addresses to register or configure fourteen display resources.
- `frag_link_pea_jsr`: Short code fragment that creates a stack frame in a5, then pushes the address of a fixed memory address onto the stack, then pushes the address of a location in the code onto the stack, then calls another routine.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_move_andi_beq_addq_jsr_rte`: Short code fragment that saves registers on the stack, then copies 8 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 2, then branches if the last result was zero, then adds 1 to a fixed memory address, then calls another routine, then restores saved registers from the stack, then returns from the exception.
- `advance_and_setup_next_layer`: Reads a global byte index, uses it to look up a pointer from a table of longwords at an absolute address, then calls a subroutine with that pointer.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_add_movem_rts`: Short code fragment that adds d2 to d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `compute_offset_from_index_table`: Reads a byte from offset 11 of the frame, masks it to three bits, shifts left by one, and uses that as an index into a word table at an absolute address.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `play_audio_sequence_from_table`: Loads a channel number from offset 16 of the argument structure, writes that channel's bit to DMACON at a fixed address to enable DMA, then loops through a delay counter up to 50.
- `set_audio_defaults_variant_one`: Stores a long from global address a fixed address into offset 20 of the structure pointed to by a5 minus 4, sets offset 30 to the word value 45 decimal, stores the address of a table at a fixed address into offset 26, and sets offset 24 to the word value 1500 decimal, then branches into the shared audio playback dispatch code.
- `set_audio_defaults_variant_two`: Stores a long from global address a fixed address into offset 20 of the structure pointed to by a5 minus 4, sets offset 30 to the word value 60 decimal, stores the address of a table at a fixed address into offset 26, and sets offset 24 to the word value 1500 decimal, then branches into the shared audio playback dispatch code.
- `set_audio_defaults_variant_three`: Stores a long from global address a fixed address into offset 20 of the structure pointed to by a5 minus 4, sets offset 30 to the word value 40 decimal, stores the address of a table at a fixed address into offset 26, and sets offset 24 to the word value 1500 decimal, then branches into the shared audio playback dispatch code.
- `set_audio_defaults_variant_four`: Stores a long from global address a fixed address into offset 20 of the structure pointed to by a5 minus 4, sets offset 30 to the word value 10 decimal, stores the address of a different table at a fixed address into offset 26, and sets offset 24 to the word value 2500 decimal, then branches into the shared audio playback dispatch code.
- `initialize_audio_channel_and_play`: Sets up fields at offsets 20, 24, 26, and 30 of the structure pointed to by a5 minus 4 with default values from global addresses and a table address, then enters a dispatch loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `iterate_and_call_linked_list`: Checks a global flag word and returns immediately if zero.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf bytes 735232-735584 beside a logged load (code never loaded by a reference run, load address unknown)

- `free_resource_chain_and_install_handlers`: Loops through an array of pointers starting at offset 8 of the frame, calling a deallocation routine on each non-null sub-pointer with its size doubled, then freeing the pointer itself with a size of 12 and clearing it.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1422-1435 (bytes 728064-735232) (code never loaded by a reference run, load address unknown)

- `open_system_libraries_dispatch`: Opens nine system libraries by negative index using a library-opening call, then performs an indirect jump through a function pointer loaded from a negative offset relative to a6.

### Running Man, The (1989)(Grandslam)(Disk 1 of 2)[cr AFL][t +2 AFL].adf blocks 1468-1498 (bytes 751616-767488) (code never loaded by a reference run, load address unknown)

- `initialize_launch_mask_bitmaps`: Allocates a launch mask bitmap of 320 by 200 pixels with depth 5, then iterates over four entries in a table to allocate and load sub-bitmaps for each, freeing them on failure.
- `frag_move_bsr_tst_rts`: Short code fragment that copies d1 to the stack, then calls another routine, then copies d1 to d0, then copies the top of the stack to d1, then tests d0, then returns.
- `divide_32bit_by_16bit`: Tests the upper word of d1; if nonzero it branches to another routine.
- `normalize_fixed_point_pair`: Loops up to 16 times, shifting the 32-bit pair in d0-d1 left and subtracting a saved copy of the original d1 from d1 whenever it exceeds that value, incrementing d0 on each subtraction.

### Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf bytes 781632-781824 beside a logged load (code never loaded by a reference run, load address unknown)

- `copy_pairs_and_open_library`: First copies three pairs of longwords from offsets 20 and 24 of two source structures into a destination structure at offsets 80, 84, and 88.
- `frag_lea_rts_link_movem_pea`: Short code fragment that loads the address of a fixed memory address into a4, then returns, then creates a stack frame in a5, then saves registers on the stack, then pushes the address of a fixed memory address onto the stack.

### Running Man, The (1989)(Grandslam)(Disk 2 of 2)[cr AFL][t +2 AFL].adf blocks 1527-1621 (bytes 781824-830464) (code never loaded by a reference run, load address unknown)

- `allocate_and_initialize_script_entry`: Allocates a memory block sized as a global word count times 6, initializes fields at offsets 4 and 10 to 1 and clears offset 2, writes the four-byte tag 'MANX' into a pointer computed from the allocation base minus the value at offset 4 plus 8, then looks up an associated resource by calling two subroutines on a field at offset 92 of a loaded structure.
- `parse_script_into_word_table`: Allocates a working buffer sized from a script header length plus an offset, copies the first token into it, appends a null-terminated string from a parameter, then scans the remainder splitting on whitespace and handling double-quoted segments (with doubled-quote escaping) to produce individual words.
- `safely_copy_string_with_limit`: Copies bytes from a source pointer to a destination buffer, enforcing a maximum length of 32767 bytes and ensuring null-termination if truncated.
- `invoke_callback_then_forward`: Saves d0 into d5, sets up a stack frame, and tests a global function pointer at an absolute address; if non-null it loads the pointer and calls through it.
