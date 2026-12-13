# Game 6248 (Gnome Ranger (1987)(Rainbird)[h DF]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06248). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901376 top-level bytes in 53 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 11 of 11 units identical (bytes and relocations), 18 raw-word lines |
| Functions named and described | pass, 497 of 497 named (15 author symbols), 497 of 497 described (295 by rule, 133 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2001 of 2001 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 8550 of 8558 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 654375 |
| code | 31250 |
| data | 173534 |
| padding | 5865 |
| unused | 36352 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Gnome Ranger (1987)(Rainbird)[h DF].adf:more | 71 | 2097 | 110 |
| MINTRO8 | 1 | 462 | 6 |
| echo | 2 | 117 | 2 |
| Gnome Ranger (1987)(Rainbird)[h DF].adf:picproc | 11 | 918 | 31 |
| Gnome Ranger (1987)(Rainbird)[h DF].adf:menu | 8 | 903 | 38 |
| Gnome Ranger (1987)(Rainbird)[h DF].adf:game1 | 31 | 4014 | 303 |
| Gnome Ranger (1987)(Rainbird)[h DF].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 15 | 2 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |

## Cases handled

- Gnome Ranger (1987)(Rainbird)[h DF]/Gnome Ranger (1987)(Rainbird)[h DF].adf:19: high-entropy data file (7.63 bits/byte), classified as packed data
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 64 bytes, added as run-time units

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Gnome Ranger (1987)(Rainbird)[h DF].adf:more

- `initialize_process`: Initializes process-related data by setting up task pointers and memory addresses, then performs conditional operations based on task state before returning.
- `process_message_and_free`: Processes a message structure by checking multiple conditions and calling library routines to handle cleanup, then returns the value from a global variable.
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
- `copy_structure_data`: Copies data between memory locations using pointers from a6 offset and performs a conditional branch based on a test result.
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
- `copy_string_loop`: Copies bytes from a source buffer to a destination, advancing both pointers and decrementing a counter until the counter reaches zero or a null terminator is encountered.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_with_count`: Copies characters from a source pointer to a destination buffer while decrementing a counter, stopping when a null byte is encountered or the counter reaches zero.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers using multiple 16-bit multiplication and addition steps to produce a 32-bit result in the return register.
- `validate_buffer_offset`: Validates a buffer offset against a fixed value of 480, increments the offset if valid, and returns the updated offset.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `setup_file_operation_3`: Initializes file operation parameters by checking a flag in a structure, calling another routine if the flag is set, storing global values in stack locations, and then processing file mode characters to determine operation flags before returning.
- `setup_file_operation_2`: Prepares a file operation by setting up flags based on mode characters, opening files with specific modes, and storing file handles in global variables.
- `setup_file_operation`: Prepares a file operation by setting up flags, opening files with specific modes, and storing file handles in global variables.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `configure_file_access`: Configures file access parameters by combining flags, opening files with specific modes, and storing results in global variables for subsequent operations.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `update_memory_flags`: Updates memory flags based on conditional checks and stores results in a global variable.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `update_stream_record`: Updates fields of a stream record structure including clearing a count word, setting buffer fields, state byte, and other values before returning a pointer to the updated structure.
- `initialize_stream_record`: Initializes fields of a stream record structure including clearing a count word, setting buffer fields, state byte, and other values before returning the record pointer.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `process_file_operation`: Processes file operations by checking conditions, updating flags in a global variable, opening files with specific modes, and storing handles in structure fields while handling error cases.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `update_game_state`: Processes a 16-bit value from memory, performs bitwise operations on it, and stores the result back to another memory location.
- `set_byte_flags`: Sets byte flags in memory based on input conditions and performs file operations.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `check_and_execute_file_action`: Checks a bit flag in a structure, branches based on the result, calls a file operation routine, and performs conditional actions based on the return value of that operation.
- `open_file_and_store_handle`: Opens a file using a filename and mode from the stack, stores the resulting handle in a structure field, and sets error codes if the operation fails.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_from_file_with_error_handling`: Reads data from a file handle into a buffer with length checking, updates global error variables on failure, and returns the read count or error code.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_and_handle_errors`: Deletes a file specified by a filename parameter, sets error codes in global variables if the operation fails, and returns zero or error code.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_and_handle_errors`: Renames a file from one name to another, sets error codes in global variables if the operation fails, and returns zero or error code.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `check_and_dispatch_signal`: Checks for pending signals and dispatches them by calling another routine, then reads a byte from a global variable and returns it.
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
- `check_and_update_flag`: Tests flags in a structure and updates them based on a routine's return value, then returns a byte from a buffer.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_and_process_file_data`: Reads data from a file handle into a buffer with length checking, updates global error variables on failure, and returns the read count or error code after processing the data.
- `decrement_and_read_byte`: Decrements a counter in a structure, increments another pointer, reads a byte from the incremented location, and returns that byte value.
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

### MINTRO8

- `initialize_game_state`: Clears memory at a fixed address, copies data from a table to a fixed address, configures audio registers through multiple calls, and sets up display-related variables including color components and blitter parameters.
- `update_audio_and_display`: Updates audio registers and display-related variables based on input from hardware and global state, then configures blitter registers for graphics processing.
- `frag_movem_movea_jmp`: Short code fragment that restores saved registers from the stack, then copies a fixed memory address to a0, then jumps to the address in a0.
- `frag_move_clr_rts`: Short code fragment that copies d1 to the memory at a1 (advancing a1), then copies 65534 to the memory at a1 (advancing a1), then copies 384 to the memory at a1 (advancing a1), then clears the memory at a1 (advancing a1), then returns.
- `configure_blitter_registers`: Configures multiple blitter hardware registers with specific values and waits for DMA completion signals before proceeding to the next configuration block.
- `process_color_components`: Processes color component values from global variables, shifts and masks them, combines the results into a single word, and stores the combined value in memory locations.

### echo

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### Gnome Ranger (1987)(Rainbird)[h DF].adf:picproc

- `process_picture_data`: Reads character data from a buffer, processes whitespace sequences, and stores segmented text into a global buffer.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `update_table_entry_2`: Searches through a table to find an entry matching a specific value or the entry with the lowest value, then updates that entry with new data.
- `update_table_entry`: Searches through a table to find an entry matching a specific value or the entry with the lowest value, then updates that entry with new data from global variables.
- `read_pixel_data`: Reads pixel data from a file handle into multiple destination buffers, performing bitwise operations on the data during transfer.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to d7, then restores saved registers from the stack, then returns.
- `copy_pixel_data`: Copies pixel data from multiple source locations to destination areas while performing bitwise operations on the data.
- `update_pixel_bits`: Updates pixel bit patterns in two memory areas based on a bitwise operation with a mask derived from input parameters, processing multiple 32-byte offsets.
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

### Gnome Ranger (1987)(Rainbird)[h DF].adf:menu

- `initialize_menu_system_2`: Initializes menu-related data structures and graphics parameters, setting up display coordinates and color values based on a global flag.
- `cleanup_library_and_message`: Cleans up a library handle and replies to a message if they exist, then returns the value from the stack.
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

### Gnome Ranger (1987)(Rainbird)[h DF].adf:game1

- `initialize_and_process`: Initializes global variables, processes input data through a series of string operations, and sets up library handles before returning a zero value.
- `close_library_and_reply_message`: Closes a library and replies to a message if both are non-null, then returns the value from the stack.
- `call_two_routines_with_offset`: Calls two routines using function pointers at specific offsets from a6 register, passing no parameters.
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
- `wait_for_vblank`: Loops waiting for a hardware register value to change from 256 to a different value, incrementing a counter each time it does so.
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
- `validate_and_process_input`: Reads a byte from memory, compares it to specific values, and calls another routine based on the comparison result before returning.
- `frag_jsr_move_subq_bne_btst_beq_clr_bra`: Short code fragment that calls another routine, then copies the memory at an offset from a4 to d0, then subtracts 1 from d0, then branches if the last result was not zero, then copies the memory at an offset from a4 to d0, then tests bit 6 of d0, then branches if the last result was zero, then clears the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_andi_cmpi_bne_clr_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then masks d0 with 127, then compares d0 with 104, then branches if the last result was not zero, then copies the memory at an offset from a4 to a fixed memory address, then clears the memory at an offset from a4, then jumps to another point in the code.
- `update_position_and_check_bounds`: Calculates a position value by adding coordinates from two structures, checks if it exceeds a limit, and adjusts a value in a structure based on conditions.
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
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_lea_move_bsr_bra`: Short code fragment that loads the address of a fixed memory address into a6, then copies 0 to d0, then calls another routine, then copies 16 to d0, then jumps to another point in the code.
- `process_game_data`: Processes game data by copying values from a table to locations pointed to by a6, then performs arithmetic operations on memory addresses based on byte values from a global variable.
- `parse_and_resolve_address_table`: Processes a data block by calling another routine with mode 6 in a loop until a status byte becomes zero, then iterates 12 times reading 16-bit offsets from the data block at offset 18 to resolve addresses against a base table or the data block itself.
- `update_and_copy`: Increments a word value in a global variable by eight, then copies data from a table to locations pointed to by a6, and finally calls another routine with a byte value loaded from a global variable.
- `frag_move_bmi_andi_asl_lea_movea_jmp`: Short code fragment that copies d7 to d0, then branches if the last result was negative, then masks d0 with 31, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a1, then jumps to the address in a1.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `compute_offset_and_emit_bytes`: Computes the difference between the pointer in a5 and a global address loaded from a table into a1, then calls another routine with that result in a0.
- `fill_and_draw_loop`: Processes data in a loop using byte operations, calls subroutines for drawing, and updates counters until completion.
- `frag_move_bsr_lea_rts`: Short code fragment that copies 4 to d0, then calls frag_jmp_11, then loads the address of a fixed memory address into a0, then calls frag_jmp_6, then returns.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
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
- `process_character_data`: Processes character data by loading byte values, performing arithmetic operations, and calling itself recursively based on conditions.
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
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_rts`: Short code fragment that copies a location in the code to a0, then copies the memory at a6 to the memory at a0, then copies the top of the stack to a6, then returns.
- `frag_move_bra_5`: Short code fragment that copies 1 to the memory at a6, then copies the top of the stack to d0, then jumps to another point in the code.
- `frag_move_addi_lea_bsr_bra`: Short code fragment that copies the memory at a6 to d0, then adds 48 to d0, then copies a6 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at an offset from a6, then calls another routine, then jumps to another point in the code.
- `compute_scaled_value_and_store`: Calls a character data processing routine, then reads a 16-bit global value into d0 and computes a derived result in d1 by shifting d0 left by 8 bits, subtracting d0 from 10, shifting that difference left by 2, adding the original d0, and incrementing by 1.
- `copy_and_check`: Copies data from a global variable to locations pointed to by a6, then checks if the first byte of the copied data is zero and calls another routine if it is not.
- `frag_lea_move_beq_addq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a5 (advancing a5) to d0, then copies d0 to the memory at a0, then branches if the last result was zero, then adds 1 to a5, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine, then copies 7 to d0, then jumps to another point in the code.
- `frag_move_beq_bsr_rts`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then branches if the last result was zero, then copies a location in the code to d0, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `frag_move_bra_2`: Short code fragment that copies 12 to d0, then jumps to another point in the code.
- `process_input_data`: Loads a byte from a specific offset in the program code, checks if it's zero, and calls other routines based on that condition.
- `frag_move_bra_3`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_bsr_clr_move_asl_bra`: Short code fragment that calls another routine, then clears d0, then copies the memory at a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `modify_byte_values`: Reads bytes from memory locations relative to a pointer, performs bitwise operations on one value, stores the result back to memory, and clears bytes at two different memory locations pointed to by the same pointer.
- `compare_and_validate_data`: Validates data by comparing byte values against a lookup table and checking bit flags, returning when a match is found or the end of data is reached.
- `frag_btst_bne_addq_bra`: Short code fragment that tests bit 7 of d4, then branches if the last result was not zero, then adds 1 to a0, then jumps to another point in the code.
- `validate_and_process_byte_values`: Processes byte values from a lookup table, compares them with input parameters, and returns when a matching condition is met.
- `frag_addq_btst_beq_tst_bne_move_rts`: Short code fragment that adds 1 to a0, then tests bit 7 of d4, then branches if the last result was zero, then adds 1 to d5, then tests d4, then branches if the last result was not zero, then copies 0 to d5, then returns.
- `set_bits_and_read_hardware_registers`: Sets bits 0 through 2 in register d4 using an immediate OR, then reads three 16-bit values from hardware registers at offsets 515, 2316, and 3607 into d0, d2, and d5 respectively via movep instructions.
- `initialize_character_state`: Initializes character state variables including position and flags, clears memory blocks, and updates global tracking variables based on tile collision checks.
- `check_tile_collision`: Tests for collision between a tile and a moving object, updating position and handling boundary conditions based on tile properties.
- `frag_move_lea_addq_bra`: Short code fragment that copies d6 to d3, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies d5 to the memory just below a3 (moving a3 down), then copies 31 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_lea_move_bsr_bra_2`: Short code fragment that loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `initialize_memory_block`: Initializes a memory block by setting bytes to zero, using a loop that decrements a counter until it reaches zero.
- `frag_lea_cmpa_beq_move_rts`: Short code fragment that loads the address of a location in the code into a0, then compares a3 with a0, then branches if the last result was zero, then copies the memory at a3 (advancing a3) to d3, then copies the memory at a3 (advancing a3) to d4, then returns.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies 0 to d3, then copies 0 to d4, then returns.
- `process_character_data_2`: Loads byte values from a sequence, performs arithmetic operations on them, and recursively calls another routine with the computed value.
- `frag_lea_move_cmpi_beq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 32, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_4`: Short code fragment that copies 13 to the memory at a6, then copies 2 to d0, then jumps to another point in the code.
- `frag_movem_bsr_movea_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a location in the code to a0, then restores saved registers from the stack, then adds 4 to a5, then returns.
- `process_input_stream_2`: Reads bytes from a stream, processes them through a lookup table, and stores the results in a buffer until reaching a null terminator or buffer end.
- `process_input_stream`: Reads bytes from a stream, processes them through a lookup table, and stores the results in a buffer until reaching a null terminator or buffer limit.
- `process_input_byte_2`: Processes a byte from an input stream, updates a table based on comparison results, and stores the processed byte in memory.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies a location in the code to d0, then compares d0 with 65535, then branches if the last result was zero, then copies 65535 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `update_and_compare_pointers`: Updates a word value in memory, calls another routine with saved registers, then compares pointers and sets bytes to zero when they match.
- `frag_lea_move_movea_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies a location in the code to a0, then jumps to another point in the code.
- `validate_and_store_input`: Checks if a character value falls within the numeric range 0-9, and stores a formatted byte sequence based on that check.
- `frag_movea_move_bra`: Short code fragment that copies a location in the code to a0, then copies 0 to the memory at a0 (advancing a0), then copies 128 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_clr_movea_bra`: Short code fragment that clears d4, then copies a location in the code to a2, then jumps to another point in the code.
- `advance_and_check`: Increments a counter in a register, compares a memory address with another pointer, branches if the pointer is higher, loads a byte from the pointer into a register, tests specific bits of that byte, and branches based on the results.
- `frag_addq_andi_add_bra`: Short code fragment that adds 1 to a2, then masks d0 with 127, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decode_bitstream_data_2`: Processes bytes from memory, performs bitwise operations, and stores results in a table while managing pointer positions and comparisons.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies 28 to d3.
- `process_input_byte`: Processes a byte from input stream, updates a table based on comparison results, and stores the processed byte in memory.
- `tiny_move_move_rts_2`: Small routine of 3 instructions that copies d0 to d3, then copies 0 to (a3)+, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d0, then returns.
- `validate_character_range`: Validates character codes against multiple range checks and sets a flag based on the results of these comparisons.
- `frag_bsr_move_movea_rts`: Short code fragment that calls another routine, then copies a5 to the stack, then copies a6 to the stack, then calls another routine, then copies the top of the stack to a6, then copies the top of the stack to a5, then returns.
- `decode_bitstream`: Processes bitstream data by reading bytes from a buffer, performing bitwise operations, and decoding values using a lookup table.
- `frag_addq_andi_subq_sub_bpl_rts`: Short code fragment that adds 1 to a2, then masks d0 with 127, then subtracts 1 from d7, then subtracts d0 from d7, then branches if the last result was not negative, then returns.
- `decode_bitstream_data`: Decodes bitstream data by processing bytes from memory, performing bitwise operations, and storing results in a table.
- `frag_asl_move_subq_cmpi_beq_bsr_bra`: Short code fragment that shifts d1 left by 8, then copies the memory at a2 (advancing a2) to d1, then subtracts 1 from d6, then compares d1 with 36736, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_andi_subq_add_cmpi_beq_rt`: Short code fragment that clears d6, then copies the memory at a2 (advancing a2) to d1, then masks d1 with 63, then subtracts 1 from d1, then masks d1 with 63, then adds d1 to d6, then compares d1 with 63, then branches if the last result was zero, then returns.
- `process_input_data_2`: Initializes a global variable to zero, processes input data through bit manipulation and comparisons, updates the global variable based on conditions, calls another routine multiple times, and returns after completing the sequence of operations.
- `update_global_flag`: Updates a global variable to a specific value, then performs a loop that processes data based on comparisons between word values from a structure and a register, modifying a pointer and decrementing a counter until the condition is no longer met.
- `frag_cmpa_bne_move_movea_asl_suba_bra`: Short code fragment that compares a0 with the top of the stack, then branches if the last result was not zero, then copies d1 to d7, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then subtracts a0 from a0, then copies d0 to a0, then jumps to another point in the code.
- `decode_character_sequence`: Reads a sequence of bytes from a buffer, performs arithmetic operations on them, and stores intermediate results in a global variable.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `encode_character_sequence`: Encodes character sequences by applying arithmetic operations to input values and storing the results in memory locations.
- `frag_bsr_cmpi_bcc_bra`: Short code fragment that calls another routine, then compares d0 with 27, then branches if the carry flag is clear, then calls another routine (2 times in a row), then jumps to another point in the code.
- `calculate_memory_offset`: Calculates a memory offset by reading byte values from a structure, combining them into a word, and adding the result to an address.
- `frag_cmpi_bcc_addi_rts`: Short code fragment that compares d0 with 26, then branches if the carry flag is clear, then adds 97 to d0, then returns.
- `frag_bsr_cmpi_bne_lea_move_bra`: Short code fragment that calls another routine, then compares d0 with 16, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `frag_rol_andi_move_bsr_or_ori_rts`: Short code fragment that rotates d0 left by 5, then masks d0 with 224, then copies d0 to the stack, then calls another routine, then masks d0 with 31, then merges the top of the stack into d0, then merges 128 into d0, then returns.
- `frag_cmpi_beq_move_addq_rts`: Short code fragment that compares d4 with 8, then branches if the last result was zero, then copies an indexed entry from a5 to d0, then adds 1 to d4, then returns.
- `process_bit_fields`: Processes bit fields from input data by shifting and masking operations, storing the results in a memory table.
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_btst_bne_move_cmpi_bcs_bsr`: Short code fragment that tests bit 7 of d0, then branches if the last result was not zero, then copies a location in the code to d1, then branches if the last result was not zero, then compares d5 with 6, then branches if the carry flag is set, then copies 0 to the memory at a0, then calls another routine.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `update_global_variables`: Updates global variables based on input byte comparisons and performs conditional operations including bit manipulation and memory writes.
- `frag_cmpi_bne_bsr_move_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then calls another routine, then copies 13 to d0, then jumps to another point in the code.
- `frag_movea_move_lea_rts`: Short code fragment that copies a location in the code to a0, then copies d0 to the memory at a0 (advancing a0), then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `initialize_memory_locations`: Initializes specific memory locations with predefined byte values and then branches to another location in the code.
- `compare_and_update_pointers`: Compares values with thresholds, updates pointers based on comparison results, and modifies global variables accordingly.
- `frag_cmpi_bne_move_beq_bsr_lea_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the last result was zero, then copies 13 to d0, then calls another routine, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then jumps to another point in the code.
- `frag_bsr_lea_addq_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a6 to the stack, then copies d0 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at a6, then copies 2 to d0, then calls another routine, then copies the top of the stack to d0, then copies the top of the stack to a6, then returns.
- `frag_move_movea_adda_lea_rts`: Short code fragment that copies a0 to the stack, then copies 0 to a0, then copies the top of the stack to a0, then copies a fixed memory address to a6, then adds a0 to a6, then loads the address of a location in the code into a5, then copies 8 to d4, then returns.
- `frag_move_beq_movea_rts`: Short code fragment that copies a location in the code to d1, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_beq_bsr_rts_2`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies 63 to d0, then calls another routine, then returns.
- `frag_move_beq_lea_bne_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then branches if the last result was not zero, then copies 1 to the memory at a0, then returns.
- `copy_byte_sequence_2`: Copies a sequence of bytes from one memory location to another, performing bitwise OR operations during the copy process.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 2 to the memory at a0, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then copies 42 to the memory at a5, then copies 2 to d0, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 0 to the memory at a1, then copies 0 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `copy_byte_sequence`: Copies a sequence of bytes from one memory location to another, performing bitwise OR operations during the copy process.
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
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a1 to d1, then copies 1005 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `frag_move_movea_jsr_tst_rts_3`: Short code fragment that copies a1 to d1, then copies 1006 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `setup_io_request_structure`: Initializes an I/O request structure with specific values, calls a library function to lock a resource, and then returns immediately after setting up the data.
- `frag_move_bsr_tst_beq_rts`: Short code fragment that copies 3 to d0, then calls another routine, then tests the memory at a6, then branches if the last result was zero, then returns.
- `handle_input_byte`: Processes an input byte based on its value, performing different actions such as setting flags, updating counters, or handling special control characters, and returns the processed value.
- `execute_io_request`: Executes an I/O request by calling a library function with specific parameters, handles conditional execution based on global variable values, and returns a combined value from two global variables.
- `validate_pointer_range`: Calculates a pointer address by combining values from a global structure, then compares this address against a fixed value and returns early if the address is too high.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 0 to (a6), then returns.
- `handle_input_validation`: Validates input characters by checking if they match specific values and returns early when certain conditions are met, otherwise continues processing input data.
- `process_input_sequence`: Reads a sequence of bytes from memory, counts them until reaching a colon character, then copies the data backward in memory while updating specific bytes at the beginning of the sequence.
- `frag_bsr_tst_beq_move_movea_jsr`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to d1, then copies the memory at a6 to d2, then copies 60 to d3, then copies d1 to the stack, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine.
- `handle_file_operations`: Performs file I/O operations by calling DOS library functions to read, write, or close file handles, and manages error checking for these operations.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `read_file_data`: Reads data from a file handle into a buffer using the dos library's Read function with specific parameters.
- `write_file_data`: Writes data to a file handle using the dos library's Write function with specific parameters and checks for errors.
- `close_file_handle`: Closes a file handle stored in a global variable and clears the handle in the structure pointed to by a6, then returns.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_clr_move_bsr_cmpi_beq_asl_add_bra`: Short code fragment that clears d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then compares d1 with 255, then branches if the last result was zero, then shifts d0 left by 4, then adds d1 to d0, then jumps to another point in the code.
- `convert_ascii_to_digit`: Reads a byte from memory, converts it to a digit value by subtracting 48, then performs additional processing based on character ranges to handle alphanumeric characters.
- `tiny_subi_move_rts`: Small routine of 3 instructions that subtracts 48 from d0, then copies d0 to d1, then returns.
- `frag_movea_move_lsr_bsr`: Short code fragment that copies a0 to a2, then copies a0 to d0, then shifts d0 right by 4 (4 times in a row), then copies d0 to a0, then calls another routine, then copies a2 to a0.
- `frag_move_lsr_bsr`: Short code fragment that copies a0 to d0, then shifts d0 right by 8, then calls another routine, then copies a0 to d0.
- `frag_move_lsr_bsr_andi`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0, then masks d0 with 15.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_andi_cmpi_blt_addi_bra`: Short code fragment that masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 55 to d0, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 48 to d0, then jumps to another point in the code.
- `frag_movem_tst_bne_move_bsr_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `copy_and_subtract`: Copies a value from data register d0 to d2, then loads a long word from a table at offset 758 into d1, and subtracts that value from d2.
- `frag_add_tst_beq_movem_bsr_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_movem_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then copies d0 to the memory at a0 (advancing a0), then copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `load_and_compare`: Loads a long word from a table at offset 758 into d1, then compares it with a value in d0.
- `frag_add_tst_beq_move_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_movem_rts`: Short code fragment that copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `load_input_handler`: Loads a pointer from a table at an offset calculated from a global variable into a register, then stores that pointer to another location in a table.
- `parse_decimal_string`: Reads bytes from memory and validates them as decimal digits, accumulating the numeric value in a register while skipping non-digit characters.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 1 from a0, then returns.
- `process_character_sequence`: Loads a byte from a memory address, checks if it's zero, and if not, calls another routine.
- `process_character_input`: Checks the input character against several predefined values using comparison instructions, branches to different handlers based on matches, and returns immediately if no match is found.
- `process_character_data_3`: Processes character input by updating counters, copying character data between memory locations, and calling other routines to handle character rendering and state management.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares d0 with 32, then branches if the comparison was greater or equal, then copies 46 to d0, then jumps to another point in the code.
- `fill_memory_with_ff`: Loads an address from a global variable, reads a byte from another global location, adds this offset to the loaded address, and fills specific memory locations with the value 255.
- `clear_memory_locations`: Reads an address from a global variable, then clears specific memory locations at fixed offsets from that address by writing zero values to them.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_clr_lea_move_rts`: Short code fragment that clears the memory at a6, then loads the address of a fixed memory address into a0, then clears the memory at a0, then copies 0 to d3, then clears d4, then returns.
- `swap_and_process_characters`: Swaps byte values at consecutive memory locations pointed to by a6 using d3 and d4 as offsets, then calls another routine with the swapped value and continues processing character data.
- `process_input_character`: Processes individual input characters by validating them against specific control codes and performing actions like backspace, delete, or cursor movement.
- `frag_cmp_bcc_move_bsr_addq_rts`: Short code fragment that compares d4 with d3, then branches if the carry flag is clear, then copies an indexed entry from a6 to d0, then calls another routine, then adds 1 to d4, then calls another routine, then returns.
- `decrement_counter_loop`: Decrements a word value in d4 and performs a loop operation that calls another routine until the counter reaches zero.
- `process_input_buffer`: Handles character input processing in a buffer, updating position and content based on input characters including backspace, delete, and escape sequences, then returns.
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
- `frag_suba_bpl_neg_tst_bsr_rts`: Short code fragment that subtracts the memory at an offset from a0 from a7, then branches if the last result was not negative, then negates d0, then tests d1, then branches if the last result was not negative, then negates d1, then calls another routine, then negates d1, then returns.
- `frag_bsr_neg_rts`: Short code fragment that calls another routine, then negates d0, then negates d1, then returns.
- `frag_tst_bpl_neg_bsr_rts`: Short code fragment that tests d1, then branches if the last result was not negative, then negates d1, then calls another routine, then negates d0, then returns.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `create_ext_io`: Allocates a cleared memory block of a given size for an I/O request, marks its type, stores its size and attaches it to a port.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `handle_system_events`: Handles system events by calling library functions for task management and signal processing, returning a boolean result.
- `manage_delay_operations`: Manages delay operations by calling library functions for task synchronization and handling conditional execution based on results.
- `initialize_audio_subsystem`: Initializes audio device resources including I/O requests and message nodes, sets up device configuration parameters, and establishes communication with the audio hardware through a series of library calls and memory allocations.
- `frag_movea_move_addq_clr_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `invoke_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `process_data_and_call_library`: Copies a block of 28 bytes from a global variable to a local stack array, calls another routine, and if the result is non-zero, performs several writes to a structure pointed to by a value derived from the result, calls another routine twice, and calls another routine once.
- `delete_task`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to the memory at a6, then returns.

### Gnome Ranger (1987)(Rainbird)[h DF].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_ori_or_movem_moveq_rts`: Short code fragment that merges 0 into d0 (2 times in a row), then merges d0 into d0, then merges 0 into d0 (2 times in a row), then merges 146 into d0, then restores saved registers from the stack, then loads 0 into d0, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `execute_function_pointer`: Saves registers to the stack, loads a function pointer from memory, and executes it using a jump instruction before returning to the caller.
- `frag_move_movem_rte`: Short code fragment that copies 112 to a fixed memory address, then restores saved registers from the stack (2 times in a row), then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
