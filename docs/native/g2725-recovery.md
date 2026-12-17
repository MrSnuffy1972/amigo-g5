# Game 2725 (archon 2 - adept (1986)(electronic arts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02725). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (905776 top-level bytes in 3 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 6 of 6 units identical (bytes and relocations), 8 raw-word lines |
| Functions named and described | pass, 203 of 203 named (0 author symbols), 203 of 203 described (71 by rule, 93 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 104 of 104 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 10752 bytes, 144 functions |
| Independent decoder cross-check (Ghidra against capstone) | 3246 of 3248 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 1370 |
| code | 12710 |
| data | 414534 |
| padding | 490 |
| unused | 476672 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Archon 2 - Adept (1986)(Electronic Arts).adf:bootblock | 1 | 50 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 804 | 57 |
| Archon 2 - Adept (1986)(Electronic Arts).adf bytes 885760-887808 (code never loaded by a reference run) | 1 | 533 | 27 |
| Archon 2 - Adept (1986)(Electronic Arts).adf bytes 889856-890368 (code never loaded by a reference run) | 1 | 42 | 3 |
| Archon 2 - Adept (1986)(Electronic Arts).adf bytes 890880-891392 (code never loaded by a reference run) | 1 | 18 | 0 |
| Archon 2 - Adept (1986)(Electronic Arts).adf bytes 891904-899584 (code never loaded by a reference run) | 1 | 1801 | 114 |

## Cases handled

- runtime segment an address: 104 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: bytes 885760-887808 look like code no run loaded: recovered position-independently (load address unknown)
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: bytes 889856-890368 look like code no run loaded: recovered position-independently (load address unknown)
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: bytes 890880-891392 look like code no run loaded: recovered position-independently (load address unknown)
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: bytes 891904-899584 look like code no run loaded: recovered position-independently (load address unknown)
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: 4 logged loads cover 10752 bytes of the image
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: 6 track-loaded blocks found in recovered runtime segments and classified through them
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: blocks 22-447 (bytes 11264-229376) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.66)
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: blocks 881-881 (bytes 451072-451584) outside the filesystem hold data, not code (opcode density 0.000, entropy 1.07)
- archon 2 - adept (1986)(electronic arts)/Archon 2 - Adept (1986)(Electronic Arts).adf: blocks 884-893 (bytes 452608-457728) outside the filesystem hold data, not code (opcode density 0.000, entropy 4.21)
- 2 packed track region(s), 183808 bytes, recorded as PACKED DATA (UNVERIFIED): packer unknown, code recovered from the unpacked RAM image (Karl 5 Nov 2026)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Archon 2 - Adept (1986)(Electronic Arts).adf:bootblock

