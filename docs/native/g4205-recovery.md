# Game 4205 (lancelot (1988)(datasoft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04205). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 48 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 573 of 573 named (15 author symbols), 573 of 573 described (286 by rule, 166 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1882 of 1882 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10242 of 10250 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 670411 |
| code | 36120 |
| data | 109445 |
| padding | 8936 |
| unused | 76288 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Lancelot (1988)(Datasoft).adf:more | 71 | 2097 | 110 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 1498 | 84 |
| Lancelot (1988)(Datasoft).adf:picproc | 11 | 918 | 31 |
| Lancelot (1988)(Datasoft).adf:Menu | 8 | 903 | 38 |
| Lancelot (1988)(Datasoft).adf:game1 | 31 | 4033 | 301 |
| Lancelot (1988)(Datasoft).adf:bootblock | 1 | 100 | 6 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |

## Cases handled

- lancelot (1988)(datasoft)/Lancelot (1988)(Datasoft).adf: file 2 (header 16452 bytes, blocks hold 11472): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- lancelot (1988)(datasoft)/Lancelot (1988)(Datasoft).adf: blocks 2-32 (bytes 1024-16896) outside the filesystem hold data, not code (opcode density 0.007, entropy 6.89)
- lancelot (1988)(datasoft)/Lancelot (1988)(Datasoft).adf: blocks 909-909 (bytes 465408-465920) outside the filesystem hold data, not code (opcode density 0.000, entropy 7.10)
- lancelot (1988)(datasoft)/Lancelot (1988)(Datasoft).adf: blocks 1749-1750 (bytes 895488-896512) outside the filesystem hold data, not code (opcode density 0.000, entropy 0.23)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Lancelot (1988)(Datasoft).adf:more

