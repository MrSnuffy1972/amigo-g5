# Game 6306 (knight orc (1987)(firebird)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06306). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 49 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 20 raw-word lines |
| Functions named and described | pass, 532 of 532 named (15 author symbols), 532 of 532 described (274 by rule, 162 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1882 of 1882 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 9274 of 9282 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 597845 |
| code | 32832 |
| data | 178280 |
| padding | 8787 |
| unused | 83456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Knight Orc (1987)(Firebird).adf:more | 71 | 2097 | 110 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 639 | 49 |
| Knight Orc (1987)(Firebird).adf:picproc | 11 | 918 | 31 |
| Knight Orc (1987)(Firebird).adf:menu | 8 | 903 | 38 |
| Knight Orc (1987)(Firebird).adf:game1 | 31 | 4014 | 300 |
| Knight Orc (1987)(Firebird).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |

## Cases handled

- knight orc (1987)(firebird)/Knight Orc (1987)(Firebird).adf:16: high-entropy data file (7.77 bits/byte), classified as packed data
- knight orc (1987)(firebird)/Knight Orc (1987)(Firebird).adf:19: high-entropy data file (7.71 bits/byte), classified as packed data
- knight orc (1987)(firebird)/Knight Orc (1987)(Firebird).adf:20: high-entropy data file (7.76 bits/byte), classified as packed data
- knight orc (1987)(firebird)/Knight Orc (1987)(Firebird).adf:24: high-entropy data file (7.74 bits/byte), classified as packed data
- knight orc (1987)(firebird)/Knight Orc (1987)(Firebird).adf:28: high-entropy data file (7.69 bits/byte), classified as packed data
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Knight Orc (1987)(Firebird).adf:more

- `process_startup_arguments`: Saves incoming registers d0 and a0, loads the ExecBase pointer, and checks the current task's input argument length.
- `close_message_and_restore_state`: Calls another routine to obtain a pointer, then replies to two messages via the exec library if their pointers are non-null, calls Forbid, and frees a linked list of memory blocks.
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
- `copy_field_and_test_pointer`: Loads a pointer from offset 12 of the structure in a6 into a1, then loads a pointer from the address stored at a1 into a0.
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
- `copy_bytes_until_null_terminator`: Loads a destination pointer from offset 8 of the frame into a local variable.
- `frag_movea_clr_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `copy_string_to_offset`: Calls a helper with the first argument to find an offset, then copies a NUL-terminated string from the second argument to that offset in memory, and returns the first argument.
- `copy_string_with_length_limit`: Calls another routine to get a byte count, then advances a source pointer by that count and saves it on the stack.
- `frag_movea_clr_move_unlk_rts_2`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers passed in d0 and d1 using multiple 16-bit multiplication and addition steps to produce a 32-bit result.
- `scan_table_entries_for_flag`: Walks through a table by incrementing an offset by 24 each iteration, reading a byte at offset 16 of each entry.
- `frag_movea_cmpa_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then compares a0 with 480, then branches if the last result was not zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_bsr_lea_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to the stack (3 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then removes the stack frame held in a6, then returns.
- `open_file_with_mode_parsing`: Checks a mode character at offset 16 of a parameter structure, calls another routine if nonzero, then reads the file access mode from byte 1 of the structure; it compares against 'b' (binary), 'a' (append), and other values to set flags including a global variable or zero, checks for a '+' suffix for read-write access, and branches accordingly to open the file with appropriate access flags via another routine.
- `open_file_by_mode_char`: Reads a mode character ('w', 'r', or 'a') from a parameter pointer and checks for a '+' suffix to determine access flags, then calls an open routine with those flags.
- `open_file_with_flags`: Reads a value from the stack, ORs it with 1 then with 256 to form access flags, pushes a size of 420 and those flags along with a file pointer from offset 8 of a6 onto the stack, calls another routine to open or create the file, stores the result at offset -8 of a6, and if the result is negative one it returns zero after unwinding.
- `frag_moveq_move_clr_jsr_lea_tst_beq_bra`: Short code fragment that loads 2 into d0, then copies d0 to the stack, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_readonly`: Reads a stored value from offset -12 of a6 into d1, ORs it with zero to form access flags, pushes those flags and a file pointer from offset 8 of a6 onto the stack, calls another routine to open the file, stores the result at offset -8 of a6, and if the result is negative one it returns zero after unwinding.
- `frag_tst_beq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_beq_moveq_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then loads 2 into d0, then jumps to another point in the code.
- `open_file_via_dos_packet`: Builds a DOS packet on the stack with command code 264, a mode value derived by OR-ing a local variable at offset -12 of the frame with 769, and a pointer from offset 8 of the frame, then calls another routine to execute it.
- `frag_tst_beq_move_bra_2`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then copies 128 to d0, then jumps to another point in the code.
- `frag_moveq_move_bra_3`: Short code fragment that loads 2 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_initialize_stream_record`: Calls another routine with index 6 to obtain a pointer, adds a fixed offset and tests a byte flag; if the flag is zero it branches away, otherwise it sets bit 2 of a status byte at offset -1 from a6.
- `clear_stream_record_fields`: Clears the count word at offset 12 of the record pointed to by a6+16, stores a byte from a local variable into offset 17, copies the value at offset 12 into the first longword, zeroes offsets 4 and 8, stores another byte from a local variable into offset 16, and returns the record pointer in d0.
- `clear_object_links`: Calls one routine with the object when flag bit two is set, then clears its two pointer fields and flag byte, and finally passes a byte from the object to another routine.
- `lookup_open_table_entry`: Checks that an index lies within the table bounds and that the top bit of the entry's flag byte is set.
- `find_free_slot_and_open_file`: Loops from a local counter initialized to zero up to a global limit, calling another routine with index 6 each iteration and checking whether the byte at offset 1 of the returned pointer is nonzero; if all slots are occupied it exits.
- `frag_move_cmp_bne_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then compares d0 with a fixed memory address, then branches if the last result was not zero, then loads 24 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `build_file_mode_and_open`: Looks up a table entry via a helper routine, toggles bit 15 of a frame field at offset 12 based on a global flag, and writes an initial mode byte of 128 through a pointer stored at offset -12.
- `set_file_mode_and_open`: Stores 128 as the initial mode byte through a pointer at offset -12 of the frame, then reads a two-bit field from offset 12 to select a branch: value 2 adds bits 96, value 1 adds bits 32, and value 0 sets bit 64 on the existing mode byte.
- `frag_btst_beq_moveq_bra`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra`: Short code fragment that loads 0 into d0, then merges 32 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_btst_beq_moveq_bra_2`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then loads 8 into d0, then jumps to another point in the code.
- `frag_moveq_ori_movea_move_or_bra_2`: Short code fragment that loads 0 into d0, then merges 96 into d0, then loads 0 into d1, then copies the memory at an offset from a6 to a0, then copies the memory at a0 to d1, then merges d0 into d1, then copies d1 to the memory at a0, then jumps to another point in the code.
- `frag_movea_clr_moveq_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then clears the memory at a0, then loads 22 into d0, then copies d0 to a fixed memory address, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `conditionally_delete_and_open_file`: Tests bit 1 at offset 14 of the frame; if clear it branches ahead.
- `open_file_with_mode_1005`: Calls the Open library function with mode 1005 (1005) on a filename from the caller's frame, storing the resulting handle at offset 2 of a structure.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_from_open_table_entry`: Checks that the index at offset 16 is non-negative, looks up the corresponding open-table entry via another routine, then reads into a caller-supplied buffer.
- `read_into_buffer_checked`: Calls a read library routine on the stored handle with the caller's buffer and length, and keeps the byte count.
- `write_to_handle_checked`: Obtains a file handle and, when its flag bit is set, seeks to the end before writing the buffer.
- `seek_file_with_offset_table`: Obtains a file handle and, for an index below three, seeks to an offset taken from a global table, records any I/O error, then seeks back to the start and returns the result.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_check_result`: Calls the DOS delete-file function with a filename pointer passed on the stack, then tests the result.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_between_paths`: Calls the Rename library function with old and new filenames from the caller's frame.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `read_byte_from_file_handle`: Calls another routine, then if a global pointer is null calls a sub-routine.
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
- `allocate_buffer_for_stream_read`: Checks whether the stream at offset 8 of the frame already has a buffer or bit 2 set in its flags.
- `frag_movea_move_btst_beq_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 2 of d0, then branches if the last result was zero, then loads 1 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_move_btst_beq_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then tests bit 1 of d0, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `read_buffered_data_with_refill`: Sets bit 0 of a status byte at offset 16 of the structure pointed to by frame offset 8, then calls another routine passing the buffer pointer from offset 12, a type byte from offset 17, and a count from offset 18.
- `decrement_count_and_peek_byte`: Decrements the count at offset 4 of the structure pointed to by frame offset 8.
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

- `process_hunk_relocation_entries`: Processes Amiga hunk relocation entries by reading type codes from a hunk header table, dispatching on values such as 82 (absolute short), 87 (PC-relative long), and 1001/1002 (call/memory reference) to patch target addresses in the loaded code.

### Disk-Validator

- `initialize_game_state`: Initializes game state variables including counters at offsets 700, 684, and various flags.

### Ram-Handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `dispatch_dos_command_requests`: Initializes two DOS objects via system call command 212 with type 2 and fourcc 'DOS', then enters a dispatch loop that reads a command code from offset 8 of the first object's slot and branches on it (codes 0, 2, 5, 7, 8, 9, 15, 16, 17, 18, 19, 21, 22, etc.), calling sub-routines for each command type and looping back until no more commands remain.
- `allocate_dos_object_and_dispatch_2`: Allocates two DOS objects via system call command 212, initializes each with type 2 and the fourcc 'DOS', stores their indices at offsets in a shared table, then enters a dispatch loop that reads a command code from offset 200 of the message structure and branches to handle it (codes up to decimal 87), looping back after each handled command.
- `allocate_dos_object_and_dispatch`: Allocates two DOS objects via system calls (command 212), initializes each with type 2 and the fourcc 'DOS', stores their indices at offsets 192 and 200 of the structure in a1, then branches to a dispatch routine that reads the command type from offset 200 and executes the corresponding handler.
- `dispatch_event_handler_loop`: Reads an event code from a table indexed by a value stored at offset 200 of a structure, then dispatches through a jump table via a function pointer in a5, handling codes from 2 up to 1006 with various sub-calls.
- `dispatch_event_handler`: Reads an event code from a table indexed by a value stored at offset 200 of a structure, then branches through a large switch to invoke one or more function pointers via a5 for each recognized event code.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `draw_two_ui_elements`: Reads an index from offset 200 of the structure in a1, uses it to look up two values from tables at offsets 24 and 20 of the structure in a0, then calls through a5 twice with command codes 232 and 216 respectively, setting up pointer arguments from offsets 3240 and 196 of structures in a4 and a2.
- `dispatch_two_object_commands`: Reads an index from offset 200 of the structure in a1, uses it to look up two values from tables at offsets 20 and 24 of the structure in a0 (scaled by four), then calls through a5 twice: first with command code 232 using a pointer derived from offset 2332 of a4, then with command code 216 passing the second looked-up value as d2 and the first as d1 with a base from offset 196 of a2.
- `copy_four_table_entries_draw`: Reads a 32-bit index from offset 200 of the structure in a1, multiplies it by four, then copies four consecutive longwords from the table at a0 (at offsets 20, 24, 28, and 32 relative to that scaled index) into d1 through d4.
- `process_object_event_type`: Reads an event type from a table indexed by a counter at offset 200 of the structure in a1, then dispatches through a series of conditional branches to handle different event types (values 2, 5, 7-9, 15-18, 19-23, 24, 34, 82, 87, and several near 1006).
- `invoke_two_dispatch_callbacks`: Reads a value from offset 200 of the structure in a1, loads it into d1 and d2, then makes two indirect calls through the function pointer in a5 with command codes 232 and 216 respectively, passing the structure pointer from offsets 140 and 196 of the structure in a2 as the fourth argument in a4.
- `allocate_two_object_slots`: Reads an index from offset 200 of the structure in a1, shifts it left by two, then loads three four-byte values from offsets 20, 24 and 28 of a table in a0 using that shifted index.
- `draw_two_object_sprites`: Reads an index from offset 200 of the structure in a1, shifts it left by two, and loads three four-byte values from offsets 20, 24 and 28 of a table indexed by that value in a0.
- `process_sprite_command_entry`: Reads a command index from offset 200 of the structure in a1, uses it as an index into three parallel tables at offsets 20, 24, and 28 of the table in a0 to load parameters into d1, d2, and d3, then calls through a5 with function code 232 using data from offset 3636 of a4.
- `draw_two_object_sprites_2`: Reads an index from offset 200 of the structure in a1, multiplies it by four, and loads three consecutive longwords at offsets 20, 24, and 28 of the table in a0 into d1, d2, and d3.
- `allocate_two_object_slots_2`: Reads an index from offset 200 of the structure in a1, multiplies it by four, and loads three consecutive longwords from table entries at offsets 20, 24, and 28 (indexed by that value) from the table in a0.
- `dispatch_command_table_entry`: Reads an index from offset 200 of the structure in a1, uses it to look up a command code from a table at a0, then dispatches through a large switch on that code.
- `dispatch_event_and_store_result`: Reads a long from offset 200 of the structure in a1, scales it by 4, and uses it as an index into a table at offset 20 of a0 to load a handler address.
- `dispatch_event_handler_2`: Reads an event code from offset 8 of a table indexed by a value at offset 200 of a structure, then branches through a large jump table to handle different event types (codes 2, 5, 7-9, 15-23, 25-29, 34, 82, 87, and 1005-1008).
- `dispatch_object_command`: Reads an object index from offset 200 of the structure in a1, looks up a command code from a table at offset 20 of the structure in a0 using that index scaled by four, then calls through a5 with function code 232 passing a pointer to offset 5932 of a4.
- `allocate_two_d8_resources`: Checks whether a flag at offset 600 of the structure in a2 is zero; if so, sets d3 to 0 and d2 to -1, loads a pointer from offset 200 of a1 into d1, and calls through a5 with command 216 twice (first using the pointer at offset 196 of a2 as a4, then the pointer at offset 336).
- `dispatch_two_subroutine_calls`: Reads a value from offset 200 of the structure in a1, passes it along with constant 232 as arguments through a function pointer in a5, then repeats the same read with constant 216 after loading a different base pointer from offset 196 of the structure in a2 into a4, and branches onward.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_object_command_type`: Reads an index from offset 200 of the structure in a1, uses it to look up a command type value from a table at offset 8 of the structure in a0, then branches through a linear chain of comparisons against constants (2, 5, 7, 8, 9, 15, 16–23, 24–34, and several larger values) to dispatch to different handler routines.
- `dispatch_command_type_switch`: Compares the command type in d1 against constants 17 through 23 using a linear chain of comparisons, branching to different handler routines for each matched value; falls through to a default handler if no match is found.
- `dispatch_command_code_range`: Compares the command code in d1 against constants 25 through 34, branching to different handlers for each matched value; codes below 25 or at or above 34 fall through to a default handler.
- `dispatch_command_code_value`: Compares the command code value in d1 against constants 82, 87, 1005, 1006, 1007 and 1008, branching to a corresponding handler for each match, or falls through to a default handler.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `query_two_fields_via_handler`: Calls a routine through a5 with function code 24 using the value at offset 8 of the structure in a1 and the base at offset 428 of a2, storing the result at offset 12; if zero it forces offset 12 to 1.
- `check_counter_and_load_entry`: Adds 1 to the value at offset 12 of the structure in a1 and compares it with the long at offset 16; if they differ it branches forward.
- `frag_move_lsl_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_move_bra_5`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_field_and_invoke_handler`: Copies the long at offset 16 of the structure in a1 to offset 12, loads offsets 8 and 0 into d2 and d1, then calls a routine through a5 with function code 32.
- `frag_move_bra_6`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then jumps to another point in the code.
- `read_byte_and_validate_range`: Shifts d1 left by 2 to form an index, reads a byte from the table in a0 at that index into d3, stores it at offset 4 of the structure in a1, and writes 210 to a global variable at offset 620 of a2.
- `read_character_codes_in_loop`: Copies the long at offset 4 to offset 8, then loops starting with counter 1 stored at offset 12.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d1, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_pointer_chain_to_zero`: Loads the long at offset 4 of the structure in a1, shifts it left by 2, and reads a long from the table in a0 at that index back into offset 4.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to the address in a6.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_add_lsr_bra`: Short code fragment that copies 600 to d1, then adds a2 to d1, then shifts d1 right by 2, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_chain_with_validation`: Loads the long at offset 4, shifts left by 2, reads from the table in a0 back into offset 4, then checks if that entry is zero.
- `copy_table_entry_by_index`: Reads the long at offset 0 of the structure in a1, shifts it left by 2 for an index, reads the long at offset 4 and shifts it left by 2 for a second index, then copies the long from the first indexed position in the table at a0 to the second indexed position.

### Knight Orc (1987)(Firebird).adf:picproc

- `parse_command_line_and_open_file`: Parses a command-line argument string into a null-terminated argv-style array of pointers, then opens the resulting filename via the DOS library with read access (mode 1005) and stores the file handle in three global variables.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `update_entry_and_copy_bitmaps`: Checks a global count and returns if zero, otherwise increments a global counter and searches through a table of pointers for an entry whose first word matches d0.
- `update_or_insert_table_entry`: Searches through a table of entries for one whose key matches a global value; if found, updates its secondary field and returns.
- `load_pic_files_into_buffers`: Opens a picture file, reads a 64-byte header followed by two 4-byte size fields, then loops over five destination buffer bases reading rows of 40 bytes each into chip memory at computed offsets, calling a blit subroutine after each row and yielding to other tasks between buffers.
- `frag_movem_movea_move_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a0, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to d7, then restores saved registers from the stack, then returns.
- `copy_bitmaps_and_call_blitter`: Saves all registers, copies three long values from globals into a local buffer and assigns five more global pointers to registers, then initializes d0 to 6912 as a bit pattern.
- `update_pixel_bit_patterns`: Computes a pixel offset from d1 and d2, derives a nibble mask (high or low) based on the least significant bit of d2, then for each of several source-destination buffer pairs performs a bitwise merge: clears the masked bits in the destination byte and ORs in the masked source byte at offsets 0, 40, 80, and 120 within each row.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies 1005 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then tests d0, then returns.
- `convert_number_to_string`: Converts the numeric value in d0 into a decimal string representation by repeatedly dividing against a table of place values, storing digit characters at the buffer pointed to by a0 and terminating with a null byte.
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
- `process_graphics_data`: Opens a picture file into buffers, copies fourteen longwords and two words from the loaded structure into global variables at offsets 0 through 50, then loops over picture entries: for each entry it copies eighty bytes from a source pointer into a buffer starting at offset 60 in the data segment, reads a word at offset 24 of the entry, frees the entry, and continues until that word equals two.
- `initialize_graphics_subsystems`: Calls a library function five times sequentially, each time passing one of five global pointers (at offsets 20, 24, 28, 32, and 36 from a base in d5) along with the constant value 8000 and a zero argument.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.

### Knight Orc (1987)(Firebird).adf:menu

- `parse_startup_arguments`: Saves the stack pointer, argument count, and argument string pointer into global variables, then finds the current task via FindTask.
- `close_library_and_reply_message`: Calls exec.CloseLibrary on a library pointer stored in a global variable, then if a message pointer is also non-null calls exec.Forbid followed by exec.ReplyMsg to return that message, and restores the stack frame.
- `frag_lea_jsr_rts_3`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts_2`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `frag_clr_jsr_addq_move_movea_adda_rts`: Short code fragment that clears the stack, then calls another routine, then adds 4 to a7, then copies d0 to a fixed memory address, then copies d0 to a0, then adds 92 to a0, then copies a0 to a fixed memory address, then returns.
- `initialize_menu_system`: Loads two string resources, extracts a display flag from a structure field and stores it in a global variable, then configures menu-related data structures with screen dimensions (640 pixels wide, 200 or 254 pixels tall depending on the flag) and color values.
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

### Knight Orc (1987)(Firebird).adf:game1

- `parse_cli_arguments_and_open_file`: Saves the startup stack pointer, argument count, and argument vector into global variables, stores the ExecBase pointer, then calls FindTask for the current task.
- `close_library_and_reply_message_2`: Calls exec.CloseLibrary on a library pointer stored in a global variable, then if a message pointer is also non-null calls exec.Forbid followed by exec.ReplyMsg to return that message, and restores the stack frame.
- `call_two_library_functions`: Loads the address at offset 92 from a4 into a0 and calls a function via a library vector at negative offset 384 from a6, then loads the same address again and calls another function via the vector at negative offset 372.
- `frag_clr_lea_move_jsr_beq_rts_3`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `initialize_graphics_data`: Reads pixel data from a loaded picture structure (accessed via two pointer dereferences through the argument) and copies multiple byte blocks of sizes 17, 39, 39, 11, 11, 39, 39, 99, and 99 into separate global buffers at fixed offsets.
- `update_display_dimension_from_structure`: Reads a word from a global variable and compares it to 104, then checks another global byte for zero; if both conditions pass, it loads a structure pointer from a global variable, adds the sign-extended words at offsets 6 and 12 of that structure, subtracts 2, stores the result in a global variable, and calls another routine with that value.
- `initialize_game_resources`: Initializes game resource handles and structures including graphics, input devices, and memory blocks.
- `initialize_memory_blocks`: Allocates memory blocks and initializes counters based on available memory, then stores the results in global variables.
- `process_message_queue`: Checks a global flag and if set, copies data to several global variables, then calls library routines to handle message processing.
- `initialize_device_and_load_resources`: Checks a global flag and conditionally calls another routine with two pointers, then stores device-related pointers into an I/O request structure at offsets 80, 84, and 8E, clears a status word, and calls multiple subroutines to lock segments, allocate memory, and configure resources.
- `frag_move_jsr_addq_moveq_rts`: Short code fragment that copies a fixed memory address to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then returns.
- `swap_buffer_entries`: Copies values between two memory locations based on a counter, then toggles the counter value and reads back the swapped values.
- `setup_display_buffers`: Calls a local subroutine to swap buffer entries, then pushes addresses of two global variables and a third global variable onto the stack and calls three library stubs through offsets minus 210, minus 216, and minus 222 of a library base.
- `loop_clamp_and_store_minimum`: Initializes a counter to 197 and enters a loop that decrements it by 1 each iteration, calling another routine with the current value while it is greater than 136; after the loop exits, it stores the value 136 into two separate global variables.
- `update_display_parameters`: Clamps an input value between zero and a global limit, then stores it into a global variable.
- `open_console_device`: Sets up device structure fields with specific values, opens a console device using a library call, and copies results to another structure.
- `setup_io_request`: Configures an I/O request structure with specific values, calls a library routine to send the I/O operation, and returns immediately.
- `wait_for_vertical_blank`: Loops for a given number of iterations, each iteration waiting until the vertical beam position field (bits 0-8 after an 8-bit right shift of the value read from the hardware pointer stored at offset -4 of the stack frame) leaves line 256 and then returns to line 256, producing a delay synchronized to the display refresh.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `close_device_and_free`: Checks if a pointer is valid, frees memory using one routine, closes a device with another routine, and then frees more memory using a third routine.
- `open_timer_device`: Allocates 40 bytes of memory for an I/O request block using the caller's pointer argument; if allocation fails it returns zero.
- `compute_timer_delay_and_send`: Allocates an I/O request block via a helper routine, returning -1 on failure; otherwise sets command 10 at offset 28 of the request and submits it through an external handler.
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
- `setup_input_device`: Clears a global word at offset 74, allocates memory for an I/O request block, and on failure reports error -1 and frees the block.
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
- `resolve_entity_pointers_from_structure`: Calls a subroutine, stores a pointer from a global variable into a fixed memory location and calls another routine with value 6 in d0.
- `parse_and_resolve_address_table`: Processes a data block by calling another routine with mode 6 in a loop until a status byte becomes zero, then iterates 12 times reading 16-bit offsets from the data block at offset 18 to resolve addresses against a base table or the data block itself.
- `initialize_entity_state_and_dispatch`: Calls a subroutine, advances a 16-bit field at offset 25953 of the structure in a4 by 8, saves the stack pointer into a global variable, and calls two more subroutines.
- `frag_move_bmi_andi_asl_lea_movea_jmp`: Short code fragment that copies d7 to d0, then branches if the last result was negative, then masks d0 with 31, then shifts d0 left by 2, then loads the address of a fixed memory address into a0, then copies an indexed entry from a0 to a1, then jumps to the address in a1.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `emit_space_byte_and_call_helpers`: Computes an offset by subtracting a global pointer from the value in a5 into a0, then calls a routine with that pointer.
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
- `dispatch_opcode_to_table_entry`: Reads an opcode byte from d7, masks it to 8 bits, compares against thresholds 224, 192, and 160 to select one of four handler paths, indexes into a table by the adjusted opcode shifted left by 2, calls a helper routine to resolve a target address in a4, and then reads or writes a byte between the table entry and the resolved address depending on the opcode range.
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
- `frag_move_bra_4`: Short code fragment that copies 1 to the memory at a6, then copies the top of the stack to d0, then jumps to another point in the code.
- `frag_move_addi_lea_bsr_bra`: Short code fragment that copies the memory at a6 to d0, then adds 48 to d0, then copies a6 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at an offset from a6, then calls initialize_entity_state_and_dispatch, then jumps to another point in the code.
- `compute_scaled_value_and_store`: Calls a dispatch routine, then reads a 16-bit global value into d0 and computes a derived result in d1 by shifting d0 left by 8 bits, subtracting d0 from 10, shifting that difference left by 2, adding the original d0, and incrementing by 1.
- `store_pointer_compute_end_offset`: Stores a pointer loaded from a global variable into the structure pointed to by a6, then computes an offset from two bytes at that pointer (a 16-bit word formed from the first byte and the second byte) and stores the sum of the base pointer and offset at a6+4.
- `frag_lea_move_beq_addq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a5 (advancing a5) to d0, then copies d0 to the memory at a0, then branches if the last result was zero, then adds 1 to a5, then calls another routine, then jumps to another point in the code.
- `frag_bsr_move_bra_2`: Short code fragment that calls another routine, then copies 7 to d0, then jumps to another point in the code.
- `frag_move_beq_bsr_rts_2`: Short code fragment that copies the memory at a5 (advancing a5) to d0, then branches if the last result was zero, then copies a location in the code to d0, then branches if the last result was zero, then calls another routine (2 times in a row), then returns.
- `frag_move_bra`: Short code fragment that copies 12 to d0, then jumps to another point in the code.
- `process_input_data`: Saves all general-purpose and address registers, reads a byte from a global variable at offset 48 in the program code, and if it is nonzero calls another routine to fetch data and then passes that value as an opcode to the dispatch routine.
- `frag_move_bra_2`: Short code fragment that copies 8 to d0, then jumps to another point in the code.
- `frag_bsr_clr_move_asl_bra`: Short code fragment that calls another routine, then clears d0, then copies the memory at a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then jumps to another point in the code.
- `modify_byte_values`: Reads bytes from memory at offset 1 of a pointer in a0 into registers d7 and d6, calls another routine, then masks register d4 with decimal 112, shifts it right by 4 bits, stores the result back to offset 1 of the pointer target, and clears the byte at offset 0.
- `scan_table_for_matching_entry`: Walks a two-byte-per-entry table pointed to by a PC-relative address, skipping entries whose high bit is clear until it finds one with bit 7 set, then checks whether the low nibble matches a value in d6 and stores related data into d4 and d5 on a match.
- `frag_btst_bne_addq_bra`: Short code fragment that tests bit 7 of d4, then branches if the last result was not zero, then adds 1 to a0, then jumps to another point in the code.
- `search_table_for_flagged_entry`: Loads a byte from a global table indexed by d6 into itself, then walks a two-byte-per-entry table checking each entry for bit 4 set and the low nibble matching d6, comparing the second byte against d7 to find a match.
- `frag_addq_btst_beq_tst_bne_move_rts`: Short code fragment that adds 1 to a0, then tests bit 7 of d4, then branches if the last result was zero, then adds 1 to d5, then tests d4, then branches if the last result was not zero, then copies 0 to d5, then returns.
- `set_bits_and_read_registers`: Sets bits 0 through 2 in register d4 using an OR immediate with value 7, then performs three peripheral move-word operations: reads a 16-bit value from hardware offset 515 into d0, reads from offset 2316 into d2, and reads from offset 3609 into d5.
- `process_fragment_swap_table`: Reads three bytes from data structures via a helper routine into registers d2, d3, and d4, then iterates through a table indexed by d5 comparing entries against d4; when a match is found or the index exceeds d2, it either stores pairs of (d4, index) onto a stack pointed to by a3 in reverse order or clears a 31-byte block at a2+d3 and repopulates it from that block.
- `compare_and_swap_table_entries`: Loads a byte from a table indexed by d5, masks it with 31, and compares it against the value in d3.
- `frag_move_lea_addq_bra`: Short code fragment that copies d6 to d3, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then copies d5 to the memory just below a3 (moving a3 down), then copies 31 to the memory just below a3 (moving a3 down), then jumps to another point in the code.
- `frag_lea_move_bsr_bra_2`: Short code fragment that loads the address of a location in the code into a3, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `initialize_memory_block`: Clears two global bytes to zero, then zeroes 31 consecutive bytes starting at the address in a2 by looping with a counter that decrements from 31 until it reaches zero.
- `frag_lea_cmpa_beq_move_rts`: Short code fragment that loads the address of a location in the code into a0, then compares a3 with a0, then branches if the last result was zero, then copies the memory at a3 (advancing a3) to d3, then copies the memory at a3 (advancing a3) to d4, then returns.
- `tiny_move_move_rts`: Small routine of 3 instructions that copies 0 to d3, then copies 0 to d4, then returns.
- `read_two_bytes_and_lookup_table`: Reads two bytes from the buffer in a5, combines them into a 16-bit word with the second byte shifted left by 8, pushes it on the stack and calls another routine.
- `frag_lea_move_cmpi_beq_bsr_bra`: Short code fragment that loads the address of a location in the code into a0, then copies the memory at a0 (advancing a0) to d0, then compares d0 with 32, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_3`: Short code fragment that copies 13 to the memory at a6, then copies 2 to d0, then jumps to another point in the code.
- `frag_movem_bsr_movea_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then copies a location in the code to a0, then restores saved registers from the stack, then adds 4 to a5, then returns.
- `parse_command_string_into_buffer`: Initializes a command buffer by copying a default string pointer into it, then loops reading bytes from the input string via a character-validation subroutine.
- `parse_command_string`: Reads bytes from a string pointed to by a6, calling a character-validation routine on each byte; if valid it converts the character via another routine and stores the result into a buffer at a2 until the buffer reaches 31 bytes or the end of the string is reached, then appends a space.
- `select_item_from_table`: Computes an item index from a character code and a modifier, looks up a 4-byte entry in a table pointed to by a0, loads the entry's address and size into a6 and d7 respectively, then calls two subroutines.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies a location in the code to d0, then compares d0 with 65535, then branches if the last result was zero, then copies 65535 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `store_value_and_clear_pointer_pair`: Stores the word value from d7 into a global variable, calls another routine while preserving registers d3 through d7 on the stack, sets another global word to negative one, then compares two pointer globals and if they differ writes two zero bytes at the location pointed to by one of them.
- `frag_lea_move_movea_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 0 to the memory at a0, then copies a location in the code to a0, then jumps to another point in the code.
- `validate_digit_and_store_encoded_value`: Checks whether a global variable equals -1; if not, branches elsewhere.
- `frag_movea_move_bra`: Short code fragment that copies a location in the code to a0, then copies 0 to the memory at a0 (advancing a0), then copies 128 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_clr_movea_bra`: Short code fragment that clears d4, then copies a location in the code to a2, then jumps to another point in the code.
- `processes_opcode_byte_stream`: Loops through a byte buffer pointed to by a2, incrementing a counter in d4 each iteration.
- `frag_addq_andi_add_bra`: Short code fragment that adds 1 to a2, then masks d0 with 127, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine, then jumps to another point in the code.
- `decode_byte_stream_with_opcode_match`: Advances past one byte in the buffer at a2, decrements a counter in d6, and loops while the counter is nonzero.
- `frag_bsr_move`: Short code fragment that calls another routine, then copies 28 to d3.
- `read_and_store_characters`: Checks if a byte in d3 equals 27 and exits early if so, otherwise masks d3 with 3 to index into a global buffer via a3.
- `tiny_move_move_rts_2`: Small routine of 3 instructions that copies d0 to d3, then copies 0 to (a3)+, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies 1 to d0, then returns.
- `validate_character_range`: Calls another routine to obtain a value in d0, then performs multiple range checks: tests whether d0 is below 48 (ASCII '0') or 97 (ASCII 'a'), and whether it falls within the ranges 48-57 (digits) or 97-123 (lowercase letters).
- `frag_bsr_move_movea_rts`: Short code fragment that calls another routine, then copies a5 to the stack, then copies a6 to the stack, then calls another routine, then copies the top of the stack to a6, then copies the top of the stack to a5, then returns.
- `iterate_buffer_entries_with_dispatch`: Copies d0 to d7 as a count, loads a structure pointer from a global address, reads a 16-bit offset from bytes 14-15 of that structure and adds it to the pointer.
- `frag_addq_andi_subq_sub_bpl_rts`: Short code fragment that adds 1 to a2, then masks d0 with 127, then subtracts 1 from d7, then subtracts d0 from d7, then branches if the last result was not negative, then returns.
- `decode_and_lookup_table_entries`: Reads bytes from a buffer pointed to by a2 and processes them: if bit 7 of a byte is clear it calls another routine; otherwise it reads two bytes as a big-endian word.
- `frag_asl_move_subq_cmpi_beq_bsr_bra`: Short code fragment that shifts d1 left by 8, then copies the memory at a2 (advancing a2) to d1, then subtracts 1 from d6, then compares d1 with 36736, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_clr_move_andi_subq_add_cmpi_beq_rt`: Short code fragment that clears d6, then copies the memory at a2 (advancing a2) to d1, then masks d1 with 63, then subtracts 1 from d1, then masks d1 with 63, then adds d1 to d6, then compares d1 with 63, then branches if the last result was zero, then returns.
- `dispatches_command_word_flags`: Extracts a 3-bit flag field from the upper bits of d1 and masks d1 to 16 bits.
- `initialize_and_scan_entry_table`: Checks a global flag byte at offset 0 of a structure; if it equals 1, calls another routine with value 32 and sets the flag to 1, then calls yet another routine.
- `frag_cmpa_bne_move_movea_asl_suba_bra`: Short code fragment that compares a0 with the top of the stack, then branches if the last result was not zero, then copies d1 to d7, then copies a fixed memory address to a0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 8, then copies the memory at an offset from a0 to d0, then subtracts a0 from a0, then copies d0 to a0, then jumps to another point in the code.
- `compute_difference_and_call_handler`: Backs up a0 by 4 bytes, reads a 16-bit big-endian word from offsets 2-3 of the entry at a0, subtracts it from d1, and stores the low byte in d7.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_and_store_input_codes`: Loops reading values from d0: if the value is below 26, adds 97 (converting to lowercase ASCII) and stores it at a3; otherwise calls another routine.
- `frag_bsr_cmpi_bcc_bra`: Short code fragment that calls another routine, then compares d0 with 27, then branches if the carry flag is clear, then calls another routine (2 times in a row), then jumps to another point in the code.
- `calculate_memory_offset`: Reads a 16-bit word from offsets 10-11 of a structure pointed to by a global pointer in d3, combines the two bytes into a long value in d2, and adds it to the base address to produce an offset pointer in a0.
- `frag_cmpi_bcc_addi_rts`: Short code fragment that compares d0 with 26, then branches if the carry flag is clear, then adds 97 to d0, then returns.
- `frag_bsr_cmpi_bne_lea_move_bra`: Short code fragment that calls another routine, then compares d0 with 16, then branches if the last result was not zero, then loads the address of a location in the code into a0, then copies 1 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `frag_rol_andi_move_bsr_or_ori_rts`: Short code fragment that rotates d0 left by 5, then masks d0 with 224, then copies d0 to the stack, then calls another routine, then masks d0 with 31, then merges the top of the stack into d0, then merges 128 into d0, then returns.
- `frag_cmpi_beq_move_addq_rts`: Short code fragment that compares d4 with 8, then branches if the last result was zero, then copies an indexed entry from a5 to d0, then adds 1 to d4, then returns.
- `unpack_bit_fields_from_bytes`: Reads five bytes sequentially from the buffer at a6 and unpacks them into eight byte fields at a5 using shifts, rotates, and masks with 31 (five-bit fields).
- `frag_movem_bsr_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_btst_bne_move_cmpi_bcs_bsr`: Short code fragment that tests bit 7 of d0, then branches if the last result was not zero, then copies a location in the code to d1, then branches if the last result was not zero, then compares d5 with 6, then branches if the carry flag is set, then copies 0 to the memory at a0, then calls another routine.
- `frag_movem_bsr_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `filter_and_store_input_character`: Tests bit 7 of d0; if clear, checks the byte against values 126, 32, 13, and ranges around 34-42 to decide whether to accept it.
- `frag_cmpi_bne_bsr_move_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then calls another routine, then copies 13 to d0, then jumps to another point in the code.
- `frag_movea_move_lea_rts`: Short code fragment that copies a location in the code to a0, then copies d0 to the memory at a0 (advancing a0), then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then returns.
- `reset_global_state_variables`: Stores zero into a global variable at offset 52, then stores zero into a global variable at offset 302, then stores the value 46 (ASCII period) into a global variable at offset 303, and finally stores the value 78 (ASCII N) into a global variable at offset 304.
- `flush_buffer_to_output`: Checks a global flag byte; if non-zero, computes remaining bytes between a buffer start pointer and a current position pointer.
- `frag_cmpi_bne_move_beq_bsr_lea_bra`: Short code fragment that compares d0 with 13, then branches if the last result was not zero, then copies a location in the code to d0, then branches if the last result was zero, then copies 13 to d0, then calls another routine, then loads the address of a location in the code into a0, then copies 0 to the memory at a0, then jumps to another point in the code.
- `frag_bsr_lea_addq_rts`: Short code fragment that calls another routine, then loads the address of a location in the code into a0, then adds 1 to the memory at a0, then returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a6 to the stack, then copies d0 to the stack, then loads the address of a fixed memory address into a6, then copies d0 to the memory at a6, then copies 2 to d0, then calls another routine, then copies the top of the stack to d0, then copies the top of the stack to a6, then returns.
- `frag_move_movea_adda_lea_rts`: Short code fragment that copies a0 to the stack, then copies 0 to a0, then copies the top of the stack to a0, then copies a fixed memory address to a6, then adds a0 to a6, then loads the address of a location in the code into a5, then copies 8 to d4, then returns.
- `frag_move_beq_movea_rts`: Short code fragment that copies a location in the code to d1, then branches if the last result was zero, then copies the top of the stack to a0, then returns.
- `frag_move_beq_bsr_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then copies 63 to d0, then calls another routine, then returns.
- `frag_move_beq_lea_bne_rts`: Short code fragment that copies a location in the code to d0, then branches if the last result was zero, then loads the address of a location in the code into a0, then copies the memory at a0 to d0, then branches if the last result was not zero, then copies 1 to the memory at a0, then returns.
- `copy_32_bytes_to_buffer`: If the argument in d0 equals 1, loads a pointer from a global variable into a0 and checks that the two bytes it points to are not both zero; if they are non-zero, copies 32 bytes from that source into a destination buffer via a loop, then stores the post-copy write pointer back into a global variable.
- `frag_lea_move_bra`: Short code fragment that loads the address of a location in the code into a0, then copies 2 to the memory at a0, then loads the address of a fixed memory address into a0, then loads the address of a location in the code into a1, then copies a0 to the memory at a1, then copies 42 to the memory at a5, then copies 2 to d0, then jumps to another point in the code.
- `frag_move_bsr_bra`: Short code fragment that copies 0 to the memory at a1, then copies 0 to the memory at an offset from a1, then calls another routine, then jumps to another point in the code.
- `copy_bytes_to_output_buffer`: Loads a source pointer from a global variable and a destination pointer from another global.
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
- `setup_io_request_and_call`: Stores 3 as a 16-bit command at offset 28 of an I/O request pointed to by a global variable, saves a0 into offset 40 and -1 into offset 36, then calls a function through the graphics library base.
- `frag_move_bsr_tst_beq_rts`: Short code fragment that copies 3 to d0, then calls another routine, then tests the memory at a6, then branches if the last result was zero, then returns.
- `dispatch_command_table`: Saves all data and address registers on the stack, pushes a return address onto the stack, then compares the low byte of d0 against 19 different command codes (0 through 34) and branches to the corresponding handler for each match.
- `check_flag_and_invoke_handler`: Calls another routine, then checks a global variable for zero and returns early if it is zero.
- `validate_pointer_range`: Calculates a pointer address by combining values from a global structure, then compares this address against a fixed value and returns early if the address is too high.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies 0 to (a6), then returns.
- `prompt_user_yes_no_response`: Calls a routine, then enters a loop reading characters until one equals 'y', 'Y', 'n', or 'N'. On receiving 'y' or 'Y' it reads a global variable, checks whether another global pointer is nonzero, and if so calls a function through a pointer at offset -210 from that global before returning.
- `check_byte_then_shift_string`: Checks whether the byte at offset 8 of a structure in a6 is zero and, if so, calls another routine.
- `frag_bsr_tst_beq_move_movea_jsr`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to d1, then copies the memory at a6 to d2, then copies 60 to d3, then copies d1 to the stack, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine.
- `read_file_via_dos_library`: Saves register d1, sets up a parameter block with the value an address and the current base register in a6, switches to the system base, and calls the Amiga DOS library action at index -300 to read from a file.
- `frag_lea_bsr_rts`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `frag_lea_bsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a6 into a1, then calls another routine, then returns.
- `read_file_via_dos`: Saves register d1, sets up a parameter block with the value an address and the current base register in a6, switches to the system base, and calls the DOS Read function.
- `write_remaining_file_data`: Copies d0 to d1, reads the current position from offset 0 of the structure in a6 into d2, reads the end position from offset 4 into d3, subtracts d2 from d3 to compute remaining length, pushes d1 and a6 onto the stack, switches to the DOS library base from a global variable, calls the Write vector at offset minus 48, restores registers, and branches to an error handler if the result is negative.
- `close_file_and_flush`: Calls a subroutine that closes a file via the DOS library, then checks the result; if nonzero it seeks to end-of-file using mode 1 offset 0, then seeks back to position 0 with mode 0 offset 0, closes the file again, and calls a library function at offset minus 198 through a global base pointer.
- `frag_movem_bsr_rts_4`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_clr_move_bsr_cmpi_beq_asl_add_bra`: Short code fragment that clears d0, then copies d0 to the stack, then calls another routine, then copies the top of the stack to d0, then compares d1 with 255, then branches if the last result was zero, then shifts d0 left by 4, then adds d1 to d0, then jumps to another point in the code.
- `parse_hex_digit_from_string`: Reads a byte from the string in a0, calls another routine to convert it to uppercase, then checks if it is a digit (ASCII 48-57) or a letter (ASCII 65 and above).
- `tiny_subi_move_rts`: Small routine of 3 instructions that subtracts 48 from d0, then copies d0 to d1, then returns.
- `frag_movea_move_lsr_bsr`: Short code fragment that copies a0 to a2, then copies a0 to d0, then shifts d0 right by 4 (4 times in a row), then copies d0 to a0, then calls another routine, then copies a2 to a0.
- `frag_move_lsr_bsr`: Short code fragment that copies a0 to d0, then shifts d0 right by 8, then calls another routine, then copies a0 to d0.
- `frag_move_lsr_bsr_andi`: Short code fragment that copies d0 to the stack, then shifts d0 right by 4, then calls another routine, then copies the top of the stack to d0, then masks d0 with 15.
- `frag_movem_bsr_rts_5`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_andi_cmpi_blt_addi_bra`: Short code fragment that masks d0 with 15, then compares d0 with 10, then branches if the comparison was less, then adds 55 to d0, then jumps to another point in the code.
- `frag_addi_bra`: Short code fragment that adds 48 to d0, then jumps to another point in the code.
- `frag_movem_tst_bne_move_bsr_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then calls another routine, then restores saved registers from the stack, then returns.
- `compute_difference_with_carry_flag`: Copies d0 to d2, loads a 32-bit value from the global table at address 758 into d1, and branches if that value is zero.
- `frag_add_tst_beq_movem_bsr_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then saves registers on the stack, then calls another routine, then restores saved registers from the stack, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `frag_movem_tst_bne_move_rts`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was not zero, then copies 48 to d0, then copies d0 to the memory at a0 (advancing a0), then copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `compute_difference_with_carry_flag_2`: Copies d0 to d2, loads a 32-bit value from the global table at address 758 into d1, and branches if that value is zero.
- `frag_add_tst_beq_move_bra`: Short code fragment that adds d1 to d2, then tests d3, then branches if the last result was zero, then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_move_movem_rts`: Short code fragment that copies 0 to the memory at a0, then restores saved registers from the stack, then returns.
- `store_handler_pointer_via_index`: Loads a pointer from a table using an index register to compute the offset and writes that pointer to another location in a table indexed by a different register, then returns.
- `accumulate_decimal_digit_value`: Reads bytes from the string in a0, validates each is an ASCII digit (48-59), subtracts 48 to get its numeric value, and accumulates into d0 by multiplying the running total by 5 then adding the digit.
- `tiny_subq_rts`: Small routine of 2 instructions that subtracts 1 from a0, then returns.
- `process_null_terminated_string_loop`: Saves registers on the stack, retrieves a string pointer from the saved frame, and loops reading bytes from it until a null terminator is found, calling another routine for each byte; after the loop it checks bit 0 of the pointer and advances it by one if set before restoring registers and returning.
- `dispatch_keyboard_input_character`: Compares the byte in d0 against values 13, 8, 12, and 20.
- `process_character_input`: Stores an input byte in a global variable, then dispatches on its value: for bytes 32 and above it copies eight interleaved rows of character data from a source table to a destination buffer; for byte 10 it increments a counter, calls two library routines, and conditionally calls another routine; for byte 8 it decrements the counter and calls a rendering routine; otherwise it returns.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares d0 with 32, then branches if the comparison was greater or equal, then copies 46 to d0, then jumps to another point in the code.
- `fill_memory_with_ff`: Loads an address from a global variable, reads a byte offset from another global location, adds this offset to the loaded address, and writes 255 at eight locations spaced 80 bytes apart (offsets 0, 80, 160, 240, 320, 400, 480, 560).
- `clear_memory_locations`: Reads an address from a global variable, then writes zero to eight locations at fixed offsets of 0, 80, 160, 240, 320, 400, 480, and 560 bytes from that address.
- `frag_bsr_rts_2`: Short code fragment that calls another routine (2 times in a row), then returns.
- `frag_clr_lea_move_rts`: Short code fragment that clears the memory at a6, then loads the address of a fixed memory address into a0, then clears the memory at a0, then copies 0 to d3, then clears d4, then returns.
- `insert_character_into_buffer`: Shifts bytes leftward in a buffer pointed to by a6 from index d3 down toward index d4, copying each byte from position i to position i+1, then stores the character in d0 at the buffer position d4.
- `run_text_input_loop`: Runs an interactive text-input session: initializes a cursor counter to zero, sets a maximum length of 69, then loops reading characters via a keyboard dispatch routine.
- `frag_cmp_bcc_move_bsr_addq_rts`: Short code fragment that compares d4 with d3, then branches if the carry flag is clear, then copies an indexed entry from a6 to d0, then calls another routine, then adds 1 to d4, then calls another routine, then returns.
- `repeat_backspace_and_clear_buffer`: Tests a 16-bit counter in d4; while nonzero it calls a character-output routine with value 8 in d0, decrements the counter, and loops back.
- `process_text_input_buffer`: Manages an interactive text input session by copying a string into a buffer at a6, then entering a loop that handles keyboard input including carriage return for submission, backspace for deletion, and arrow keys for cursor navigation within the line.
- `frag_suba_cmpa_bcc_adda_rts`: Short code fragment that subtracts a1 from a0, then compares a0 with a fixed memory address, then branches if the carry flag is clear, then subtracts a fixed memory address from a0, then adds a fixed memory address to a0, then returns.
- `frag_movea_bsr_move_lea_subq_rts`: Short code fragment that copies a fixed memory address to a0, then copies a fixed memory address to a1, then calls another routine, then copies the memory at a0 to d0, then loads the address of a fixed memory address into a0, then subtracts 1 from the memory at a0, then returns.
- `frag_addq_cmpa_bcs_movea_rts`: Short code fragment that adds 1 to a0, then compares a0 with a fixed memory address, then branches if the carry flag is set, then copies a fixed memory address to a0, then returns.
- `frag_movea_move_bsr_lea_addq_rts`: Short code fragment that copies a fixed memory address to a0, then copies d0 to the memory at a0, then calls another routine, then loads the address of a fixed memory address into a1, then copies a0 to the memory at a1, then loads the address of a fixed memory address into a0, then adds 1 to the memory at a0, then returns.
- `render_text_with_padding`: Loops from a start index in d4 to an end index in d3, reading bytes from a table at a6 and calling a character-output routine for each byte.
- `convert_lowercase_to_uppercase`: Tests the byte in d0 against the ASCII range 97 to 122 and subtracts 32 when it is a lowercase letter, returning the converted byte.
- `frag_cmpi_bcs_bhi_addi_rts_bsr_move`: Short code fragment that compares d0 with 65, then branches if the carry flag is set, then compares d0 with 90, then branches if the comparison was higher (unsigned), then adds 32 to d0, then returns, then calls another routine, then copies d0 to the memory at a6, then returns.
- `delay_and_check_disk_status`: Calls a setup routine, then invokes a library function at offset -372 on a global structure pointer; if it returns zero, calls another routine, delays one tick via dos.Delay(1), and returns 0.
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
- `load_and_initialize_port`: Calls another routine to open a message port; if that fails (returns zero), it calls a loading routine with parameters including a timeout of 500 and command number 25.
- `manage_delay_operations`: Calls another routine to obtain a message port; if it succeeds (non-zero), sends a reply with value 4096 via another routine, then calls a delay routine with argument 10.
- `initialize_audio_subsystem`: Opens audio.device and timer.device, allocates message ports and I/O request structures for each, configures timer parameters (period an address ticks) and audio command type with frequency 357 and volume 64, then enters a polling loop that waits on the device signal mask derived from the system's CPU type byte at offset 15, sending and checking I/O requests until the high bit of the signal mask is clear.
- `frag_movea_move_addq_clr_rts_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `process_data_and_call_library`: Copies a block of 28 bytes from a global variable to a local stack array, calls another routine, and if the result is non-zero, performs several writes to a structure pointed to by a value derived from the result, calls another routine twice, and calls another routine once.
- `delete_task`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to the memory at a6, then returns.

### Knight Orc (1987)(Firebird).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.
