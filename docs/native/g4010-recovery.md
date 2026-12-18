# Game 4010 (ingrid's back! (1988)(level 9 computing)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04010). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 49 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 565 of 565 named (15 author symbols), 565 of 565 described (282 by rule, 175 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1882 of 1882 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10152 of 10160 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 710649 |
| code | 35700 |
| data | 94467 |
| padding | 8160 |
| unused | 52224 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Ingrid's Back! (1988)(Level 9 Computing).adf:more | 71 | 2097 | 110 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 1498 | 84 |
| Ingrid's Back! (1988)(Level 9 Computing).adf:picproc | 11 | 918 | 31 |
| Ingrid's Back! (1988)(Level 9 Computing).adf:Menu | 8 | 903 | 38 |
| Ingrid's Back! (1988)(Level 9 Computing).adf:game1 | 32 | 4033 | 298 |
| Ingrid's Back! (1988)(Level 9 Computing).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |

## Cases handled

- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Ingrid's Back! (1988)(Level 9 Computing).adf:more

- `initialize_process`: Initializes process data by setting up task pointers and memory structures, then performs conditional operations based on task state before returning.
- `process_message_blocks`: Processes linked list nodes by calling library routines and handling message structures, then performs cleanup operations including disabling interrupts and replying to messages before returning.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_jsr_move_beq_rts`: Short code fragment that loads the address of a fixed memory address into a1, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_FindTask`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `_SetSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `split_arguments_and_open_streams`: Splits the argument string in place into up to 32 words, storing a pointer to each word and clearing the separators, then opens the input and output handles through DOS calls and records them.
- `allocate_and_init_block`: Allocates a block sized to the input plus a constant, stores that size inside the block, passes the global block and the block address to another routine, and returns the block address plus a constant offset.
- `frag_link_move_bsr_addq_tst_beq_unlk_rt`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_movea_move_unlk_rts`: Short code fragment that copies an address to a0, then copies a0 to d0, then removes the stack frame held in a6, then returns.
- `frag_bsr_moveq_move_rts`: Short code fragment that calls another routine, then loads 0 into d0, then copies d0 to a fixed memory address (7 times in a row), then returns.
- `free_linked_memory_blocks`: Walks a singly linked list whose head is held in a global, freeing each node with the size stored at its offset and following the next pointer until the list ends.
- `append_node_to_list`: Appends a node to a list whose head and tail pointers are held in the first structure: the node's next pointer is cleared, the previous tail is linked to it, and it becomes the tail, and also the head when the list was empty.
- `frag_link_movea_tst_bne_move_bra`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies the memory at an offset from a6 to a1, then copies the memory at an offset from a0 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_structure_data`: Copies data between memory locations using pointers loaded from specific offsets of a6, then performs a conditional branch based on a test result.
- `frag_movea_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then copies the memory at a1 to the memory at a0, then removes the stack frame held in a6, then returns.
- `_Open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `_Close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `_Read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `_Write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `_Input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `_Output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `_Seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `_DeleteFile`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `_Rename`: Library stub: loads its arguments and the dos library base, calls Rename and returns its result to the caller.
- `_CurrentDir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `_IoErr`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `implement_more_utility`: Implements a command-line style pager that reads a file and displays its contents line by line.
- `visit_global_table_indices`: Loops twenty times calling one routine to get an index and passing the global table address offset by that index to a second routine.
- `count_string_bytes`: Scans forward from a pointer byte by byte until it reaches a zero byte, counting the bytes examined, and returns that count as the length of the string.
- `copy_string_until_terminator`: Copies bytes from the source string into the destination, including the terminating zero byte, and returns the destination pointer.
- `copy_string_with_limit`: Copies characters from one memory location to another up to a specified count, stops early if a null byte is encountered, and terminates the destination string.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_with_count`: Copies bytes from a source pointer to a destination buffer while decrementing a counter, stops when encountering a null byte, and ensures the destination is null-terminated.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `multiply_signed_integers`: Performs multiplication of two signed 16-bit integers using unsigned multiplication and sign handling to produce a 32-bit result in the return register.
- `validate_buffer_offset`: Validates a memory offset against a fixed value of 480 and branches if the comparison result is not less than or equal, otherwise continues execution with the validated offset.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `process_file_operation_3`: Handles file operations by checking flags, calling a routine to process files, updating file operation modes, and setting appropriate flags based on the operation type.
- `process_file_operation_2`: Reads a file operation mode from memory, updates file flags based on the mode and a condition flag, then calls a routine to process the file operation and modifies global variables accordingly.
- `update_file_flags`: Updates file operation flags based on input parameters, calls a library routine to process file operations, and modifies global variables based on the operation results.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `validate_file_operation`: Validates file operation parameters by performing bitwise OR operations, then calls a library routine to process file operations and updates global state variables.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `update_file_flags_2`: Updates file operation flags in a global variable based on the result of a file operation and sets a counter in the structure.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `update_status_flag`: Sets a bit in a global variable and updates a structure's fields based on a buffer's contents, then returns a pointer to that structure.
- `initialize_stream_record`: Clears a record's count field, sets its buffer fields and state byte, then returns the record pointer after initializing various fields to zero or specific values.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `process_file_operation`: Updates a global variable with file operation flags and handles file opening, setting error codes when operations fail or succeed.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `update_file_operation`: Updates file operation bits based on input parameters and performs file opening operations, storing results in a structure pointed to by a6 minus 12 bytes.
- `set_file_operation_bits`: Sets specific bits in a global variable based on input parameters and file operation codes, then performs file opening operations and updates error handling variables accordingly.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `check_and_delete_file`: Tests a bit in a global variable, conditionally calls a file deletion routine, and returns early if certain conditions are met.
- `open_file_and_store_handle`: Opens a file using a filename from the stack, stores the resulting handle in a buffer, and sets error codes if the operation fails or returns an invalid handle.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_from_opened_file`: Reads data from an opened file handle into a buffer, updates error codes on failure, and returns the number of bytes read or -1 if the operation fails.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_and_set_error`: Deletes a file specified by a filename parameter, sets error codes if the operation fails, and returns zero on success or -1 on failure.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_and_set_error`: Renames a file from one name to another, sets error codes if the operation fails, and returns zero on success or -1 on failure.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `handle_signal_dispatch`: Calls a signal handling routine, checks a global variable, and returns a byte value from that variable after clearing it, otherwise continues with normal execution flow.
- `frag_moveq_move_pea_jsr_lea_unlk_rts`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_beq_move_clr_andi_unlk_rt`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then clears a fixed memory address, then copies d0 to the memory at an offset from a6, then masks d0 with 255, then removes the stack frame held in a6, then returns.
- `frag_bsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a6, then returns.
- `write_byte_to_default_file`: Writes its byte argument to the file handle, opening the default file first if the handle is unset, and returns the byte.
- `frag_link_tst_beq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `read_file_into_buffer`: Calls the signal check, opens the file handle if its global variable is zero, reads up to 255 bytes into the buffer passed in the argument, treats a negative result as zero, writes a zero byte at the end of the data read, and returns the buffer pointer.
- `write_string_to_file`: Calls the signal check, opens the file handle if its global variable is zero, computes the length of the string passed as the argument, and writes that many bytes from it to the file handle.
- `frag_link_move_jsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_movea_move_andi_tst_beq_moveq`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then masks d0 with 48, then tests d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `allocate_and_read_stream_buffer`: Allocates a stream buffer if conditions are met, reads data into the buffer, updates various flags and counters based on the read operation result, and returns the byte value from the buffer.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `modify_and_read_buffer`: Modifies flags in a structure, performs file operations based on those flags, and reads from a buffer while updating counters.
- `decrement_and_read_buffer`: Decrements a counter in a structure, increments another pointer, reads a byte from the incremented location, and returns that byte value to the caller.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `write_byte_with_retry`: Writes a byte from its first argument into a buffer tracked by a state byte and a count field, updating the buffer position and counter.
- `allocate_stream_buffer`: Returns minus one when the stream is already flagged.
- `frag_link_move_asl_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies a fixed memory address to d0, then shifts d0 left by 3, then removes the stack frame held in a6, then returns.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `find_node_by_distance`: Walks a linked list of nodes from a global head, moving by the requested distance and updating a global counter.
- `frag_link_move_bsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then copies d0 to the memory at an offset from a6, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `insert_or_update_list_node`: Inserts a node into a list anchored by a global variable at a position derived from a global counter, or updates an existing node.
- `check_signal_and_dispatch`: Calls another routine and, if the result masked with 12288 is non-zero, checks a global variable and calls another routine with either 67 or 68, then calls another routine with 10, and finally loops from 0 up to a global count to call another routine with each index.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.

### Port-Handler

- `validate_hunk_type`: Compares loaded hunk values with AmigaDOS executable and relocation codes, then initializes various data structure offsets based on the comparison results.

### Disk-Validator

- `initialize_validator`: Sets up validation parameters including string positions and counters based on global state, then performs a series of operations involving bit manipulation and conditional execution before returning.

### Ram-Handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `initialize_object_state`: Initializes object state values in a table using a shifted index, clears multiple entries in the table, and sets specific state values based on conditional checks.
- `update_object_state_10`: Reads an object state value from a table using a shifted index, performs conditional jumps based on the state, and updates global variables.
- `update_object_states`: Reads object state values from a table using a shifted index, performs conditional jumps based on the state, and updates global variables.
- `update_object_state`: Reads an object state value from a structure, uses it as an index to determine actions, and updates related data in global variables based on the state.
- `load_sprite_data`: Loads sprite-related data from a table using an index from a global variable, then updates multiple fields in a structure based on the loaded values.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `update_object_state_2`: Reads an object's state from a table using a shifted index, updates global variables based on the state value, and performs conditional jumps or calls to another routine depending on the state.
- `update_object_state_3`: Reads an object's state from a table using a shifted index, updates global variables based on the state value, and performs conditional subroutine calls depending on the state.
- `load_and_process_data`: Reads a value from a structure, uses it as an index to access a table, processes the result based on its value, and performs several operations including updating global variables and calling a handler routine.
- `update_object_state_4`: Reads a value from a table using a shifted index, updates a global variable with the result, and performs conditional jumps based on the value read.
- `update_object_state_5`: Reads an object state value from a structure, uses it as an index to determine actions, updates global variables based on the state, and performs conditional subroutine calls.
- `load_object_data`: Loads object-related data from a table using an index from a structure, then performs conditional operations based on the loaded value before jumping to another routine.
- `update_object_state_6`: Reads a value from a structure, uses it as an index to access a table, updates multiple fields in the structure based on the table entry, and performs conditional calls to another routine depending on the value read.
- `update_object_state_7`: Reads an object's state from a table using a calculated index, updates global variables based on the state value, and performs conditional jumps or calls to another routine depending on the state.
- `load_object_data_2`: Loads object data from a table using an index from a structure, then performs conditional operations based on the loaded value before jumping to another routine.
- `load_object_data_3`: Loads object-specific data from a table using an index from a structure, then performs conditional operations based on the loaded value before jumping to another routine.
- `update_object_state_8`: Reads an object state value from a structure, uses it as an index to determine actions, and updates related fields in the structure based on the state value.
- `load_and_store_value`: Loads a value from memory using indexed addressing, processes it through a routine, stores the result, and branches based on its value.
- `load_and_process_data_2`: Loads data from memory locations using offsets and a pointer from a4, then processes the loaded value through a global routine based on its value, storing results back to memory.
- `load_and_process`: Loads a value from a table using a shifted index from a structure, processes it based on its value, and updates global variables accordingly before branching to another routine.
- `initialize_game_state`: Initializes game state variables and sets up pointers for rendering operations, then branches to a rendering routine.
- `update_object_state_9`: Reads an object state value from a structure, uses it as an index to determine actions, updates global variables based on the state, and performs conditional subroutine calls.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `process_object_states`: Reads object state values from a table using a shifted index, performs conditional jumps based on the state, and updates global variables accordingly.
- `check_object_state`: Reads an object state value and uses it to determine which actions to perform, updating global variables based on the state.
- `handle_object_state_2`: Processes an object state value loaded from a structure, updating multiple fields based on conditional table lookups, and performs specific actions depending on the state value.
- `handle_object_state`: Processes object state values loaded from a structure, updating multiple fields based on conditional table lookups, and performs specific actions depending on the state value.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `load_and_update_position`: Loads a constant value into a register, calls a routine with specific parameters, stores the result in memory, and if the result is non-zero, jumps to another location.
- `update_position`: Loads data from memory locations relative to a1 and a2, performs arithmetic operations on the values, and updates memory locations with computed results.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `process_and_store_data`: Copies data from one memory location to another, calls a routine with specific parameters, and if the result is non-zero, jumps to another location.
- `store_data_indices`: Copies data from one memory location to another using indexed addressing, then clears specific memory locations and stores constant values at other indexed locations.
- `validate_and_store_result`: Performs arithmetic operations on data values, executes library routines with parameters, stores return values to memory locations, and handles conditional execution based on result checks.
- `validate_and_call_routine`: Performs a table lookup, compares the result with a constant value, and if they match, calls a routine with specific parameters before jumping to another location.
- `copy_and_modify`: Copies data between memory locations using indexed addressing, modifies specific memory locations with constant values, and stores a final value before returning.
- `load_and_compare`: Loads data from memory locations, performs bit shifting operations, copies data between indexed memory locations, and compares values to determine branching behavior.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `calculate_and_compare`: Performs arithmetic operations between values in a structure, stores the results, and branches to other routines based on comparison results or conditions.
- `load_and_process_value`: Loads a 32-bit value from a table using indexed addressing, stores it in a structure field, and calls another routine based on the loaded value or a condition.
- `frag_cmpi_bge_move_bra_2`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `clear_and_set_flags`: Clears a memory location pointed to by an offset, sets a flag in another location, and branches to different routines based on conditional tests.
- `update_and_copy_data`: Copies a value from one location to another, updates a counter in a global variable, and conditionally loads a value from a table using indexed addressing.
- `initialize_structure_fields`: Sets up several fields in a data structure with specific values, performs a comparison between memory locations, and branches based on the result of that comparison.
- `process_data_and_call`: Copies memory values between locations, performs arithmetic calculations using indexed addressing, executes library routines with specific parameters, and branches to another routine based on conditional checks.
- `update_position_values`: Calculates and updates position-related values in a data structure, including coordinates and counters, using arithmetic operations and conditional branches based on comparison results.
- `copy_and_store_data`: Copies specific memory values from one location to another using indexed addressing with bit shifting, then stores the results at designated offsets in a target structure.
- `calculate_and_update`: Performs arithmetic calculations on data from memory locations, updates memory with computed results, and uses conditional branches based on comparison outcomes.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `calculate_and_adjust`: Performs arithmetic calculations on data from memory locations, adjusts values based on comparison results, and updates multiple fields in a structure with computed values.
- `store_modified_values`: Calculates offsets using indexed addressing, stores modified values at specific memory locations, and performs arithmetic operations before returning.
- `compute_and_store`: Computes memory addresses by shifting register values, stores these addresses in memory, calls a function with parameters, and handles conditional execution based on function results.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `initialize_and_execute`: Initializes parameters for function calls using memory values and offsets, executes library routines with specific parameters, and handles conditional execution based on return values.
- `initialize_and_call`: Initializes memory locations with data from other locations, performs arithmetic operations, calls a function with parameters, and handles conditional execution based on function results.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `execute_and_conditionally_jump`: Executes library routines with specific parameters, tests return values for zero, and performs conditional jumps to different locations in memory based on the test results.
- `validate_and_process`: Compares memory values with specific constants, performs function calls with parameters, and sets a return value based on the outcome of conditional checks.
- `copy_and_process`: Copies data between memory locations using indexed addressing, performs bit shifting operations, and processes values in a loop until a condition is met.
- `frag_move_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `setup_and_execute`: Calculates memory offsets using arithmetic operations, initializes data structures with computed values, executes library routines with specific parameters, and handles conditional execution based on results.
- `validate_and_set_flag`: Loads data from memory, performs bit shifting operations, compares values with constants, and sets a flag in memory based on the comparison results.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_counter_and_status`: Loads a value from memory, shifts it left by two bits, reads another value from a table using the shifted index, decrements that value, stores it back to memory, and updates related counters and status flags.
- `update_memory_values`: Loads a 32-bit value from a table using indexed addressing, stores it at an offset in a structure, and updates multiple fields in the same structure based on conditions.
- `check_and_update_flag`: Tests a memory value for zero, performs bit shifting operations, reads from a table using indexed addressing, and updates a flag in memory based on comparison results.
- `process_table_entry`: Reads data from memory locations, performs a table lookup, and calls two different routines with specific parameters based on the results of those lookups.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `handle_condition_and_call`: Checks if a value is zero, and if not, calls two separate routines with specific parameters, then jumps to another location in the code.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `validate_and_store_data`: Performs a comparison between values, stores a zero in memory, and if the comparison fails, jumps to another routine; otherwise, it performs arithmetic operations and stores data at an indexed location.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `copy_and_process_data`: Copies data from one memory location to another, calls a routine with specific parameters, and if the result is non-zero, jumps to another routine.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `handle_multiple_conditions`: Processes multiple conditional checks, performs arithmetic operations, and calls routines with various parameters based on the results of those conditions.
- `copy_and_increment`: Copies data from one memory location to another, increments a counter, and if the counter exceeds a threshold, performs a copy operation between indexed memory locations.
- `frag_move_jmp`: Short code fragment that copies the memory at a1 to d1, then jumps to the address in a6.

### Ingrid's Back! (1988)(Level 9 Computing).adf:picproc

- `process_picture_data`: Reads picture data from a buffer, processes it to extract text segments, and stores the segments in a global variable.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `update_table_entry_2`: Searches a table for an entry matching a specific value or the entry with the lowest value, then updates that entry with new data from a global variable.
- `update_table_entry`: Searches a table for an entry matching a specific value or the entry with the lowest value, then updates that entry with new data from global variables.
- `read_pixel_data`: Reads pixel data from a file handle into multiple destination buffers, performing bitwise operations on the data during transfer.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to d7, then restores saved registers from the stack, then returns.
- `copy_pixel_data`: Copies pixel data from multiple source locations to destination areas while performing bitwise operations on the data.
- `update_pixel_bits`: Processes pixel bit patterns in two memory areas based on a bitwise operation with a mask derived from input parameters, handling multiple 32-byte offsets.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies 1005 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `convert_number_to_string`: Converts a numeric value into a string representation using a lookup table and stores the result at the memory location pointed to by a0.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_reply_msg`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `call_wait_port`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `allocate_and_init_message_node`: Allocates a node via the memory routines, fills its type, size, flags and data pointer fields from the arguments, links it into a list or queue, and returns the node pointer.
- `delete_port`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `call_library_vector_300`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `process_graphics_data`: Initializes several global variables with data from a structure, copies pixel data into a buffer, and iterates through a loop to read and store byte values from a source pointer into the buffer.
- `initialize_graphics_subsystems`: Initializes multiple graphics subsystems by calling a library function with fixed parameters and specific data pointers from global variables.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.