- `process_cli_startup`: Saves startup arguments, checks for a CLI task via FindTask; if present, copies the command tail into a stack buffer and opens the named file in mode 1005 (read/write), storing its standard input stream at offset 164 of the Task structure.
- `close_streams_and_reply_message`: Calls another routine to obtain a message pointer, then replies to two messages via the library ReplyMsg function if their pointers are non-zero.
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
- `load_pointer_and_test_field`: Loads a pointer from offset 12 of the structure in a6 into a1, then loads the value at that address into a0.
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
- `copy_string_without_length_call`: Loads a destination pointer from offset 8 of the frame into a local variable.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_with_length_limit`: Calls another routine to obtain a base pointer, adds an offset from the argument at offset 8 to form a destination pointer.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `multiply_signed_integers`: Calculates the product of two signed 32-bit integers in d0 and d1 using multiple 16-bit multiplication steps with swap and add operations to produce a 32-bit result.
- `scan_table_entries_for_nonzero_byte`: Creates a stack frame of 8 bytes, stores zero at offset minus 4, then loads that value into a0 and compares it against 480.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `open_file_by_mode_string`: Checks a flag byte at offset 16 of a structure in a0 and calls another routine if set; then reads a mode character from offset 1 of the structure to select between write, read, or append access, parses an optional plus sign for update mode, combines it with binary/text flags from offset 1, and calls a file-open routine with the resulting access flags.
- `open_file_by_mode`: Parses a mode string checking for a plus sign flag, then opens a file via a filesystem call using access modes derived from the first character (w, r, or a) combined with read-write flags and protection bits.
- `open_file_read_write`: Opens a file using the handle at offset 8 of the frame with access mode flags combining read and write (257) and protection bits 420, then stores the result at offset -8.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_read_only`: Opens a file using the handle at offset 8 of the frame with access mode flags derived from a value at offset -12 ORed with zero, then stores the result at offset -8.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_read_write_exclusive`: Opens a file using the handle at offset 8 of the frame with access mode flags combining read, write, and exclusive access (769) and protection bits 420, then stores the result at offset -8.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `initialize_record_from_frame_parameters_2`: Calls a multiplication routine with the longword at frame offset minus 8 and the constant 6, then adds a fixed base address to the result and tests a byte at offset 1 of that address.
- `initialize_record_from_frame_parameters`: Clears the longword at offset 12 of the record pointed to by frame offset 16, stores the byte from frame offset minus 8 into offset 17, copies the value at offset 12 into offset 0, zeroes offsets 4 and 8, then stores the byte from frame offset minus 4 into offset 16.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `scan_table_for_active_slot_and_open_file`: Loops from a zero counter in a local variable while the counter is less than a global limit, calling a multiplication routine each iteration and testing a byte at the returned address; if the byte is nonzero it increments the counter and repeats.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `build_access_flags_open_file`: Computes an Amiga access-mode byte from direction flags stored in the frame, writes it to a hardware register via a computed pointer, then opens a file using the resulting access mode and stores the result.
- `set_access_mode_and_reopen`: Sets an initial access byte to 128 at the pointer stored at offset -12 of the frame, then selects additional flags based on the lower two bits of a value at offset 12: value 2 adds 96, value 1 adds 32, value 0 adds 64, and any other value clears the byte and returns -1.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `conditionally_delete_file_and_set_mode`: Tests bit 1 of the byte at offset 14 of the frame; if set it pushes the longword at frame offset 8 onto the stack and calls a deletion routine, then pops the stack.
- `open_file_with_mode_1005`: Stores the constant 1005 as a file mode on the stack, pushes the filename from frame offset 8, and calls the library Open function.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_into_buffer_checked_2`: Checks that the requested length is non-negative, then calls a table lookup routine to validate an index and obtain a file handle; if the handle is valid it reads into the caller's buffer using that handle and stores the byte count.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_check_error`: Calls the operating system to delete a file given by a pointer argument on the stack, then tests the result.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_via_library_call`: Pushes two filename pointers from frame offsets 12 and 8 onto the stack and calls the library Rename function.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `poll_input_byte_from_global_flag`: Calls another routine, then checks a global pointer; if that pointer is zero, calls yet another routine.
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
- `allocate_buffer_for_stream_record`: Loads the record pointer from frame offset 8 into a0, checks that the longword at offset 18 is zero and that bit 2 of the byte at offset 16 is clear.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_buffered_data_with_status_flags`: Sets bit 0 of the status byte at offset 16 of the record in frame offset 8, saves the longword at offset 18 as a local, then calls a read routine passing the channel index from offset 17, the buffer pointer from offset 12, and the saved length.
- `decrement_count_and_advance_buffer`: Loads the record pointer from frame offset 8 into a0, decrements the longword at offset 4 of the record, and tests the result.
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

- `process_hunk_relocation_table`: Processes an AmigaDOS hunk relocation table by reading segment entries, comparing hunk type codes (HUNK_CODE, HUNK_DATA, HUNK_DATA_SIGNED) to determine segment base addresses, and iterating through 31 relocation entries per hunk to copy or patch values into the loaded program image at computed offsets.

### Disk-Validator

- `initialize_game_state_and_bitmask`: Initializes game state by converting a global value into a decimal digit string, resetting multiple counters and flags in a global structure, and building a bitmask table where each entry stores a bit position, shift mask, and word index derived from a range defined by two global values.

### Ram-Handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `process_entity_message_dispatch`: Loops reading command codes from a message table indexed by offset 200 of the structure in a1, dispatching each code through a function pointer in a5, and allocating new entities via repeated calls with command 212.
- `allocate_entity_and_dispatch_actions_2`: Allocates an entity slot by calling a system function four times with command 212, stores the returned index at offset 192 of the structure, then enters a dispatch loop reading action codes from offset 8 of the entity table and branching to handle each action type.
- `allocate_entity_and_dispatch_actions`: Allocates an entity slot by calling a system function four times with command 212, stores the returned index at offset 192 of the structure in a1, writes that index into a table pointed to by a0 (setting type 2 and a signature constant), then calls two more system functions to obtain values stored at offsets 196 and 200.
- `dispatch_event_handler`: Reads an event code from a table indexed by a value stored at offset 200 of a structure, then dispatches through a jump table via a function pointer in a5.
- `send_two_command_messages`: Reads a value from offset 200 of the structure in a1, loads it with command size 232 into d0 and sends a message via the dispatch pointer in a5 using the table at offset 1924 of the structure in a4.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `draw_two_sprites_and_fall_through`: Reads an index from offset 200 of the structure in a1, uses it to look up two values from tables at offsets 20 and 24 of the structure in a0, then calls through a5 twice with command codes 232 and 216 to draw or position two objects using pointers from offsets 3240 and 196.
- `emit_two_sprites_from_table`: Reads an index from offset 200 of the structure in a1, shifts it left by two, then loads two longwords from table entries at offsets 24 and 20 of the table in a0.
- `draw_four_sprite_columns`: Reads a column index from offset 200 of the structure in a1, multiplies it by four, and uses that as an indexed offset into a table in a0 to load four long values into d1 through d4.
- `load_entity_sprite_and_error`: Reads an entity index from offset 200 of the structure in a1, looks up two pointers from a table indexed by that value via a0, and calls through a5 with function code 216 to load a sprite or graphic resource, storing the result at offset 204.
- `dispatch_event_handler_2`: Reads an event code from offset 8 of a table indexed by a counter at offset 200 of a structure, then branches through a jump table to handle one of many event types (including codes 2, 5, 7-9, 15-19, 21-23, 24, 34, 82, 87, and 1005-1008), calling a function pointer via register a5 for each handler.
- `dispatch_two_command_batches`: Reads a command index from offset 200 of the structure in a1, shifts it left by two for an array index, and loads three four-byte values from offsets 20, 24, and 28 of a table in a0.
- `send_two_display_commands`: Reads an index from offset 200 of the structure in a1, scales it by four, and loads three longwords at offsets 20, 24, and 28 of the table in a0 using that scaled index.
- `emit_two_sprite_draw_calls`: Reads a sprite index from offset 200 of the structure in a1, shifts it left by two for word indexing, then loads three words from offsets 20, 24, and 28 of a table in a0 using that index.
- `draw_two_sprite_frames`: Reads an index from offset 200 of the structure in a1, multiplies it by four, and uses that as an offset into three parallel arrays in a0 (at offsets 20, 24, and 28) to load sprite parameters.
- `dispatch_two_command_handlers`: Reads an index from offset 200 of the structure in a1, scales it by four, and loads three consecutive longwords from tables at offsets 20, 24, and 28 of the table in a0.
- `dispatch_command_table_entry`: Reads an index from offset 200 of a structure in a1, shifts it left by two, and loads a command value from a table at offset 20 of a0.
- `dispatch_event_via_jump_table`: Loads a counter from offset 200 of the structure in a1, scales it by 4, and fetches a longword from offset 20 of the table in a0 indexed by that value.
- `dispatch_event_handler_3`: Reads an event code from a table indexed by a counter at offset 200 of a structure, then dispatches through a jump table via a function pointer in a5.
- `draw_sprite_pair_via_dispatch`: Reads an index from offset 200 of the structure in a1, uses it to look up a pointer from a table at offset 20 of the structure in a0, then calls through the function pointer in a5 twice: first with command 232 and a source address at offset 5932 of a4, then with command 216 using a value from offset 620 of a2 as a parameter and a destination address from offset 196 of a2.
- `allocate_two_d8_resource_blocks`: Checks whether a flag at offset 600 of the structure in a2 is zero; if so, it makes two resource allocation requests for type 216 (one with size -1 and another with size 202) using the handle from offset 200 of the structure in a1 as owner, then branches to another routine.
- `copy_two_field_pairs_via_dispatch`: Reads two longwords from offset 200 of the structure in a1, passing each with constants 232 and 216 as arguments to two indirect calls through a5, setting a4 to offset 5248 of the base in a4 before the first call and to the pointer at offset 196 of the structure in a2 before the second.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_entity_action_code_2`: Reads an action code index from offset 200 of the structure in a1, uses it to look up a value from a table at offset 8 of the structure in a0, then compares that value against constants using sequential branching to dispatch to one of several handler routines.
- `dispatch_entity_action_code`: Compares the action code in d1 against constants 17 through 23 using sequential comparisons, branching to one of several handler routines for each match, and falls through to a default handler if no constant matches.
- `dispatch_low_command_codes`: Compares the command value in d1 against constants 25 through 34, branching to specific handlers for each match (codes 25 and 26 share a handler, code 27 has its own, code 28 another, code 29 another, and codes 31 and above fall through to a default handler).
- `dispatch_high_command_codes`: Compares the command value in d1 against constants 82, 87, 1005, 1006, 1007, and 1008, branching to a corresponding handler for each match, or falls through to a default handler if none match.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `allocate_block_for_entity_field`: Calls through a5 with size 20 using a pointer at offset 2428 from a4, stores the returned value into offset 8 of a1, then computes a pointer by adding offset 24 to a1 and shifting right by 2, storing it into offset 20 of a1.
- `process_entity_with_sprite_check`: Calls function 68 three times with different parameters from the structure in a1, checking sprite data at offset 20 of a1 against a table indexed by a0 between calls.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `allocate_block_from_entity_index`: Copies d3 into d2, reads the longword at offset 4 of a1 into d1, calls through a5 with size 32 using a pointer at offset -1068 from a4, and stores the result into offset 12 of a1.
- `initialize_entity_from_template`: Copies a longword from offset 4 of an indexed entry in the table at a0 to offset 16 of a1, writes -3 into offset 8 of another indexed entry, clears offsets 20 and 28 of the entity entry, stores 8 at offset 24, copies the index at offset 12 of a1 into offset 36 of the parent entry, then returns -1.
- `allocate_entity_with_command_24`: Calls a handler with command 24 using the longword at offset 4 of a1 as input and an a4 adjusted by negative 260, then stores the returned d1 into offset 12 of a1.
- `link_entity_to_parent_slot`: Reads the index at offset 12 of a1, shifts it left by 2, and copies the longword at offset 4 of that indexed entry in a0 into offset 16 of a1.
- `link_entity_to_parent_entry`: Copies a longword from one indexed position in the table at a0 to another indexed position using indices from offsets 16 and 12 of a1, stores 8 at offset 24 and clears offset 28 of the entity entry, then copies the index at offset 12 into offset 36 of the parent entry before returning -1.
- `copy_and_check_entity_fields`: Copies four consecutive longwords from offsets 4, 20, 24, and 28 of an indexed table entry in a0 to offsets 16, 20, 24, and 28 of a1, then tests the value at offset 20 of a1; if nonzero it branches forward, otherwise it sets d1 to zero and branches to the exit.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `compute_entity_span_dimensions`: Computes a width by subtracting the value at offset 24 from offset 32 and adding 1, storing the result at offset 40 of the entity in a1.
- `allocate_entity_slot_or_spawn`: Reads the index at offset 20 of the entity in a1, shifts left by 2, and loads the longword at that table position in a0 into offset 52 of the entity.
- `frag_cmpi_bge_move_bra_2`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `clear_table_slot_and_set_type`: Stores the constant 488 at offset 56 of the entity in a1, then clears the longword at offset 0 of the table slot indexed by offset 52 (shifted left by 2) in a0.
- `advance_entity_index_and_link_table`: Reads the index at offset 20 of the entity in a1, shifts it left by 2, and stores the value from offset 52 of the entity into that slot of the table in a0.
- `set_entity_dimensions_and_compare`: Stores the constant 495 at offset 32 of the entity in a1 and 8 at offset 24, then computes 495 minus 8 plus 1 (488) and stores it at offset 40.
- `initialize_entity_and_call_handler`: Copies the longword at offset 44 into offset 48 of a1, then tests the flag at offset 12; if zero it branches to another routine.
- `advance_entity_and_update_bounds`: Calls a handler with command 64 using a computed address from offsets 20 and 24 of the entity structure, then adds the value at offset 48 to fields at offsets 36, 24, and 28.
- `copy_entity_fields_from_table`: Copies three longwords from an indexed table entry in a0 (at offsets 4, 20, and 24) into offsets 12, 16, and 20 of the entity structure in a1 using an index from d4.
- `advance_entity_position_and_check`: Updates the position at offset 28 of a1 by adding a velocity from the indexed table entry and subtracting 8, copies a new index from offset 0 of that entry into offset 24, loops back if it differs from offset 16; then adjusts another coordinate, tests flags at offsets 8 and 4, and may store 219 into a global variable before returning -1.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `update_entity_position_from_index`: Reads the index at offset 24 of a1, shifts it left by 2, loads the longword at offset 4 of that indexed entry in a0, adds it to the value at offset 32 of a1 plus 1 minus 8, and stores the result into offset 36.
- `store_entity_bounds_and_index`: Stores the value at offset 24 of a1 into offset 20 of an indexed entry in a0, computes a difference between offsets 4 and 32 of a1 plus 8 and stores it at offset 24 of that entry, then copies offset 4 of a1 into offset 28 before returning the value from offset 28 of a1.
- `allocate_entity_and_call_handler`: Computes two values by adding constants 20 and 56 to a1 then shifting right by 2, stores them at offsets 16 and 52 of a1, calls a routine with command 100 using a base from offset 1120 of a4, stores the result at offset 88; if zero it returns 0, otherwise it branches forward.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `query_entity_collision_twice`: Calls a handler with command 120 using values from offsets 52, 4, and 88 of a1 with a4 adjusted by negative 1756, stores the returned d1 into offset 88, then calls the same command again with offsets 52 and 88 and a4 adjusted by negative 1584.
- `copy_global_and_call_entity_handler`: Copies a longword from offset 640 of a2 into offset 100 of a1, then calls a routine with command 120 using values from offsets 12 and 92 of a1 and an adjusted base pointer; stores the result at offset 92 and returns zero if it is zero, otherwise branches forward.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `query_entity_with_command_120`: Calls a handler with command 120 using the longword at offset 16 of a1 as input and a4 adjusted by negative 1440.
- `check_entity_match_and_query`: Compares the longword at offset 88 of a1 against offset 92; if they differ it branches away.
- `copy_entity_and_loop_table_entries`: Calls a routine with command 120, copies data between indexed entries in the table at a0 using indices from offsets 100 and 92 of a1, reads a byte into offset 108, then loops incrementing a counter while it is not greater than that byte, copying bytes from one position to another offset by 36 longwords each iteration.
- `frag_move_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `allocate_entity_slot_and_query`: Computes a value as (a1 plus 20) shifted right by 2 and stores it at offset 16 of a1, then calls a handler with command 64 using a4 adjusted by negative 2180 and stores the result into offset 0 of a1.
- `check_entity_type_and_flag`: Copies a global variable from offset 608 of a2 into offset 8 of a1, indexes the table at a0 by that value, compares the longword at offset 8 of the entry to 2 and tests the flag at offset 12; if both conditions hold it stores 216 into a global variable at offset 620 of a2 then returns zero.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `remove_entity_and_copy_slot`: Reads an index from offset 8 of the structure in a1, decrements a counter at offset 16 of the table in a0 by one, stores it into offsets 52 and 56 of a1, calls through a5 with value 488, then subtracts the incremented stored value from the global at offset 616 of a2.
- `initialize_entity_from_source_slot`: Copies the type longword from offset 8 of the source table entry (indexed by d1 times 4 in a0) to offset 4 of the entity in a1, then compares it against 28; if equal, sets the flag at offset 8 of the entity to all-ones and copies the value at offset 32 of the source to offset 12 of the entity.
- `check_entity_type_byte_threshold`: Tests the longword at offset 8 of a1; if zero it branches away.
- `allocate_entity_and_check_result`: Reads an index from offset 0 of a1, shifts it left by 2, loads a value from offset 28 of the table in a0 into d2, then calls through a5 with size 72 using a pointer at offset -2456 from a4 and stores the result into offset 16 of a1.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `allocate_two_blocks_for_entity`: Tests the longword at offset 8 of a1 and exits if zero.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `allocate_sub_entries_for_entity`: Reads an index from offset 0 of a1, shifts left by 2, and compares the type field at offset 8 of that indexed entry against 34; if not equal it branches away.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `allocate_block_from_table_entry`: Takes the value in d1, shifts it left by 2, copies a longword from offset 20 of the indexed entry in a0 into offset 4 of a1, then calls through a5 with size 20 using a pointer at offset 84 from a4.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `manage_entity_slot_allocation`: A large multi-path routine that first calls through a5 with size 28 using a pointer from offset 168 of a4 and the value at offset 12 of a1.
- `copy_entries_in_loop`: Stores d2 into offset 68 of a1, clears a counter at offset 72 of a1, then loops while that counter does not exceed the value at offset 68.
- `frag_move_jmp`: Short code fragment that copies the memory at a1 to d1, then jumps to the address in a6.

### Lancelot (1988)(Datasoft).adf:picproc

- `parse_command_line_arguments`: Saves the stack pointer, argument count, and argument string pointer into global variables, then obtains the current task via FindTask.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `update_table_entry`: Searches a table for an entry matching a specific value or the entry with the lowest value, then updates that entry with new data from a global variable.
- `update_table_entry_2`: Searches a table for an entry matching a specific value or the entry with the lowest value, then updates that entry with new data from global variables.
- `load_graphics_data_from_file`: Opens a file via the graphics library, reads a 64-byte header followed by two 4-byte values (a row count and a pixel-data size that is right-shifted by 3), then loops over five destination buffer tables reading rows of pixel data in chunks of 40 bytes each, calling a pixel-processing subroutine after every chunk.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to d7, then restores saved registers from the stack, then returns.
- `copy_pixel_data_batch`: Copies pointer and address fields from a global parameter block into two local tables, then iterates up to 2000 times calling a pixel-processing subroutine with bounds checks on shifted and masked values.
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

### Lancelot (1988)(Datasoft).adf:Menu

- `parse_startup_command_arguments`: Saves the stack pointer, argument count, and argument string into global variables, then finds the current task via FindTask.
- `close_library_and_reply_message`: Saves the return address from the stack, switches to a global stack pointer, and calls exec.CloseLibrary on a library handle stored in a global variable.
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

### Lancelot (1988)(Datasoft).adf:game1

- `parse_startup_command_arguments_2`: Saves the stack pointer, argument count, and argument string, then retrieves the current task via FindTask.
- `close_library_and_reply_message_2`: Saves the return address from the stack, switches to a global stack pointer, and calls exec.CloseLibrary on a library handle stored in a global variable.
- `invoke_two_library_functions`: Loads the address at offset 92 from a4 into a0 and calls a function through the library base in a6, then repeats with the same address to call a second function through the same library base before returning.
- `frag_clr_lea_move_jsr_beq_rts_3`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_graphics_data`: Reads pixel data from a structure and copies it into multiple global buffers, then updates several pointers in global variables with addresses of those buffers.
- `update_screen_dimensions`: Reads a word value from a global variable, compares it to 104, and if equal, reads another global variable and branches on its zero status.
- `initialize_game_resources`: Initializes game resource handles and structures including graphics, input devices, and memory blocks.
- `initialize_memory_blocks`: Allocates memory blocks and initializes counters based on available memory, then stores the results in global variables.
- `process_message_queue`: Checks a global flag and if set, copies data to several global variables, then calls library routines to handle message processing.
- `initialize_io_request`: Sets up an I/O request structure by storing a pointer at offset 132, clearing the word at offset 136, storing another pointer at offset 128, and setting the word at offset 142 to 2.
- `frag_move_jsr_addq_moveq_rts`: Short code fragment that copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then returns.
- `swap_buffer_entries`: Copies values between two memory locations based on a counter, then toggles the counter value and reads back the swapped values.
- `setup_display_buffers`: Calls another routine, then pushes pairs of global variable addresses onto the stack and calls four different library functions through indirect jumps to initialize graphics buffer pointers.
- `loop_and_update_parameters`: Enters a loop starting with a counter in d7 initialized to 197, comparing it against 136.
- `update_display_parameters`: Updates display buffer parameters and related graphics settings based on input values from global variables, then calls another routine to finalize the setup process.
- `open_console_device`: Sets up fields in an IO request structure at offset 36 to 132 and offset 40 from a parameter, then calls another routine with the device name "console.device" and zero flags to open it.
- `setup_and_send_io_request`: Sets the command field at offset 28 of the I/O request structure passed in a0 to 2, stores the second argument as the data pointer at offset 36, sets the length field at offset 32 to 1, then pushes the structure pointer and calls another routine (a library stub that dispatches SendIO), returning 0.
- `wait_vpos_transitions`: Loops a counter from zero up to the parameter, and for each iteration waits twice on the vertical reposition register at address a fixed address: first until bits 8–16 equal 256, then until they differ from 256.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `close_device_and_free_resources`: Checks that the parameter at offset 8 is non-zero, then reads a pointer at offset 14 of that structure and frees it via one routine if non-null.
- `open_timer_device`: Attempts to allocate memory for a timer device request, opens the timer.device, and configures the I/O request structure with specific parameters.
- `calculate_io_operations`: Allocates a timer device request structure, stores the value 10 at offset 28, performs fixed-point division of the value at offset 32 by 50, multiplies the value at offset 36 by 20000, adds both results together, and calls another routine with the computed sum before returning it.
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
- `handle_input_event`: Reads an event structure, checks its type byte at offset 4 for value 1 or 2, and processes different codes: for type 1 it tests bit 6 of the word at offset 8 and clears the type if set; for a code equal to 104 (masked with 127) it stores the code into a global variable and clears the type.
- `setup_input_device`: Initializes an input device handler by allocating memory for an I/O request, opening the input.device, setting up event masks, and configuring the device for input operations.
- `setup_and_close_device_resources`: Stores the value 10 at offset 28 and a pointer to a global variable at offset 40 of an I/O request structure obtained from a global pointer, then calls three routines in sequence on that same structure: one to perform I/O, one to close the device, and one to free it.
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
- `process_object_data`: Reads twelve 16-bit entries starting at offset 18 of a global structure, adjusts each by adding an offset from a base table when the value falls in a specific range, and stores the resulting addresses into a pointer table.
- `initialize_state_and_dispatch`: Calls a setup routine, adds 8 to a word at offset 25953 from a4, saves the stack pointer into a global variable, and calls two more subroutines including one through an absolute chip-memory address.
- `frag_move_bmi_andi_asl_lea_movea_jmp`: Short code fragment that copies d7 to d0, then branches if the last result was negative, then masks d0 with 31, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a1, then jumps to the address in a1.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `write_character_with_control_codes`: Computes an offset by subtracting a table address from a5 and calls a subroutine with that value.
- `fill_and_draw_loop`: Reads two bytes from a table to form a word pointer, calls a routine with that pointer, then draws sixteen space characters by calling another routine with the value 32, followed by drawing a carriage return (13).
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
- `dispatch_character_operation_by_opcode`: Reads an opcode byte from d7 and branches based on its range: below 160 it subtracts 128, between 160-191 it subtracts 192, between 192-223 it subtracts 224, and at or above 224 it uses the byte directly.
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
- `walk_linked_list_entries`: Loads a pointer from a global variable, stores it through the pointer in a6, then computes an offset into that structure by combining two bytes at the loaded address and advances the pointer by that amount.
- `frag_lea_move_beq_addq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a5 (advancing a5) to d0, then copies d0 to the memory at a0, then branches if the last result was zero, then adds 1 to a5, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine, then copies 7 to d0, then jumps to another point in the code.
- `frag_move_beq_bsr_rts_2`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then branches if the last result was zero, then copies a location in the code to d0, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `frag_move_bra_2`: Short code fragment that copies 12 to d0, then jumps to another point in the code.
- `process_input_data`: Saves all general-purpose and address registers, reads a byte from a global variable, and if it is zero returns early.
- `frag_move_bra_3`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_bsr_clr_move_asl_bra`: Short code fragment that calls another routine, then clears d0, then copies the memory at a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `read_and_store_byte_values`: Repeatedly calls a helper that returns a pointer in a0, reading bytes from offset 1 of that pointer into registers d7 and d6.
- `search_command_table_entries`: Loads a pointer to a command table from a global variable and iterates through two-byte entries, counting down from a value in d7.
- `frag_btst_bne_addq_bra`: Short code fragment that tests bit 7 of d4, then branches if the last result was not zero, then adds 1 to a0, then jumps to another point in the code.
- `search_command_table_entry`: Loads a pointer to a command table and iterates through its entries, each consisting of a control byte and an argument byte.
- `frag_addq_btst_beq_tst_bne_move_rts`: Short code fragment that adds 1 to a0, then tests bit 7 of d4, then branches if the last result was zero, then adds 1 to d5, then tests d4, then branches if the last result was not zero, then copies 0 to d5, then returns.
- `read_hardware_registers_via_movep`: Sets bits 0-2 in d4 using an immediate OR, then performs three movep operations to read a word from hardware register at offset 515 from a0 into d0, a word from offset 2316 from a2 into d2, and a word from offset 3599 from a5 into d5.
- `process_tile_matching_queue`: Loads a current tile index, a pointer to a 31-entry lookup table, and a destination pointer from global state via a helper routine, then iterates through entries comparing each against the current tile; when a match or zero is found it stores a pair of bytes (tile value and index) into a stack buffer by decrementing the destination pointer, advancing the index counter up to 31.
- `validate_and_store_tile_index`: Loads a byte from a table indexed by d5, masks it with 31, and compares it against the value in d3; if they match or either is zero it branches away, otherwise if d3 equals 31 it replaces d3 with the masked value, then stores the masked byte into a second table at offset d6.
- `frag_move_lea_addq_bra`: Short code fragment that copies d6 to d3, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies d5 to the memory just below a3 (moving a3 down), then copies 31 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_lea_move_bsr_bra_2`: Short code fragment that loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `initialize_memory_block`: Initializes a memory block by setting bytes to zero, using a loop that decrements a counter until it reaches zero.
- `frag_lea_cmpa_beq_move_rts`: Short code fragment that loads the address of a location in the code into a0, then compares a3 with a0, then branches if the last result was zero, then copies the memory at a3 (advancing a3) to d3, then copies the memory at a3 (advancing a3) to d4, then returns.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies 0 to d3, then copies 0 to d4, then returns.
- `read_word_and_resolve_pointer`: Reads two bytes from the buffer in a5, combines them into a 16-bit value, pushes it on the stack, and calls another routine.
- `frag_lea_move_cmpi_beq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 32, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_4`: Short code fragment that copies 13 to the memory at a6, then copies 2 to d0, then jumps to another point in the code.
- `frag_movem_bsr_movea_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a location in the code to a0, then restores saved registers from the stack, then adds 4 to a5, then returns.
- `parse_menu_string_entry`: Initializes a global string pointer from a static address and, if no active entry exists, loads a four-character menu label via a helper routine.
- `parse_selected_menu_entry`: Reads bytes from a source string pointed to by a6, validates each character via a subroutine, and stores valid results into a destination buffer in a2 up to 31 bytes or until a terminator is found, then pads with a space.
- `select_entry_and_fetch_string`: Computes an entry index from d0 by doubling it and optionally adding an offset derived from a global variable, then uses that index into a table in a0 to load a 16-bit pointer into a6 and a 16-bit length into d7.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies a location in the code to d0, then compares d0 with 65535, then branches if the last result was zero, then copies 65535 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `store_value_and_clear_buffer_entry`: Stores the current value of d7 into a global variable, saves registers d3-d7 on the stack, calls a subroutine, then restores them.
- `frag_lea_move_movea_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies a location in the code to a0, then jumps to another point in the code.
- `validate_digit_and_store_buffer`: Checks that a global variable equals minus one and that a byte at a global offset is in the ASCII digit range (48 to 57).
- `frag_movea_move_bra`: Short code fragment that copies a location in the code to a0, then copies 0 to the memory at a0 (advancing a0), then copies 128 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_clr_movea_bra`: Short code fragment that clears d4, then copies a location in the code to a2, then jumps to another point in the code.
- `parse_stream_bytes_in_loop`: Increments a global counter in d4 by 1, then compares the pointer in a2 against a global limit; if a2 exceeds the limit it branches away.
- `frag_addq_andi_add_bra`: Short code fragment that adds 1 to a2, then masks d0 with 127, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `parse_stream_entry_and_write_buffer`: Advances past a byte in the stream pointed to by a2, decrements a counter in d6, reads the next byte, and checks bit 7.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies 28 to d3.
- `process_and_store_bytes_in_loop`: Checks if d3 equals 27 and exits early if so; otherwise masks d3 with 3 to index into a buffer, calls a subroutine, then loops: it compares a6 against a global limit, checks if d0 is below 27, calls another subroutine, stores the result byte into the buffer, and increments the pointer until the limit is reached or d3 equals 27.
- `tiny_move_move_rts_2`: Small routine of 3 instructions that copies d0 to d3, then copies 0 to (a3)+, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d0, then returns.
- `validate_character_range`: Validates character codes against multiple range checks and sets a flag based on the results of these comparisons.
- `frag_bsr_move_movea_rts`: Short code fragment that calls another routine, then copies a5 to the stack, then copies a6 to the stack, then calls another routine, then copies the top of the stack to a6, then copies the top of the stack to a5, then returns.
- `iterate_byte_stream_entries`: Copies d0 into d7 as an entry count, loads a 16-bit offset from bytes 14 and 15 of a structure pointed to by a global pointer to compute a table address in a4, then loops reading bytes from the buffer in a2.
- `frag_addq_andi_subq_sub_bpl_rts`: Short code fragment that adds 1 to a2, then masks d0 with 127, then subtracts 1 from d7, then subtracts d0 from d7, then branches if the last result was not negative, then returns.
- `decode_byte_stream_entries`: Reads bytes from a buffer pointed to by a2, checking bit 7 of each byte to distinguish single-byte entries from two-byte entries.
- `frag_asl_move_subq_cmpi_beq_bsr_bra`: Short code fragment that shifts d1 left by 8, then copies the memory at a2 (advancing a2) to d1, then subtracts 1 from d6, then compares d1 with 36736, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_andi_subq_add_cmpi_beq_rt`: Short code fragment that clears d6, then copies the memory at a2 (advancing a2) to d1, then masks d1 with 63, then subtracts 1 from d1, then masks d1 with 63, then adds d1 to d6, then compares d1 with 63, then branches if the last result was zero, then returns.
- `decode_control_word_flags`: Clears a global flag byte, extracts three flag bits from the upper nibble of d1 (bits 4 through 6) and masks d1 to its low 12 bits.
- `search_table_for_matching_entry`: Checks a global flag and conditionally calls two other routines before entering a loop that walks a 4-byte-per-entry table, comparing a 16-bit value read from offsets 2 and 3 of each entry against a threshold in d1.
- `frag_cmpa_bne_move_movea_asl_suba_bra`: Short code fragment that compares a0 with the top of the stack, then branches if the last result was not zero, then copies d1 to d7, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then subtracts a0 from a0, then copies d0 to a0, then jumps to another point in the code.
- `compute_length_and_call_decoder`: Reads a 16-bit value from bytes 2 and 3 of the structure in a0 (high byte first), subtracts it from d1, and stores the low byte into d7.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `convert_codes_to_characters`: Reads byte codes from another routine, adds 97 to values below 26 to produce lowercase characters stored at a3.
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
- `process_input_key_codes`: Tests a byte in d0 against several special values (126, 32, 13, and range checks) and compares a global variable against three specific values.
- `frag_cmpi_bne_bsr_move_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then calls another routine, then copies 13 to d0, then jumps to another point in the code.
- `frag_movea_move_lea_rts`: Short code fragment that copies a location in the code to a0, then copies d0 to the memory at a0 (advancing a0), then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `initialize_global_state_variables`: Stores zero into a global byte at offset 82 from the program counter, then stores zero, 46, and 78 into three consecutive global bytes at offsets 770, 771, and 772 respectively.
- `compare_and_update_pointers`: Compares values with thresholds, updates pointers based on comparison results, and modifies global variables accordingly.
- `frag_cmpi_bne_move_beq_bsr_lea_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the last result was zero, then copies 13 to d0, then calls another routine, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then jumps to another point in the code.
- `frag_bsr_lea_addq_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a6 to the stack, then copies d0 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at a6, then copies 2 to d0, then calls another routine, then copies the top of the stack to d0, then copies the top of the stack to a6, then returns.
- `frag_move_andi_movea_adda_lea_rts`: Short code fragment that copies d0 to the stack, then copies a0 to d0, then masks d0 with 65535, then copies d0 to a0, then copies the top of the stack to d0, then copies a fixed memory address to a6, then adds a0 to a6, then loads the address of a location in the code into a5, then copies 8 to d4, then returns.
- `frag_move_beq_movea_rts`: Short code fragment that copies a location in the code to d1, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_beq_bsr_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies 63 to d0, then calls another routine, then returns.
- `frag_lea_move_bne_rts`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 to d0, then branches if the last result was not zero, then copies 1 to the memory at a0, then returns.
- `copy_bytes_to_output_buffer_2`: If the input value equals 1, loads a pointer from a global variable and checks whether two consecutive bytes at that address are both zero; if either is nonzero, copies 32 bytes from the source into a buffer via a loop, then stores the output pointer back to a global variable.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 2 to the memory at a0, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then copies 42 to the memory at a5, then copies 2 to d0, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 0 to the memory at a1, then copies 0 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `copy_bytes_to_output_buffer`: Loads a source pointer from a global variable and a destination pointer from another global variable.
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
- `return_immediately_empty`: Does nothing; contains only an rts instruction followed by a second rts.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a1 to d1, then copies 1005 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `frag_move_movea_jsr_tst_rts_3`: Short code fragment that copies a1 to d1, then copies 1006 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `setup_io_request_structure`: Saves registers d0 and a0 through a2 on the stack, loads a global pointer into a1, sets the word at offset 28 of that structure to 3, stores a0 at offset 40, sets offset 36 to -1, then calls a library function via the base in a6 before restoring registers and returning.
- `frag_move_bsr_tst_beq_rts`: Short code fragment that copies 3 to d0, then calls another routine, then tests the memory at a6, then branches if the last result was zero, then returns.
- `dispatch_command_type_byte`: Saves all data and address registers on the stack, pushes a return-address value, then compares the low byte of d0 against 20 distinct command codes (0 through 34) and branches to the corresponding handler for each match; if no code matches it returns without calling any handler.
- `check_flag_and_invoke_handler`: Calls another routine, then checks a global variable for zero and returns early if it is zero.
- `validate_pointer_range`: Calculates a pointer address by combining values from a global structure, then compares this address against a fixed value and returns early if the address is too high.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 0 to (a6), then returns.
- `prompt_user_for_y_n_confirmation`: Calls another routine to read a character in a loop until the input is 'y', 'Y', 'n', or 'N'. On a yes response it loads a global device pointer, calls through its function table at offset negative 210, and returns a value from a global variable; on a no response it calls another routine and returns a masked result with the low byte cleared.
- `format_filename_with_extension`: Checks whether the byte at offset 8 of the structure in a6 is zero; if so, it calls another routine and then measures the length of a null-terminated string starting from a pointer derived from a6.
- `frag_bsr_tst_beq_move_movea_jsr`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to d1, then copies the memory at a6 to d2, then copies 60 to d3, then copies d1 to the stack, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine.
- `manage_file_operations`: Calls a dos library function (index -300) and coordinates with other routines for file operations including reading, writing, closing, and seeking.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `read_file_data`: Calls the dos Read library function to read data from a file into a buffer pointed to by a6, using the file handle in d0.
- `write_file_data`: Calls the dos Write library function to write data from a buffer to a file, computing the byte count as the difference between offset 4 and offset 0 of the structure in a6.
- `close_file_and_seek`: Calls dos Close on the file handle, then performs two dos Seek operations (first to position 1 from end, then to position 0), calls dos Close again, and finally calls a library function at offset -198 before storing results into the structure pointed to by a6.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_clr_move_bsr_cmpi_beq_asl_add_bra`: Short code fragment that clears d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then compares d1 with 255, then branches if the last result was zero, then shifts d0 left by 4, then adds d1 to d0, then jumps to another point in the code.
- `convert_hex_digit_to_value`: Reads a byte from the buffer pointed to by a0, calls a subroutine to subtract 48 and copy the result, then checks whether it falls in the range 48–57 (digit) or 65 and above (uppercase letter).
- `tiny_subi_move_rts`: Small routine of 3 instructions that subtracts 48 from d0, then copies d0 to d1, then returns.
- `frag_movea_move_lsr_bsr`: Short code fragment that copies a0 to a2, then copies a0 to d0, then shifts d0 right by 4 (4 times in a row), then copies d0 to a0, then calls another routine, then copies a2 to a0.
- `frag_move_lsr_bsr`: Short code fragment that copies a0 to d0, then shifts d0 right by 8, then calls another routine, then copies a0 to d0.
- `frag_move_lsr_bsr_andi`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0, then masks d0 with 15.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_andi_cmpi_blt_addi_bra`: Short code fragment that masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 55 to d0, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 48 to d0, then jumps to another point in the code.
- `frag_movem_tst_bne_move_bsr_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `convert_binary_to_decimal_digits`: Copies d0 into d2 and loads a divisor word from a global table at address 1880, then enters a loop that repeatedly subtracts the divisor from d2 while incrementing a digit counter in d0 starting at ASCII zero (48) and setting a flag in d3.
- `frag_add_tst_beq_movem_bsr_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_movem_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then copies d0 to the memory at a0 (advancing a0), then copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `convert_binary_to_decimal_digits_variant`: Performs the same repeated-subtraction conversion as routine R2: copies d0 into d2, loads a divisor from the global table at address 1880, and loops subtracting while incrementing a digit counter in d0 from ASCII zero (48) and setting a flag in d3.
- `frag_add_tst_beq_move_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_movem_rts`: Short code fragment that copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `store_pointer_to_table_entry`: Stores a 16-bit value from the address in a2 into a word-sized table indexed by multiplying a global index in a4 by two and adding it to a base pointer in a5, then returns.
- `parse_decimal_digit_accumulate`: Loops reading bytes from the buffer in a0, validating each is in the ASCII digit range 48–59.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 1 from a0, then returns.
- `process_null_terminated_string_buffer`: Loops reading bytes from a stack-resident buffer pointer, calling another routine for each non-zero byte until a zero terminator is found; after the loop it tests bit 0 of a value and conditionally advances the buffer pointer by one before restoring registers and returning.
- `dispatch_character_input_codes`: Compares d0 against decimal 13, 8, 12, and 20; if d0 is below 20 it branches to call another routine that processes character data, then calls a further routine and sets d0 to decimal 10.
- `process_character_data`: Processes character input by dispatching on the character code: for codes 32 and above it copies 8 bytes from a source table at spaced offsets of 192 into a destination buffer; for code 10 it increments a counter, calls two library functions, and conditionally calls another routine; for code 8 it decrements a counter and calls subroutines; for codes 12 or 13 it resets the counter to zero.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares d0 with 32, then branches if the comparison was greater or equal, then copies 46 to d0, then jumps to another point in the code.
- `fill_memory_with_ff`: Loads an address from a global variable, reads a byte from another global location, adds this offset to the loaded address, and fills specific memory locations with the value 255.
- `clear_memory_locations`: Reads an address from a global variable, then clears specific memory locations at fixed offsets from that address by writing zero values to them.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_clr_lea_move_rts`: Short code fragment that clears the memory at a6, then loads the address of a fixed memory address into a0, then clears the memory at a0, then copies 0 to d3, then clears d4, then returns.
- `insert_byte_into_buffer`: Shifts bytes backward within a table pointed to by a6 starting at index d3 down to index d4, then stores the input byte from d0 into the table at position d4 and increments both counters.
- `process_text_input_loop`: Reads characters in a loop, handling carriage return by null-terminating the text buffer at the current length index and processing remaining buffered input, backspace to shift characters left, delete to advance the cursor, and escape sequences for cursor movement or deletion.
- `frag_cmp_bcc_move_bsr_addq_rts`: Short code fragment that compares d4 with d3, then branches if the carry flag is clear, then copies an indexed entry from a6 to d0, then calls another routine, then adds 1 to d4, then calls another routine, then returns.
- `handle_special_key_input_codes`: Tests a word counter in d4; if non-zero it sends character code 8 via another routine, decrements the counter, and loops back.
- `process_text_input_buffer`: Manages a text input buffer: copies characters into a buffer at a6, handles backspace (code 8), delete (code 12), carriage return (code 13) to confirm the entry, and escape-prefixed arrow keys for cursor movement; calls helper routines to render the display and clear memory when the input is confirmed.
- `frag_suba_cmpa_bcc_adda_rts`: Short code fragment that subtracts a1 from a0, then compares a0 with a fixed memory address, then branches if the carry flag is clear, then subtracts a fixed memory address from a0, then adds a fixed memory address to a0, then returns.
- `frag_movea_bsr_move_lea_subq_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then copies the memory at a0 to d0, then loads the address of a fixed memory address into a0, then subtracts 1 from the memory at a0, then returns.
- `frag_addq_cmpa_bcs_movea_rts`: Short code fragment that adds 1 to a0, then compares a0 with a fixed memory address, then branches if the carry flag is set, then copies a fixed memory address to a0, then returns.
- `frag_movea_move_bsr_lea_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies d0 to the memory at a0, then calls another routine, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1, then loads the address of a fixed memory address into a0, then adds 1 to the memory at a0, then returns.
- `fill_character_data_with_padding`: Loops from an index in d4 up to a limit in d3, calling another routine for each byte read from a table at a6; then fills remaining space up to decimal 80 with spaces (decimal 32) by decrementing a counter, and finally pads the difference between two word values with bytes of value 8 before calling one more routine.
- `convert_lowercase_to_uppercase`: Tests the byte in d0 against the ASCII range 97 to 122 and subtracts 32 when it is a lowercase letter, returning the converted byte.
- `frag_cmpi_bcs_bhi_addi_rts_bsr_move`: Short code fragment that compares d0 with 65, then branches if the carry flag is set, then compares d0 with 90, then branches if the comparison was higher (unsigned), then adds 32 to d0, then returns, then calls another routine, then copies d0 to the memory at a6, then returns.
- `initialize_io_operation`: Calls a subroutine, then invokes a library function at offset -372 through a pointer.
- `frag_bra_move_jsr_addq_rts`: Short code fragment that jumps to another point in the code, then copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then copies 1 to a fixed memory address, then returns.
- `frag_move_jsr_addq_clr_rts_tst_bne_bsr`: Short code fragment that copies 0 to the stack, then calls another routine, then adds 4 to a7, then clears a fixed memory address, then returns, then tests a fixed memory address, then branches if the last result was not zero, then calls another routine, then returns.
- `frag_jmp_15`: Short code fragment that jumps to another point in the code (3 times in a row).
- `frag_tst_bpl_neg_bsr_rts`: Short code fragment that tests d0, then branches if the last result was not negative, then negates d0, then tests d1, then branches if the last result was not negative, then negates d1, then calls another routine, then negates d1, then returns.
- `frag_bsr_neg_rts`: Short code fragment that calls another routine, then negates d0, then negates d1, then returns.
- `frag_tst_bpl_neg_bsr_rts_2`: Short code fragment that tests d1, then branches if the last result was not negative, then negates d1, then calls another routine, then negates d0, then returns.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `create_ext_io`: Allocates a cleared memory block of a given size for an I/O request, marks its type, stores its size and attaches it to a port.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `handle_system_events`: Handles system events by calling library functions for task management and signal processing, returning a boolean result.
- `manage_delay_operations`: Manages delay operations by calling library functions for task synchronization and handling conditional execution based on results.
- `initialize_audio_subsystem`: Initializes audio device resources including I/O requests and message nodes, sets up device configuration parameters, and establishes communication with the audio hardware through a series of library calls and memory allocations.
- `frag_movea_move_addq_clr_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `format_string_and_checksum_buffer`: Calls RawDoFmt via the exec library to format a string into a 140-byte stack buffer using a character-copying callback, then computes a rolling checksum over the buffer bytes until a null terminator.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `process_data_and_call_library`: Copies a block of 28 bytes from a global variable to a local stack array, calls another routine, and if the result is non-zero, performs several writes to a structure pointed to by a value derived from the result, calls another routine twice, and calls another routine once.
- `delete_task`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to the memory at a6, then returns.

### Lancelot (1988)(Datasoft).adf:bootblock

- `frag_lea_movea_move_dbra_jmp`: Short code fragment that loads the address of a location in the code into a0, then copies an address to a1, then copies 980 to d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then jumps to another point in the code.
- `boot_loads_libraries_and_copies_tables`: Opens a library by name from a data table, allocates memory for it, loads two more libraries and copies their code segments into chip RAM at fixed addresses, then iterates over a copy-table to blit entries.
- `frag_movea_jsr_move_rts`: Short code fragment that copies an address to a1, then calls another routine, then copies d2 to d0, then calls another routine, then returns.
- `disable_interrupts_and_clear_kickstart`: Disables all custom interrupts by writing 32767 to INTENA, sets a global variable to an address, and issues a supervisor trap.
- `frag_movem_movea_lea_jsr_tst_beq_moveq`: Short code fragment that restores saved registers from the stack, then copies a fixed memory address to a6, then loads the address of a location in the code into a1, then calls another routine, then copies d0 to a0, then tests d0, then branches if the last result was zero, then copies the memory at an offset from a0 to a0, then loads 0 into d0, then returns.
- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.