- `initialize_boot_block`: Sets up initial boot block parameters including memory allocation and status flags, then calls system routines for memory management and buffer handling.
- `frag_movem_move_dbra_rts`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `copy_and_refill_buffer`: Copies bytes from a source pointer to a destination pointer while decrementing a counter, and if the source pointer reaches the end pointer, it calls a routine to read 512 bytes into the buffer and updates the end pointer.
- `update_buffer_xor`: Performs XOR operation between a global variable and a parameter value when the global variable is non-zero, then returns immediately.
- `frag_addq_bra`: Short code fragment that adds 4 to a7, then jumps to another point in the code.
- `free_queue_and_node_entries`: Reads a long from the pointer in a global variable into a local slot, then calls a memory-free routine with size 512 and another global value, followed by a call with size 128 and another global.
- `process_buffered_data`: Calls another routine with a pointer from a structure, then calls another routine using a value from the stack that has been shifted left by two bits and the original pointer.
- `process_buffered_data_2`: Calls another routine with a pointer from a structure, then calls another routine using a value from the stack that has been shifted left by two bits and the original pointer.
- `frag_link_pea_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `update_table_pointers_and_xor`: Calls a buffer-update routine to get a count into a local variable, then enters a loop that repeatedly calls the buffer-update routine to find pointers.
- `process_data_with_loop`: Processes data through a loop that calls other routines and updates internal counters, continuing until a condition is met.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `process_data_recursive`: Processes data recursively by calling other routines and updating internal counters, continuing until a condition is met.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_link_jsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then calls another routine, then removes the stack frame held in a6, then returns.
- `process_buffer_loop`: Creates a stack frame, calls a routine with a parameter, shifts a value left by two bits, calls another routine with the shifted value, and repeats until a condition is met.
- `process_buffer_size_and_pointer`: Calls another routine using a pointer from a structure, then calls another routine using a value from the stack shifted left by two bits and the original pointer.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `execute_conditional_calls`: Creates a stack frame, calls a routine with a parameter, checks if a value is zero, and if not, calls routines in a loop with shifted parameters before calling another routine one final time.
- `frag_pea_move_bsr_addq_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `execute_fixed_calls`: Creates a stack frame, calls a routine with the constant eight, calls another routine using a value from the stack, and then calls a third routine using that same stack value shifted left by two bits.
- `allocate_and_initialize_buffer`: Creates a stack frame, calls a routine with a parameter, calculates a size, calls a routine to allocate memory, updates a global pointer with an even-aligned address, and then calls another routine to fill a portion of that memory.
- `empty_c_function_2`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `frag_link_tst_bgt_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the comparison was greater, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `manage_buffer_limit`: Checks if a memory offset exceeds a limit, and if so, copies fixed values to the stack before decrementing the offset and looping back.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then copies a fixed memory address to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `execute_function_pointer`: Writes a byte to a specific memory location, then executes a function pointer calculated from a parameter value, returning after execution.
- `frag_movem_move_sub_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies d3 to the stack, then subtracts a fixed memory address from d2, then copies d2 to the stack, then copies d1 to the stack, then calls another routine, then adds 12 to a7, then copies d0 to d1, then restores saved registers from the stack, then returns.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `initialize_counter`: Initializes a counter in a global variable to one and sets a specific bit in a structure's status byte at offset 34, then returns.
- `store_three_pointers`: Stores three different pointer values, derived from a base pointer at an offset in a structure, into three global variables.
- `initialize_and_compare`: Initializes a memory allocation using a specific identifier and offset, then calls another routine to perform operations on the allocated memory.
- `xor_memory_loop`: Processes data through a loop that XORs values from two memory locations, incrementing a counter until it reaches a limit specified in a global variable.
- `xor_loop_with_table_merge`: Calls a data-processing routine with a pointer from the frame, clears a local counter, then loops while the counter is less than a count stored at offset 20 of the frame.
- `xor_data_with_table`: Processes data through a loop that iterates up to 55 times, performing bit operations on memory locations and updating counters based on comparisons.
- `allocate_xor_and_process_buffer`: Allocates a buffer of 220 bytes by calling an external routine with type a fixed address and size 220, stores the pointer in a local variable, then calls a counter-initialization subroutine.
- `xor_arrays_then_process_data`: Clears a local counter to zero, then loops while it is less than a count at offset 12 of the frame.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies 220 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_moveq_move_asr_andi_unlk_rts`: Short code fragment that creates a stack frame in a6, then loads 16 into d0, then copies the memory at an offset from a6 to d1, then shifts d1 right by d0, then masks d1 with 255, then copies d1 to d0, then removes the stack frame held in a6, then returns.
- `process_data_loop`: Processes data through a loop that iterates up to 55 times, performing bit operations on memory locations and updating counters based on comparison results.
- `xor_transform_array_elements`: Loops with a counter from 10 to 14, computing an index as four times the counter, reading a long from one array at that offset, calling a transformation subroutine, and XORing the result into another array element.
- `xor_extracted_bytes_into_array`: Initializes a counter to 32 and loops while it is less than 48.
- `xor_scaled_extracted_bytes`: Calls a byte extraction helper on a 32-bit value read from a structure pointed to by a frame slot, XORs the result into a longword at offset 120 of another structure, then extracts a second value, shifts it right by 4 bits, and XORs it into the longword at offset 124.
- `fall_through_entry`: Entry point part-way through straight-line code: runs three instructions (asl.l, ori.b, ori.b) and then falls through into the code that follows, with no return of its own.
- `merge_and_update_tables`: Adds a longword from one table to another, updates the two table pointers by adjusting them based on a boundary check, and returns the longword at the updated first pointer.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_initialize_struct_node`: Allocates memory by calling an external routine with type a fixed address and size 44, storing the original d0 as the size argument.
- `allocate_and_initialize_node`: Calls an allocation routine with a size from the frame and a type of 26, then copies a pointer from a global structure into the new node.
- `frag_moveq_move_unlk_rts_3`: Short code fragment that loads 1 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_node_and_chip_buffer`: Allocates 44 bytes of chip memory via a memory-allocation call with flags 65538, then allocates 2048 bytes of chip memory for the data buffer.
- `frag_moveq_move_unlk_rts`: Short code fragment that loads 5 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `initialize_data_structure`: Clears a 32-bit value at a location pointed to by a value on the stack and writes the constant a fixed address to an offset of 40 from that same location.
- `free_node_buffer_and_self`: Calls a memory-free routine to release 2048 bytes at the buffer pointer stored at offset 28 of the structure pointed to by the frame slot at offset 8, then calls the same routine to free 44 bytes of the structure itself.
- `free_node_buffer_and_self_2`: Calls a memory-free routine to release 2048 bytes at the buffer pointer stored at offset 28 of the structure pointed to by the frame slot at offset 8, then calls the same routine to free 44 bytes of the structure itself.
- `frag_moveq_move_unlk_rts_2`: Short code fragment that loads 5 into d0, then copies d0 to a fixed memory address, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `copy_and_process_data`: Copies data from one buffer to another while updating counters and handles boundary conditions, returning the total bytes processed.

### Archon 2 - Adept (1986)(Electronic Arts).adf bytes 885760-887808 (code never loaded by a reference run)

- `setup_executive_base`: Initializes global variables with execution base values and enters an infinite loop calling other routines until terminated.
- `frag_movem_move_dbra_rts_2`: Short code fragment that saves registers on the stack, then copies 2048 to d0, then copies 256 to d1, then copies the memory at an offset from a7 to a fixed memory address, then loops back while counting down d1, then loops back while counting down d0, then restores saved registers from the stack, then returns.
- `load_and_decrypt_data_block`: Allocates two memory buffers (56 bytes and 512 bytes), loads data into them via file operations, then parses a header structure containing pointers, a count shifted left by 9, and an entry count.
- `free_resources_and_load_data`: Frees two pointers from frame offsets -22 and -18 via an external call, then allocates with type 2 and stores the result.
- `free_memory_call_function_free_again`: Calls a memory-free routine with two pointers from frame locals at offsets -74 and -94, then calls another routine with argument 2.
- `scan_for_sentinel_value`: Advances a pointer by 2 bytes in a loop, comparing each word against the long constant an address until a match is found, then returns the address four bytes past that match in d0.
- `traverse_indexed_entry_table`: Uses a parameter shifted left by 2 as an index into a table, reads a long from each entry, and calls a library routine with the preceding element's data; repeats until the fetched value is zero.
- `set_bit_and_initialize_struct`: Sets bit d0 in the byte at address a0 plus d0, sets d5 to 112, calls a library routine with two zero arguments, then stores the result at offset 14 of the structure pointed to by the frame parameter and writes the word value 56 at offset 18.
- `delete_std_io`: Deletes the message port stored in the structure and frees the 56-byte block holding the structure.
- `read_secs`: Sets the request's address field to the given value with its lowest bit cleared, sets the command word to 2, stores the sector number shifted left by 9 bits as the offset and the count shifted left by 9 bits as the length, clears a flag byte, and runs the request synchronously.
- `write_secs`: Sets the request's address field to the given value with its lowest bit cleared, sets the command word to 3, stores the sector number shifted left by 9 bits as the offset and the count shifted left by 9 bits as the length, clears a flag byte, and runs the request synchronously.
- `initialize_entry_and_allocate`: Stores an even-masked pointer at offset 40, the constant 11 at offset 28, two parameters shifted left by 9 at offsets 44 and 36 of a structure, clears the byte at offset 30, then calls a library routine with parameter 11; returns 1 if the result is nonzero.
- `frag_move_moveq_jsr_tst_beq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then loads 11 into d1, then calls another routine, then tests d1, then branches if the last result was zero, then loads 2 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_jsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `update_td`: Zeroes the address, offset and length fields of the request passed in, sets the command word to 4, clears a flag byte, and runs the request synchronously.
- `motor_off`: Clears the address, offset and length fields of the request, sets its command to 9, and runs it synchronously.
- `disk_status`: Clears the address, offset and length fields of the request, sets its command from the second argument, runs it synchronously and returns the request's result field.
- `fetch_and_increment`: Fetches a value from a table using an index, increments it, and returns the shifted result or zero if the table entry is empty.
- `lookup_global_table_entry`: Computes an index from the frame parameter shifted left by 2, adds it to a global base address in a0, and if the long at that address is nonzero, loads it, increments by 1, shifts left by 2 again, and returns the result in d0.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `manage_memory_structure`: Handles memory allocation and structure management by checking table entries, calling library routines for memory allocation, and updating structure pointers with calculated values.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_block_and_initialise`: A 47-instruction routine that calls the memory allocation function and two unnamed routines.
- `copy_and_process`: Copies data between memory locations while updating pointers, performs conditional operations based on comparison results, and handles error cases by returning early.
- `copy_data_in_chunks_loop`: Calls a copy routine with a buffer pointer, a size of 512, and a source parameter from the frame, advancing a global offset by the returned amount each iteration; loops until the offset matches the end address, then returns the difference between a frame value and d7.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `xor_buffered_data`: Calls a routine to prepare a stack frame, then if a global variable is non-zero, calls another routine and performs a bitwise XOR between its return value and the longword at the pointer stored in a6 plus 12 or 8 or 4 or 0 or whatever offset is appropriate, then returns.

### Archon 2 - Adept (1986)(Electronic Arts).adf bytes 889856-890368 (code never loaded by a reference run)

- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies d3 to the stack, then copies d2 to the stack, then copies d1 to the stack, then calls another routine, then adds 12 to a7, then copies d0 to d1, then restores saved registers from the stack, then returns.
- `call_single_library_function`: Calls one library routine at address 1FD82 and returns immediately after.

### Archon 2 - Adept (1986)(Electronic Arts).adf bytes 891904-899584 (code never loaded by a reference run)

- `copy_and_update_pointer`: Copies data from one location to another, updates a pointer, and returns a value based on the operation performed.
- `mfill_buf`: Computes a sector number from the file position shifted right by nine bits plus a base value, reads four sectors into the 2048-byte buffer with a read call, then sets the read pointer to the buffer start plus the position's low nine bits and sets the buffer end 2048 bytes past the start.
- `manage_memory_blocks`: Handles memory block allocation and updates pointers for data processing, returning a value from a system call after updating internal state.
- `initialize_global_data`: Checks a global variable, and if it's zero, returns immediately.
- `toupper`: Walks a null-terminated string at the pointer argument, replacing each byte in the range 97 to 122 with its value minus 32 in place, and stops at the terminating zero byte.
- `compare_string_segments`: Compares character segments from two memory locations, returning -1 if first is less, 0 if equal, or 1 if first is greater.
- `strcopy`: Copies a null-terminated string from a source to a destination and returns the number of bytes copied.
- `frag_link_movea_move_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then removes the stack frame held in a6, then returns.
- `compute_checksum`: Computes a checksum value by processing data through a loop that XORs word values and updates a counter until completion or early termination.
- `process_checksum_list`: Calls two different routines to process a list, performs a bitwise XOR between a word at a pointer and d6, and loops back to an unable instruction based on a counter in d7.
- `validate_and_process`: Validates a memory structure against specific identifiers, copies data between locations using string operations, and performs conditional processing based on comparison results.
- `copy_bytes_and_dispatch_command`: Copies 102 bytes from the address stored at offset 4 of the structure pointed to by frame offset 8 into a local buffer starting at offset -142.
- `dispatch_via_indexed_jump_table`: Calls a library routine with the address of a local buffer, stores the result, then uses a counter starting at 24 that decrements to negative as an index into a table; compares d0 against a long in that table and branches or jumps through a second table entry on mismatch.
- `frag_tst_bpl_move_cmpi_beq_movem_unlk_r`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies the memory at an offset from a6 to d0, then compares d0 with an address, then branches if the last result was zero, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `copy_word_array_from_frame`: Calls a library routine, reads a byte at offset -125 from the frame as a count into a global variable, then loops copying words from offset -104 in the frame to a global table indexed by twice the counter until the counter reaches the count.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_movea_move_cmpi_beq_moveq_unl`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to the memory at an offset from a6, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `parse_header_data`: Parses header data from a memory structure, updates flags in the structure, and performs conditional processing based on comparison results with specific identifiers.
- `read_and_dispatch_file_chunk_2`: Reads a four-byte tag into a local buffer, then dispatches on it: for the 'CAMP' tag it sets byte 17 of the structure to 32 and calls another routine with the buffer, a pointer at offset 38 of that structure, and the byte-17 address; for the 'BMHD' tag it sets byte 16 to 1 and copies 20 bytes from the buffer into the structure at offset 18 via another routine.
- `read_and_dispatch_file_chunk`: Sets byte at offset 17 of a structure pointed to by a global variable to decimal 32, then calls a library routine with two pointers derived from that structure and a local buffer.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `copy_string_and_call`: Copies a string of 101 bytes between memory locations using a loop, then calls another routine with the copied data and returns immediately.
- `initialize_dma_and_process`: Initializes DMA registers and processes data structures by copying memory locations, calling library routines for validation, and setting up various flags and status values.
- `initialize_dma_audio_system`: Allocates memory for a descriptor table, enables DMA channels by writing to the custom DMA control register, allocates two audio channels of 300 bytes each, initializes DMA playback from a global buffer, then configures audio hardware parameters including volume and period tables.
- `reset_dma_and_release_audio`: Writes decimal 32768 to the DMACON register, then if a global counter exceeds decimal 200 sets up audio hardware parameters and calls several library routines to release audio resources.
- `reset_dma_and_release_resources`: Writes 256 to the DMACON register to enable DMA channels, calls a library routine with a global pointer, then if another global is nonzero calls four more library routines in sequence with various global data before returning.
- `initialize_structure`: Initializes a structure with default values at multiple offsets, performs conditional operations based on comparison results, and returns early if conditions are not met.
- `allocate_and_store_result`: Calls an allocation routine twice with different parameters using the structure pointer in d7, stores the second result at offset 16 of the structure in a5, and returns error code -3 if that result is negative.
- `seek_file_position`: Calls a routine, compares a value at offset 16 of a structure in a5 to 8, and if it is smaller, stores negative four in a local variable before returning it.
- `compare_and_update`: Compares values between two structures, performs arithmetic operations, updates flags in a destination structure, and returns with specific error codes based on comparison results.
- `update_position_data`: Reads a value from a structure's memory location, performs arithmetic operations on it, and stores the result back to another location in the same structure.
- `process_counter_loop`: Initializes a counter variable to zero, checks if another value is less than or equal to zero, and if not, calls a library routine with specific parameters before incrementing the counter.
- `frag_move_movea_add_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at an offset from a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `validate_and_update_structure`: Validates structure data against specific identifiers, performs arithmetic operations on memory locations, and updates flags in a destination structure based on comparison results.
- `initialize_fields_and_check_difference`: Stores -9 at offset 20 and zeros at offsets 28 and 32 of the structure in a5, computes the difference between values at offsets 16 and 12 into a local variable, and if that difference is zero clears offset 24 and sets offset 20 to -1 before branching to another routine.
- `frag_move_cmpi_bge_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with 8, then branches if the comparison was greater or equal, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `read_header_and_validate_tag`: Calls a library routine to read 8 bytes from a file handle stored at offset 8 of the structure in a5 into the buffer at offset 20.
- `frag_moveq_move_movem_unlk_rts`: Short code fragment that loads 247 into d0, then copies d0 to the memory at an offset from a5, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `validate_tag_and_set_error`: Tests the value at the address in a5, then compares the longword at offset 20 of that structure against three four-character constants (CAT , LIST, FORM), and if none match stores error code -4 at offset 20 before returning.
- `frag_addq_subq_tst_bgt_moveq_move_bra`: Short code fragment that adds 8 to the memory at an offset from a5, then subtracts 8 from the memory at an offset from a6, then tests the memory at an offset from a5, then branches if the comparison was greater, then loads 247 into d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `clamp_value_to_remaining_count`: Tests the value at offset 24 of the structure in a5 for negativity, then compares it against the remaining count stored at offset -12 from a6, and if the field is larger replaces it with that count before storing error code -9 at offset 20.
- `frag_move_moveq_subi_bmi_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a5 to d0, then loads 32 into d1, then subtracts 8 from d1, then branches if the last result was negative, then compares d0 with a location in the code, then branches if the last result was not zero, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_movem_moveq_tst_bpl_bra`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then loads 0 into d7, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 250 into d7, then jumps to another point in the code.
- `frag_movea_move_sub_cmp_ble_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a0 from d0, then copies the memory at an offset from a6 to d1, then compares d1 with d0, then branches if the comparison was less or equal, then loads 248 into d7, then jumps to another point in the code.
- `write_data_through_nested_pointer`: Checks that the value at offset 16 of the structure in a6 is positive, then pushes parameters from offsets 16 and 12 and a pointer loaded from offset 8 of a nested structure onto the stack and calls a write routine, setting d7 to -3 if the result is -1.
- `frag_moveq_bra`: Short code fragment that loads 247 into d7, then jumps to another point in the code.
- `frag_move_movea_add_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at an offset from a0 (2 times in a row), then copies d7 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `initialize_and_process_structure`: Initializes a structure with default values at multiple offsets, performs conditional operations based on comparison results, and returns early if certain conditions are met.
- `initialize_and_dispatch_chunk`: Calls a routine to initialize a local structure from the parameter at offset 8, then if successful reads a four-character tag and dispatches through a function pointer table: offset 12 for 'CAT ', offset 0 for 'LIST', or offset 8 for 'FORM'. Each handler is called with the local buffer as its argument.
- `frag_movea_pea_jsr_addq_move_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at a1 to a0, then pushes the address of the memory at an offset from a6 onto the stack, then calls the routine whose address is in a0, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `execute_and_update_result`: Loads addresses from nested structures pointed to by a6, calls a function through a pointer with a stack parameter at offset -40 from a6, stores the result in a local variable, then calls another routine with the same stack parameter and overwrites the stored value with -4 if it was positive before returning.
- `compare_and_update_flags`: Compares values between two structures, performs arithmetic operations, updates flags in a destination structure, and returns with specific values based on the comparison results.
- `frag_movea_cmpi_bne_clr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was not zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `validate_and_dispatch_chunk_type`: Stores the longword at offset 12 of a6 into offset -20, pushes a pointer to offset -24 on the stack and calls another routine that returns a four-character identifier in d0.
- `process_chunk_with_prop_check`: Checks whether the longword at offset -16 from a6 equals 'PROP' and clears a word at offset -42 if not.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `process_structure_data`: Processes structure data by validating and updating flags, performing arithmetic operations on memory locations, and handling conditional updates based on comparison results.
- `get_fchunk_hdr`: Calls the chunk-header reader on its argument and, when the returned longword equals the constant a fixed address, stores the value negative 9 into offset 20 of the structure and returns that value.
- `dispatch_on_result_code`: Calls a validation routine with a pointer from offset 8 of the structure in a6, stores the result in d7, then loops backward from 32 in steps of 8 comparing the result against a table of codes and jumps through a corresponding dispatch table when a match is found.
- `store_d7_to_structure`: Stores the value of d7 into a field at offset 20 of a structure pointed to by a6.
- `dispatch_result_via_jump_table`: Calls a validation routine with the pointer at offset 8 of the frame, stores the returned code in d7, then iterates backward from 32 to 0 in steps of 8 comparing against a table and performs an indirect jump through a parallel dispatch table on a match.
- `function_epilogue_14`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `read_bcd_digit_triples_from_file`: Reads the total count from offset 24 of a structure pointed to by parameter 8, clamps it against the current byte value at the pointer in parameter 16 (offset 0), and stores the clamped count back.
- `pack_bcd_bytes_into_word`: Reads three bytes from offsets -11, -10, and -9 relative to a6, extracts the upper nibble of each using right-shift by 4, combines them into a single 16-bit value shifted left by 8, 4, and 0 bits respectively, and stores the result as a word through the pointer at offset 12 of a6.
- `function_epilogue_15`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `copy_unit_list_and_run_combat_2`: Validates frame parameters, clamps a local counter against a 16-bit value at offset 2 of the structure pointed to by frame pointer plus 12, copies up to that many unit pointers into a local array zeroing remaining slots, then iterates over units calling combat and memory-copy subroutines.
- `copy_unit_list_and_run_combat`: Clamps a local counter against a 16-bit value at offset 2 of the structure pointed to by a frame pointer plus 12, then copies up to that many 32-bit entries from offset 8 of the same structure into a local array at negative offsets from a6, zero-filling remaining slots up to 17.
- `frag_cmpi_bge_move_asl_clr_addq_bra`: Short code fragment that compares d6 with 17, then branches if the comparison was greater or equal, then copies d6 to d0, then copies d6 to d1, then shifts d1 left by 2, then clears an indexed entry from a6, then adds 1 to d6, then jumps to another point in the code.
- `store_byte_into_indexed_table`: Reads a pointer from offset 20 of the structure in a6 and loads a byte from offset 9 of that pointed-to object, decrements it by one, and branches if the result is nonzero.
- `write_chunks_to_stream`: Advances a chunk index and a write pointer within a buffer, then loops over a count of iterations writing chunks via an external routine; in one branch it copies data between buffer regions before calling a secondary handler, returning the result code from the write call or zero on success.
- `frag_move_movea_add_bra`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at a0, then jumps to another point in the code.
- `copy_buffer_and_process_chunks`: Computes the remaining space between two frame offsets, calls a copy routine to transfer data from one pointer into a buffer at another offset, then clamps the chunk size against a secondary limit read from a structure pointed to by frame offset 8.
- `copy_and_call_processor`: Copies a long from offset 24 of the frame to offset -40, pushes three values from frame offsets -10, -14, and -52 along with the address at -40 onto the stack, then calls an external routine.
- `frag_addq_bra_2`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `frag_subq_bra`: Short code fragment that subtracts 1 from d5, then jumps to another point in the code.
- `function_epilogue_16`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_444`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `call_library_vector_450`: Library stub: loads a library base from a global variable and calls the library function at offset minus 450 of that base, returning its result to the caller.
- `call_library_vector_456`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `allocate_node_and_store_parameters`: Calls an allocation routine with a fixed size of 65537 bytes and type identifier 34, then stores the first parameter at offset 10 of the returned node and the second parameter as a byte at offset 9.
- `allocate_node_and_initialize_fields`: Calls an allocation routine with a fixed size of 65537 bytes and a type identifier of 34, then stores d4 at offset 10, d3b as a byte at offset 9, constant 4 at offset 8, clears the byte at offset 14, and stores d5b as a byte at offset 15 of the returned node.
- `initialize_node_fields_and_allocate`: Stores d4 at offset 10, d3 as a byte at offset 9, constant 4 at offset 8, clears byte at offset 14, and stores d5 as a byte at offset 15 of the structure in a2.
- `frag_pea_jsr_addq_move_movem_rts`: Short code fragment that pushes the address of the memory at an offset from a2 onto the stack, then calls another routine, then adds 4 to a7, then copies a2 to d0, then restores saved registers from the stack, then returns.
- `delete_port`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `call_library_vector_192`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_360_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_540`: Library stub: loads a library base from a global variable and calls the library function at offset minus 540 of that base, returning its result to the caller.
- `call_library_vector_564`: Library stub: loads a library base from a global variable and calls the library function at offset minus 564 of that base, returning its result to the caller.
- `copy_block_backward_bytes`: Retrieves two pointers from stack offsets 4 and 8 and a count from offset 12.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `divide_unsigned_32bit_values`: Computes the unsigned 32-bit quotient and remainder of d0 divided by d1 using repeated shift-and-subtract over 32 iterations.
- `frag_clr_movem_rts`: Short code fragment that clears d1, then clears d0, then restores saved registers from the stack, then returns.
- `multiply_signed_32bit_values_2`: Saves registers d1-d4, computes the sign of the product by XORing d0 and d1 into d4, negates d0 if negative, then checks whether d1 is zero.
- `multiply_signed_32bit_values`: Calculates the product of two 32-bit values while handling sign bits and returns the result in two registers.