### Ingrid's Back! (1988)(Level 9 Computing).adf:Menu

- `initialize_menu_system_2`: Initializes menu-related data structures and graphics parameters, setting up display coordinates and color values based on a global flag.
- `close_library_and_reply`: Closes a library and replies to a message if they exist, then returns the value from the stack.
- `frag_lea_jsr_rts_3`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts_2`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `frag_clr_jsr_addq_move_movea_adda_rts`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then copies d0 to a fixed memory address, then copies d0 to a0, then adds 92 to a0, then copies a0 to a fixed memory address, then returns.
- `initialize_menu_system`: Initializes menu-related data structures and graphics parameters, setting up display coordinates and color values based on a global flag.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem_2`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_find_task_2`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_put_msg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_get_msg_2`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_close_library_2`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_library_2`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_input_2`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_2`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_300_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_492`: Library stub: loads a library base from a global variable and calls the library function at offset minus 492 of that base, returning its result to the caller.
- `call_library_vector_498`: Library stub: loads a library base from a global variable and calls the library function at offset minus 498 of that base, returning its result to the caller.
- `call_library_vector_540`: Library stub: loads a library base from a global variable and calls the library function at offset minus 540 of that base, returning its result to the caller.
- `call_library_vector_564`: Library stub: loads a library base from a global variable and calls the library function at offset minus 564 of that base, returning its result to the caller.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `call_library_vector_576`: Library stub: loads a library base from a global variable and calls the library function at offset minus 576 of that base, returning its result to the caller.

### Ingrid's Back! (1988)(Level 9 Computing).adf:game1

- `initialize_game`: Initializes game data by setting up global variables, opening a file for reading, and parsing input text into segments.
- `close_library_and_reply_2`: Closes a library and replies to a message if they exist, then returns the value from the stack.
- `load_and_call_two_routines`: Loads memory addresses at specific offsets from a4 into a0, calls two routines, then returns.
- `frag_clr_lea_move_jsr_beq_rts_3`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_graphics_data`: Reads pixel data from a structure and copies it into multiple global buffers, then updates several pointers in global variables with addresses of those buffers.
- `update_screen_dimensions`: Reads a word value from a global variable, compares it to 104, and if equal, reads another global variable and branches on its zero status.
- `initialize_game_resources`: Initializes game resource handles and structures including graphics, input devices, and memory blocks.
- `initialize_memory_blocks`: Allocates memory blocks and initializes counters based on available memory, then stores the results in global variables.
- `process_message_queue`: Checks a global flag and if set, copies data to several global variables, then calls library routines to handle message processing.
- `initialize_io_request`: Sets up an I/O request structure with specific values, clears a status word, stores pointers to various data structures, and calls multiple library routines to configure and execute device operations.
- `frag_move_jsr_addq_moveq_rts`: Short code fragment that copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then returns.
- `swap_buffer_entries`: Copies values between two memory locations based on a counter, then toggles the counter value and reads back the swapped values.
- `setup_display_buffers`: Initializes display buffer pointers and calls several library functions to set up graphics buffers for rendering operations.
- `loop_and_update_parameters`: Enters a loop that decrements a counter initialized to 197 until it reaches 136.
- `update_display_parameters`: Updates display buffer parameters and related graphics settings based on input values from global variables, then calls another routine to finalize the setup process.
- `open_console_device`: Sets up device structure fields with specific values, opens a console device using a library call, and copies results to another structure.
- `setup_io_request`: Configures an I/O request structure with specific values, calls a library routine to send the I/O operation, and returns immediately.
- `wait_vertical_blank`: Waits for vertical blank by polling a hardware register until its value matches a specific condition, then polls again until it no longer matches that condition.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `close_device_and_free`: Checks if a pointer is valid, frees memory using one routine, closes a device with another routine, and then frees more memory using a third routine.
- `open_timer_device`: Attempts to allocate memory for a timer device request, opens the timer.device, and configures the I/O request structure with specific parameters.
- `calculate_io_operations`: Performs arithmetic operations on I/O request data, including fixed-point division and addition of computed values, before returning the final result.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_3`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem_3`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_avail_mem`: Library stub: loads its arguments and the exec library base, calls AvailMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_add_head`: Library stub: loads its arguments and the exec library base, calls AddHead and returns its result to the caller.
- `call_add_task`: Library stub: loads its arguments and the exec library base, calls AddTask and returns its result to the caller.
- `call_rem_task`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_find_task_3`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait_2`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_signal_2`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal_2`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port_2`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port_2`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_put_msg_2`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_get_msg_3`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_wait_port_2`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_open_device`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `call_close_device`: Library stub: loads its arguments and the exec library base, calls CloseDevice and returns its result to the caller.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `call_send_i_o`: Library stub: loads its arguments and the exec library base, calls SendIO and returns its result to the caller.
- `call_check_i_o`: Library stub: loads its arguments and the exec library base, calls CheckIO and returns its result to the caller.
- `call_wait_i_o`: Library stub: loads its arguments and the exec library base, calls WaitIO and returns its result to the caller.
- `call_abort_i_o`: Library stub: loads its arguments and the exec library base, calls AbortIO and returns its result to the caller.
- `allocate_and_init_message_node_2`: Allocates a node via the memory routines, fills its type, size, flags and data pointer fields from the arguments, links it into a list or queue, and returns the node pointer.
- `delete_port_2`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `frag_move_pea_jsr_addq_rts_2`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `handle_input_event`: Reads an event structure, checks its type byte, and processes different event codes by updating global position variables, clearing flags, or adjusting scroll offsets within bounds.
- `setup_input_device`: Initializes an input device handler by allocating memory for an I/O request, opening the input.device, setting up event masks, and configuring the device for input operations.
- `setup_and_close_device`: Configures an I/O request structure with specific values, calls library routines to close and free device resources, then frees additional memory blocks.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_204_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input_3`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_3`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_lock_2`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock_2`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_create_proc_2`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `call_load_seg_2`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg_2`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `frag_movem_bsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_lea_move_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies 0 to d0, then calls another routine, then copies 16 to d0, then jumps to another point in the code.
- `frag_bsr`: Short code fragment that calls another routine.
- `process_object_data`: Reads object coordinates from a global structure, adjusts them based on a threshold, and stores the resulting addresses in a table.
- `update_and_initialize`: Increments a word value in a global variable, copies the stack pointer to a table entry, and initializes multiple memory locations with specific byte values before calling several routines.
- `frag_move_bmi_andi_asl_lea_movea_jmp`: Short code fragment that copies d7 to d0, then branches if the last result was negative, then masks d0 with 31, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a1, then jumps to the address in a1.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_character_data`: Calculates a difference between two pointers, processes character data with a subroutine, and writes bytes to memory locations.
- `fill_and_draw_loop`: Processes data in a loop using byte operations, calls subroutines for drawing, and updates counters until completion.
- `frag_move_bsr_lea_rts`: Short code fragment that copies 4 to d0, then calls another routine, then loads the address of a fixed memory address into a0, then calls another routine, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_bsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_bsr_movea_rts`: Short code fragment that calls another routine, then copies a0 to a5, then returns.
- `frag_addq_bsr_move_movea_bra`: Short code fragment that adds 4 to a7, then calls another routine, then copies a5 to the stack, then copies a0 to a5, then jumps to another point in the code.
- `frag_addq_movea_bra`: Short code fragment that adds 4 to a7, then copies the top of the stack to a5, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_move_rts`: Short code fragment that calls another routine, then copies the memory at a0 to d0, then copies d0 to d6, then calls another routine, then copies d6 to the memory at a0, then returns.
- `frag_bsr_movea_move_add_rts`: Short code fragment that calls another routine, then copies a0 to a4, then calls another routine, then copies the memory at a4 to d0, then adds d0 to the memory at a0, then returns.
- `frag_bsr_movea_move_sub_rts`: Short code fragment that calls another routine, then copies a0 to a4, then calls another routine, then copies the memory at a4 to d0, then subtracts d0 from the memory at a0, then returns.
- `frag_btst_bne`: Short code fragment that tests bit 6 of d7, then branches if the last result was not zero.
- `frag_move_asl_addq_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then shifts d0 left by 8, then copies the memory at a5 to d0, then adds 2 to a5, then returns.
- `tiny_clr_move_rts`: Small routine of 3 instructions that clears d0, then copies (a5)+ to d0, then returns.
- `frag_btst_bne_clr_bsr_movea_adda_rts`: Short code fragment that tests bit 5 of d7, then branches if the last result was not zero, then clears d0, then calls another routine, then copies a location in the code to a0, then adds d0 to a0, then returns.
- `frag_clr_move_bpl_ori_movea_adda_subq_r`: Short code fragment that clears d0, then copies the memory at a5 (advancing a5) to d0, then branches if the last result was not negative, then merges an address into d0, then copies a5 to a0, then adds d0 to a0, then subtracts 1 from a0, then returns.
- `recursive_data_processor`: Processes character data by loading byte values, performing arithmetic operations, and calling itself recursively based on conditions.
- `frag_bsr_beq_rts`: Short code fragment that calls another routine, then branches if the last result was zero, then returns.
- `frag_bsr_bne_rts`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns.
- `frag_bsr_bhi_rts`: Short code fragment that calls another routine, then branches if the comparison was higher (unsigned), then returns.
- `frag_bsr_bcs_rts`: Short code fragment that calls another routine, then branches if the carry flag is set, then returns.
- `frag_bsr_movea_move_cmp_rts`: Short code fragment that calls another routine, then copies a0 to a4, then calls another routine, then copies a0 to a3, then calls another routine, then copies the memory at a3 to d0, then compares d0 with the memory at a4, then returns.
- `frag_bsr_beq_rts_2`: Short code fragment that calls another routine, then branches if the last result was zero, then returns.
- `frag_bsr_bne_rts_2`: Short code fragment that calls another routine, then branches if the last result was not zero, then returns.
- `frag_bsr_bhi_rts_2`: Short code fragment that calls another routine, then branches if the comparison was higher (unsigned), then returns.
- `frag_bsr_bcs_rts_2`: Short code fragment that calls another routine, then branches if the carry flag is set, then returns.
- `frag_bsr_movea_move_cmp_rts_2`: Short code fragment that calls another routine, then copies a0 to a4, then calls another routine, then copies d0 to d6, then calls another routine, then compares d6 with the memory at a4, then returns.
- `tiny_movea_rts`: Small routine of 2 instructions that copies a0 to a5, then returns.
- `frag_move_beq_bsr_bra`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_lea_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies 255 to d0, then copies 0 to the memory at a0 (advancing a0), then loops back while counting down d0, then returns.
- `frag_movea_move_rts`: Short code fragment that copies a location in the code to a0, then copies the memory at a6 to the memory at a0, then copies the top of the stack to a6, then returns.
- `frag_move_bra`: Short code fragment that copies 1 to the memory at a6, then copies the top of the stack to d0, then jumps to another point in the code.
- `frag_move_addi_lea_bsr_bra`: Short code fragment that copies the memory at a6 to d0, then adds 48 to d0, then copies a6 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `frag_lea_move_bra_2`: Short code fragment that loads the address of a fixed memory address into a6, then loads the address of a fixed memory address into a0, then copies a0 to the memory at a6, then loads the address of a fixed memory address into a0, then copies a0 to the memory at an offset from a6, then copies 0 to the memory at an offset from a6, then copies 5 to d0, then jumps to another point in the code.
- `copy_and_check`: Copies memory locations through pointers and checks a condition in a global variable, then calls another routine if the condition is met.
- `frag_lea_move_beq_addq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a5 (advancing a5) to d0, then copies d0 to the memory at a0, then branches if the last result was zero, then adds 1 to a5, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine, then copies 7 to d0, then jumps to another point in the code.
- `frag_move_beq_bsr_rts_2`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then branches if the last result was zero, then copies a location in the code to d0, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `frag_move_bra_2`: Short code fragment that copies 12 to d0, then jumps to another point in the code.
- `process_input_data`: Loads a byte from a specific offset in the program code, checks if it's zero, and calls other routines based on that condition.
- `frag_move_bra_3`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_bsr_clr_move_asl_bra`: Short code fragment that calls another routine, then clears d0, then copies the memory at a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `modify_byte_values`: Reads bytes from memory locations relative to a pointer, performs bitwise operations on one value, stores the result back to memory, and clears bytes at two different memory locations pointed to by the same pointer.
- `process_character_data_5`: Processes character data by loading byte values from memory, performing bit tests and comparisons, and branching based on the results.
- `frag_btst_bne_addq_bra`: Short code fragment that tests bit 7 of d4, then branches if the last result was not zero, then adds 1 to a0, then jumps to another point in the code.
- `validate_character_data`: Processes character data by loading byte values from memory locations, performing bit tests and comparisons, and branching based on the results.
- `frag_addq_btst_beq_tst_bne_move_rts`: Short code fragment that adds 1 to a0, then tests bit 7 of d4, then branches if the last result was zero, then adds 1 to d5, then tests d4, then branches if the last result was not zero, then copies 0 to d5, then returns.
- `set_bits_and_move_words`: Sets specific bits in a register, moves word values from memory locations to registers, and continues execution into the next routine.
- `process_character_data_6`: Processes character data by loading byte values, performing arithmetic operations, and calling itself recursively based on conditions.
- `check_tile_collision`: Tests if a tile at a specific coordinate matches a target value, updates collision flags, and manages movement logic based on comparison results.
- `frag_move_lea_addq_bra`: Short code fragment that copies d6 to d3, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies d5 to the memory just below a3 (moving a3 down), then copies 31 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_lea_move_bsr_bra_2`: Short code fragment that loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `initialize_memory_block`: Initializes a memory block by setting bytes to zero, using a loop that decrements a counter until it reaches zero.
- `frag_lea_cmpa_beq_move_rts`: Short code fragment that loads the address of a location in the code into a0, then compares a3 with a0, then branches if the last result was zero, then copies the memory at a3 (advancing a3) to d3, then copies the memory at a3 (advancing a3) to d4, then returns.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies 0 to d3, then copies 0 to d4, then returns.
- `process_character_data_3`: Loads byte values from a sequence, performs arithmetic operations on them, and recursively calls another routine with the computed value.
- `frag_lea_move_cmpi_beq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 32, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_4`: Short code fragment that copies 13 to the memory at a6, then copies 2 to d0, then jumps to another point in the code.
- `frag_movem_bsr_movea_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a location in the code to a0, then restores saved registers from the stack, then adds 4 to a5, then returns.
- `process_input_character_2`: Reads a character from an input stream, processes it through validation and transformation steps, and stores the result in a global output buffer.
- `process_input_buffer`: Reads characters from a buffer, processes them through validation and transformation steps, and stores the results in a global output buffer.
- `process_input_character`: Processes a character input value, performs validation and transformation steps, then stores the result in a global buffer.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies a location in the code to d0, then compares d0 with 65535, then branches if the last result was zero, then copies 65535 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `update_and_compare_pointers`: Updates a word value at a memory location, calls another routine with saved registers, compares pointers, and writes zero bytes if they match.
- `frag_lea_move_movea_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies a location in the code to a0, then jumps to another point in the code.
- `validate_and_store_input`: Checks if a character value falls within the numeric range 0-9, and stores either a single byte or a two-byte value based on the result.
- `frag_movea_move_bra`: Short code fragment that copies a location in the code to a0, then copies 0 to the memory at a0 (advancing a0), then copies 128 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_clr_movea_bra`: Short code fragment that clears d4, then copies a location in the code to a2, then jumps to another point in the code.
- `check_tile_flags`: Reads a byte from memory address in a2, tests bit 7 of that byte, and branches to offset 5546 if the bit is set.
- `frag_addq_andi_add_bra`: Short code fragment that adds 1 to a2, then masks d0 with 127, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_tile_data`: Reads tile information from a buffer, processes coordinates, and writes modified tile data to a destination buffer while updating pointers and checking boundaries.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies 28 to d3.
- `validate_and_store_character`: Validates character data against specific conditions, processes it through subroutines, and stores the result in memory.
- `tiny_move_move_rts_2`: Small routine of 3 instructions that copies d0 to d3, then copies 0 to (a3)+, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d0, then returns.
- `validate_character_range`: Validates character codes against multiple range checks and sets a flag based on the results of these comparisons.
- `frag_bsr_move_movea_rts`: Short code fragment that calls another routine, then copies a5 to the stack, then copies a6 to the stack, then calls another routine, then copies the top of the stack to a6, then copies the top of the stack to a5, then returns.
- `load_and_process_data_3`: Loads data from memory locations, performs bit operations on byte values, and processes the data based on comparison results.
- `frag_addq_andi_subq_sub_bpl_rts`: Short code fragment that adds 1 to a2, then masks d0 with 127, then subtracts 1 from d7, then subtracts d0 from d7, then branches if the last result was not negative, then returns.
- `process_and_compare_data`: Processes byte data with bit testing, calls subroutines for handling different cases, and compares values until completion.
- `frag_asl_move_subq_cmpi_beq_bsr_bra`: Short code fragment that shifts d1 left by 8, then copies the memory at a2 (advancing a2) to d1, then subtracts 1 from d6, then compares d1 with 36736, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_andi_subq_add_cmpi_beq_rt`: Short code fragment that clears d6, then copies the memory at a2 (advancing a2) to d1, then masks d1 with 63, then subtracts 1 from d1, then masks d1 with 63, then adds d1 to d6, then compares d1 with 63, then branches if the last result was zero, then returns.
- `update_global_flag_and_process_2`: Checks a global variable's value and if it equals one, sets the variable to twenty, calls another routine, then sets the variable to one, and performs additional processing.
- `update_global_flag_and_process`: Checks a global variable's value and if it equals one, sets the variable to twenty, calls another routine, then sets the variable to one, and calls a second routine.
- `frag_cmpa_bne_move_movea_asl_suba_bra`: Short code fragment that compares a0 with the top of the stack, then branches if the last result was not zero, then copies d1 to d7, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then subtracts a0 from a0, then copies d0 to a0, then jumps to another point in the code.
- `process_character_data_2_2`: Processes character data by adding sixty-one to a value if it's less than twenty-six, stores the result in memory, and calls another routine.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_character_data_2`: Processes character data by adding sixty-one to a value if it's less than twenty-six, stores the result in memory, and calls another routine.
- `frag_bsr_cmpi_bcc_bra`: Short code fragment that calls another routine, then compares d0 with 27, then branches if the carry flag is clear, then calls another routine (2 times in a row), then jumps to another point in the code.
- `calculate_memory_offset`: Calculates a memory offset by reading byte values from a structure, combining them into a word, and adding the result to an address.
- `frag_cmpi_bcc_addi_rts`: Short code fragment that compares d0 with 26, then branches if the carry flag is clear, then adds 97 to d0, then returns.
- `frag_bsr_cmpi_bne_lea_move_bra`: Short code fragment that calls another routine, then compares d0 with 16, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `frag_rol_andi_move_bsr_or_ori_rts`: Short code fragment that rotates d0 left by 5, then masks d0 with 224, then copies d0 to the stack, then calls another routine, then masks d0 with 31, then merges the top of the stack into d0, then merges 128 into d0, then returns.
- `frag_cmpi_beq_move_addq_rts`: Short code fragment that compares d4 with 8, then branches if the last result was zero, then copies an indexed entry from a5 to d0, then adds 1 to d4, then returns.
- `process_bit_fields`: Reads bytes from a source location, applies bit shifting and masking operations to extract specific bits, and stores the results in a destination table.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_btst_bne_move_cmpi_bcs_bsr`: Short code fragment that tests bit 7 of d0, then branches if the last result was not zero, then copies a location in the code to d1, then branches if the last result was not zero, then compares d5 with 6, then branches if the carry flag is set, then copies 0 to the memory at a0, then calls another routine.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `compare_and_update_pointers_2`: Compares values with thresholds, updates pointers based on comparison results, and modifies global variables accordingly.
- `frag_cmpi_bne_bsr_move_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then calls another routine, then copies 13 to d0, then jumps to another point in the code.
- `frag_movea_move_lea_rts`: Short code fragment that copies a location in the code to a0, then copies d0 to the memory at a0 (advancing a0), then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `initialize_memory_locations`: Initializes several memory locations with specific byte values and then branches to another location in the code.
- `compare_and_update_pointers`: Compares values with thresholds, updates pointers based on comparison results, and modifies global variables accordingly.
- `frag_cmpi_bne_move_beq_bsr_lea_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the last result was zero, then copies 13 to d0, then calls another routine, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then jumps to another point in the code.
- `frag_bsr_lea_addq_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a6 to the stack, then copies d0 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at a6, then copies 2 to d0, then calls another routine, then copies the top of the stack to d0, then copies the top of the stack to a6, then returns.
- `frag_move_andi_movea_adda_lea_rts`: Short code fragment that copies d0 to the stack, then copies a0 to d0, then masks d0 with 65535, then copies d0 to a0, then copies the top of the stack to d0, then copies a fixed memory address to a6, then adds a0 to a6, then loads the address of a location in the code into a5, then copies 8 to d4, then returns.
- `frag_move_beq_movea_rts`: Short code fragment that copies a location in the code to d1, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_beq_bsr_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies 63 to d0, then calls another routine, then returns.
- `frag_lea_move_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to d0, then branches if the last result was not zero, then copies 1 to the memory at a0, then returns.
- `load_and_copy_data`: Loads a byte from a memory location, checks if it's zero using OR operation, and if not, copies 32 bytes from one address to another while advancing both pointers.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 2 to the memory at a0, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then copies 42 to the memory at a5, then copies 2 to d0, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 0 to the memory at a1, then copies 0 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `copy_data_with_or_check`: Copies data from one location to another while checking if the source bytes are zero using OR operations.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `frag_jmp_10`: Short code fragment that jumps to another point in the code.
- `frag_jmp_11`: Short code fragment that jumps to another point in the code.
- `frag_jmp_12`: Short code fragment that jumps to another point in the code.
- `frag_jmp_13`: Short code fragment that jumps to another point in the code.
- `frag_jmp_14`: Short code fragment that jumps to another point in the code.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_222_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_270_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_routine`: Contains only return instructions and does nothing else.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a1 to d1, then copies 1005 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `frag_move_movea_jsr_tst_rts_3`: Short code fragment that copies a1 to d1, then copies 1006 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `setup_io_request_2`: Saves registers d0/a0-a2 on the stack, loads a pointer from a global variable into a1, sets word at offset 28 of the structure in a1 to 3, stores a0 at offset 40 of that structure, sets offset 36 to -1, calls a library function with the base in a6, restores registers and returns.
- `frag_move_bsr_tst_beq_rts`: Short code fragment that copies 3 to d0, then calls another routine, then tests the memory at a6, then branches if the last result was zero, then returns.
- `process_input_byte`: Processes an input byte based on its value, performing different actions for each byte code including setting global variables, handling special keys, and managing data flow through conditional branches.
- `process_io_request`: Saves registers and processes an I/O request structure by setting a word value at offset 28, then performs conditional execution based on global variable comparisons and pointer validation before returning a concatenated value.
- `validate_pointer_range`: Calculates a pointer address by combining values from a global structure, then compares this address against a fixed value and returns early if the address is too high.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 0 to (a6), then returns.
- `process_input_loop`: Reads characters from a buffer and processes them in a loop until a 'n' or 'N' character is encountered, then returns a value from a global variable.
- `process_input_buffer_4`: Reads input characters from a buffer and processes them, handling special keys like enter, backspace, delete, and arrow keys while managing a keyboard queue.
- `frag_bsr_tst_beq_move_movea_jsr`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to d1, then copies the memory at a6 to d2, then copies 60 to d3, then copies d1 to the stack, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine.
- `manage_file_operations_2`: Handles file management tasks including closing files, seeking positions, and performing various I/O operations using library routines.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `read_data_block`: Copies a value from a data register to another data register, loads a memory address into a register, then calls a library routine to read data into a buffer.
- `write_data_block`: Prepares data for writing by calculating a difference between two values, then calls a library routine to write the data to a file handle.
- `manage_file_operations`: Handles file management tasks including closing files, seeking positions, and performing various I/O operations using library routines.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_clr_move_bsr_cmpi_beq_asl_add_bra`: Short code fragment that clears d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then compares d1 with 255, then branches if the last result was zero, then shifts d0 left by 4, then adds d1 to d0, then jumps to another point in the code.
- `convert_ascii_to_uppercase`: Converts an ASCII character to uppercase by testing if it's a lowercase letter and subtracting 32 from its value, or by converting digits to their numeric values.
- `tiny_subi_move_rts`: Small routine of 3 instructions that subtracts 48 from d0, then copies d0 to d1, then returns.
- `frag_movea_move_lsr_bsr`: Short code fragment that copies a0 to a2, then copies a0 to d0, then shifts d0 right by 4 (4 times in a row), then copies d0 to a0, then calls another routine, then copies a2 to a0.
- `frag_move_lsr_bsr`: Short code fragment that copies a0 to d0, then shifts d0 right by 8, then calls another routine, then copies a0 to d0.
- `frag_move_lsr_bsr_andi`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0, then masks d0 with 15.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_andi_cmpi_blt_addi_bra`: Short code fragment that masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 55 to d0, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 48 to d0, then jumps to another point in the code.
- `frag_movem_tst_bne_move_bsr_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `calculate_offset`: Performs arithmetic operations on register values and updates a counter based on conditional checks, with a loop that continues until a zero condition is met.
- `frag_add_tst_beq_movem_bsr_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_movem_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then copies d0 to the memory at a0 (advancing a0), then copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `update_counter`: Updates a counter value through a series of arithmetic and conditional operations, with a loop that continues until a zero condition is met.
- `frag_add_tst_beq_move_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_movem_rts`: Short code fragment that copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `load_input_handler`: Loads a pointer from a table at an offset calculated from a global variable into a register, then stores that pointer to another location in a table.
- `parse_numeric_string`: Reads characters from a buffer pointed to by a0, validates they are decimal digits, converts them to a numeric value, and returns when a non-digit character is encountered.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 1 from a0, then returns.
- `process_character_data_7`: Processes character data by reading bytes from a buffer and calling another routine with each byte until a null terminator is encountered.
- `handle_character_input`: Compares the value in d0 with decimal 13, 8, 12 and 32, and branches to offset 2052 if the comparison result meets certain conditions.
- `process_character_data_4`: Processes character input by updating counters, copying character data between memory locations, and calling other routines to handle character rendering and state management.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares d0 with 32, then branches if the comparison was greater or equal, then copies 46 to d0, then jumps to another point in the code.
- `fill_memory_with_ff`: Loads an address from a global variable, reads a byte from another global location, adds this offset to the loaded address, and fills specific memory locations with the value 255.
- `clear_memory_locations`: Reads an address from a global variable, then clears specific memory locations at fixed offsets from that address by writing zero values to them.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_clr_lea_move_rts`: Short code fragment that clears the memory at a6, then loads the address of a fixed memory address into a0, then clears the memory at a0, then copies 0 to d3, then clears d4, then returns.
- `shift_character_data`: Moves character data in a memory area by shifting bytes from one position to another based on loop counter comparisons, then stores a byte value from a register at a specific offset and calls other routines.
- `process_input_buffer_3`: Reads characters from a buffer and processes them in a loop, handling special keys like enter, backspace, delete, and arrow keys while managing cursor position and string termination.
- `frag_cmp_bcc_move_bsr_addq_rts`: Short code fragment that compares d4 with d3, then branches if the carry flag is clear, then copies an indexed entry from a6 to d0, then calls another routine, then adds 1 to d4, then calls another routine, then returns.
- `loop_decrement_counter`: Processes a loop counter in register d4 by decrementing it and calling another routine until the counter reaches zero, then returns immediately.
- `process_input_buffer_2`: Processes character input from a buffer, handling backspace, delete, and escape sequences while managing cursor position and string termination.
- `frag_suba_cmpa_bcc_adda_rts`: Short code fragment that subtracts a1 from a0, then compares a0 with a fixed memory address, then branches if the carry flag is clear, then subtracts a fixed memory address from a0, then adds a fixed memory address to a0, then returns.
- `frag_movea_bsr_move_lea_subq_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then copies the memory at a0 to d0, then loads the address of a fixed memory address into a0, then subtracts 1 from the memory at a0, then returns.
- `frag_addq_cmpa_bcs_movea_rts`: Short code fragment that adds 1 to a0, then compares a0 with a fixed memory address, then branches if the carry flag is set, then copies a fixed memory address to a0, then returns.
- `frag_movea_move_bsr_lea_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies d0 to the memory at a0, then calls another routine, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1, then loads the address of a fixed memory address into a0, then adds 1 to the memory at a0, then returns.
- `handle_character_processing_loop`: Processes character data in a loop based on comparison between two word values, calls another routine with byte values from global memory, and handles conditional processing of character differences using subtraction and bit testing.
- `convert_lowercase_to_uppercase`: Tests the byte in d0 against the ASCII range 97 to 122 and subtracts 32 when it is a lowercase letter, returning the converted byte.
- `frag_cmpi_bcs_bhi_addi_rts_bsr_move`: Short code fragment that compares d0 with 65, then branches if the carry flag is set, then compares d0 with 90, then branches if the comparison was higher (unsigned), then adds 32 to d0, then returns, then calls another routine, then copies d0 to the memory at a6, then returns.
- `initialize_io_operation`: Sets up an I/O request structure with specific values, sends the I/O operation using a library routine, and handles error conditions by calling another routine when the operation fails.
- `frag_bra_move_jsr_addq_rts`: Short code fragment that jumps to another point in the code, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then copies 1 to a fixed memory address, then returns.
- `frag_move_jsr_addq_clr_rts_tst_bne_bsr`: Short code fragment that copies 0 to the stack, then calls another routine, then adds 4 to a7, then clears a fixed memory address, then returns, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_jmp_15`: Short code fragment that jumps to another point in the code (3 times in a row).
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `create_ext_io`: Allocates a cleared memory block of a given size for an I/O request, marks its type, stores its size and attaches it to a port.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `handle_system_events`: Handles system events by calling library functions for task management and signal processing, returning a boolean result.
- `manage_delay_operations`: Manages delay operations by calling library functions for task synchronization and handling conditional execution based on results.
- `initialize_audio_subsystem`: Initializes audio device resources including I/O requests and message nodes, sets up device configuration parameters, and establishes communication with the audio hardware through a series of library calls and memory allocations.
- `frag_movea_move_addq_clr_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `process_data_and_call_library`: Copies a block of 28 bytes from a global variable to a local stack array, calls another routine, and if the result is non-zero, performs several writes to a structure pointed to by a value derived from the result, calls another routine twice, and calls another routine once.
- `delete_task`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to the memory at a6, then returns.

### Ingrid's Back! (1988)(Level 9 Computing).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.
