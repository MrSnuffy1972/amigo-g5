# Game 2220 (empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02220). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (909776 top-level bytes in 129 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 58 of 58 units identical (bytes and relocations), 42 raw-word lines |
| Functions named and described | pass, 2693 of 2693 named (0 author symbols), 2693 of 2693 described (517 by rule, 1932 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3983 of 3983 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 1536 bytes, 1 functions |
| Independent decoder cross-check (Ghidra against capstone) | 50694 of 50698 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 300784 |
| code | 172130 |
| data | 391464 |
| padding | 25942 |
| unused | 19456 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Run | 2 | 687 | 14 |
| More | 20 | 1432 | 75 |
| Stack | 2 | 242 | 2 |
| Else | 2 | 117 | 2 |
| Delete | 2 | 408 | 23 |
| type | 2 | 188 | 2 |
| Path | 2 | 354 | 11 |
| EndCLI | 2 | 208 | 2 |
| Dir | 2 | 408 | 23 |
| NewCLI | 2 | 179 | 2 |
| Echo | 2 | 117 | 2 |
| Lab | 1 | 2 | 1 |
| Skip | 2 | 117 | 2 |
| Execute | 2 | 117 | 2 |
| makedir | 2 | 117 | 2 |
| CD | 2 | 505 | 5 |
| EndIf | 1 | 2 | 1 |
| If | 2 | 117 | 2 |
| LoadWB | 12 | 475 | 30 |
| Wait | 2 | 392 | 12 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 1674 | 94 |
| serial.device | 4 | 1151 | 83 |
| dk | 1 | 3 | 1 |
| is | 1 | 3 | 1 |
| d | 1 | 3 | 1 |
| e | 1 | 3 | 1 |
| f | 1 | 3 | 1 |
| cdn | 1 | 3 | 1 |
| usa0 | 1 | 3 | 1 |
| i | 1 | 3 | 1 |
| usa1 | 1 | 3 | 1 |
| usa2 | 1 | 3 | 1 |
| n | 1 | 3 | 1 |
| s | 1 | 3 | 1 |
| gb | 1 | 3 | 1 |
| ch1 | 1 | 3 | 1 |
| ch2 | 1 | 3 | 1 |
| parallel.device | 3 | 415 | 29 |
| clipboard.device | 10 | 1433 | 128 |
| printer.device | 19 | 3404 | 222 |
| generic | 7 | 11 | 4 |
| Epson | 11 | 597 | 28 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf:Preferences | 45 | 8441 | 235 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf:Empire | 33 | 21770 | 1230 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf:CLI | 9 | 362 | 18 |
| icon.library | 15 | 1463 | 112 |
| info.library | 25 | 2845 | 181 |
| version.library | 2 | 41 | 7 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 21 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 38 | 31 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2083 | 48 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 323 | 8 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf bytes 103936-104448 (code never loaded by a reference run) | 1 | 0 | 0 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf bytes 104960-105472 (code never loaded by a reference run) | 1 | 22 | 0 |
| Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf bytes 536576-537088 (code never loaded by a reference run) | 1 | 114 | 1 |

## Cases handled

- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: file devs/narrator.device (header 23280 bytes, blocks hold 4880): its blocks are judged as raw blocks outside the filesystem
- runtime segment an address (play-k2-rs-m1500): 6 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 4 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 1148 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-k2-rs-m1500): 120 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: bytes 103936-104448 look like code no run loaded: recovered position-independently (load address unknown)
- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: bytes 104960-105472 look like code no run loaded: recovered position-independently (load address unknown)
- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: bytes 536576-537088 look like code no run loaded: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 1 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 branch displacement
- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: 3 logged loads cover 1536 bytes of the image
- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: blocks 143-143 (bytes 73216-73728) outside the filesystem hold data, not code (opcode density 0.035, entropy 4.06)
- empire - war game of the century v2.05 (1987)(interstel corporation)[cr vf]/Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf: blocks 154-197 (bytes 78848-101376) outside the filesystem hold data, not code (opcode density 0.048, entropy 6.17)
- 1 never-loaded region(s), 512 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `move_and_branch`: It moves the value in d1 to d0 and then performs a short branch to another location.
- `initialize_entity_state_structure`: Sets various fields in a structure, including bitwise operations on a byte, clearing specific offsets, and copying data from a table or buffer.
- `update_entity_state_and_buffer`: Fetches a byte from a source array using an index stored in a structure, stores it at offset 20 of that structure, and calculates a new index at offset 24.
- `copy_byte_to_indexed_array`: Calculates an index and an offset based on values within a structure in a1, then copies a single byte from a source array in a0 to a destination array in a0 at the calculated offset.
- `initialize_object_properties_and_call`: Updates several fields in a structure pointed to by a0 using values from a structure in a1, including setting a byte at a calculated offset to 10 and a longword at another calculated offset to 4.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `modify_status_bits`: Performs a bitwise AND between a longword at offset 52 of a structure in a1 and a constant, then branches based on the result; otherwise, it applies a bitwise OR to that same memory location and branches to another location.
- `update_entity_status_and_buffer`: Copies a longword from offset 60 to offset 104 of a structure in a1, then calls another routine using a pointer from offset 132 of a structure in a2 and parameters from a1.
- `reset_entity_state_and_buffers`: Calculates an index into a table using values from a structure in a1, updates a longword at that index, and calls two external routines.
- `update_game_state_and_buffers`: Calls several routines using parameters from a structure in a2, updates a longword at offset 124 of a structure in a1, and conditionally clears a longword at an offset calculated from a structure in a1 and a structure in a0.
- `test_bit_and_branch_on_flag`: Tests bit zero of the byte at offset 0 of a2, toggles bit d3 in the byte at offset 28265 of a1, places 46 into d2, branches if the result was less than or equal to zero, then tests d3 and branches away if nonzero; otherwise it loads an address from offset 336 of a4 into a3, moves it to d1, and right-shifts d1 by 2.
- `initialize_map_tile_structure`: Reads source indices from offsets 8, 4, 52, and 20 of the table in a0 using the index at offset 8 of the parameter block in a1, storing them into fields 12, 16, 20, and 24 respectively (defaulting to 1000 or 0 when the source index is zero).

### More

- `process_string_data`: Calls a library function, then parses a string by checking characters against specific values and copying them to a new buffer, before calling several other routines and returning.
- `handle_library_error`: Checks a value in a table, calls a routine via a pointer in a structure, and if certain conditions are met, calls several other routines including one that takes a pointer from a global variable and another that takes a pointer from a structure in a6.
- `execute_dual_calls`: Loads an address from an offset of a4 into a0 and calls a routine at an offset of a6, then repeats this process with the same address.
- `call_dos_library_function`: It loads an address into a1, calls a library function at an offset from a6, stores the result in a global variable at offset 8, and returns if the result is not zero.
- `update_pointer_table`: Loads a 32-bit value from an offset of a7 into a0, stores a0 at its own address, increments the value at that address by 4, clears a byte at an offset of 4 from a0, and stores a0 at an offset of 8 from a0.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_put_msg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_wait_port`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `execute_complex_file_logic`: Performs a sequence of file operations including opening a file, seeking, and reading content, while checking for specific characters and handling errors.
- `validate_read_byte`: Calls two routines, then enters a loop that reads bytes from a table at offset 2C of d4 and compares them against several constant values, returning 1 if the byte is within the range 80 to A0, otherwise returning 0.
- `execute_and_compare_result`: Stores 1 in a location pointed to by d4, calls a routine, stores the returned byte at an offset of a6, extends the result to a longword, and then performs a comparison and a jump based on a table lookup.
- `frag_ori_bra`: Short code fragment that merges 24576 into the memory at an offset from a0, then merges 62 into d0, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls execute_task_sequence_2, then calls another routine, then jumps to another point in the code.
- `execute_task_sequence_2`: It calls another routine, pushes a value from a pointer on the stack onto the stack, calls another routine, pushes a constant 50 onto the stack, and calls another routine before returning.
- `verify_and_execute_seek`: Sets a global value to 1 and clears a word in a global variable, calls a routine via a pointer, stores the result in a global variable, calls another routine, and if the first global value is positive, a word comparison at offsets 40 and 44 of a structure fails, and the cleared word remains zero, calls a final routine via a branch to subroutine.
- `call_subroutine_with_stack_cleanup`: It pushes a pointer to a value at offset 44 onto the stack, pushes a value from offset 20 of a structure, and calls a routine before cleaning the stack and returning.
- `update_file_data`: Calls two routines, then enters a loop that compares values at offset 8 of a structure and increments pointers, eventually calling a routine to write three specific bytes to a location pointed to by offset 8 of a structure.
- `loop_task_sequence`: It initializes a counter on the stack, calls a routine with a pointer in d3, and enters a loop that compares two words from a structure in a0, calls another routine with a pointer from a table, and decrements the counter.
- `execute_task_sequence`: Pushes a constant onto the stack, calls a routine, increments the stack pointer, calls another routine, and then branches to another location.
- `tiny_unlk_rts`: Small routine of 2 instructions that removes the stack frame held in a6, then returns.
- `searches_file_with_seeks`: Calls a helper with a global value to seek, calls update_file_data, sets a global counter to 1, then repeatedly seeks to zero and compares file data, restoring the saved position and returning 0 when the counter drops below 1 and 1 when a comparison succeeds.
- `signals_seek_and_sets_flag`: Loads the value minus one into d0 and pushes it with a longword from a frame local and a global longword onto the stack, then calls a seek routine and removes the three arguments.
- `seeks_file_start_then_scans`: Calls a seek routine to move to the start of the file and then calls a backward line-scanning routine with a count read from the structure at a register offset of 44.
- `seeks_then_scans_previous_line`: Seeks to the beginning of the file, then calls a backward line-scanning routine using a count taken from the structure at offset 44, reduced by one.
- `scan_back_lines_by_seek`: Clears a global flag, then seeks to the start of the file and reads backwards in fixed-size chunks, counting newline characters in a buffer and setting another global flag when a form-feed character is found.
- `seeks_by_computed_offset`: Compares a frame local with a parameter and, when they are equal or a global flag is nonzero, calls a seek routine with the difference of two frame locals plus 2 as offset.
- `dispatch_task_via_stack`: It pushes a value from offset 8 of the stack into a0, pushes a constant onto the stack, and calls a routine using the address in a0.
- `dispatch_task_pointer`: Loads a pointer from an offset of 8 from the stack into a0, increments a 16-bit value from offset 2c of that pointer, and calls a routine using that incremented value as a pointer.
- `initialize_structure_and_call_2`: It calls several routines, pushes specific addresses onto the stack, and uses a value from a structure to perform an extended load before calling another routine.
- `execute_file_operations`: It calls several routines to handle file and memory operations, including a call to a routine with an address from a pointer, and stores the result in a local variable before returning.
- `process_extended_byte`: Calls another routine, compares the result to 10, and if it is not 10, extends a byte from offset -4 of a6 into d0 and updates a pointer and a counter at offset -4 and 8 of a6 before returning; otherwise it clears a byte at the address in a0 and returns.
- `verify_and_store_result`: Calls a routine twice using values from the stack, stores the results in a structure at offset -4 and offset -8, and compares the results.
- `increment_and_verify_pointer`: It calculates a new address by adding offsets from a6 to a pointer, compares it to a value at offset -8 of a6, and if they are not equal, calls another routine with three arguments from the stack.
- `increment_and_branch`: Increments a 32-bit value at an offset of 8 from a6 and branches to another routine.
- `tiny_moveq_unlk_rts`: Small routine of 3 instructions that loads 0 into d0, then removes the stack frame held in a6, then returns.
- `increment_pointer_and_value`: Increments a 32-bit value at an offset of 8 from a6, and if a byte at a pointer from a6 is not zero, it increments a 32-bit value at an offset of -4 from a6 and branches to another routine.
- `return_with_offset`: Moves a 32-bit value from an offset of -4 of a6 into d0, then returns.
- `compare_bytes_and_exit`: Compares a byte at offset 8 of a structure in a0 with a byte at offset 12 of a structure in a1, and if they are not equal, clears d0 before returning.
- `increment_three_values`: Increments three 32-bit values at offsets of -4, 8, and 12 from a6 and branches to another routine.
- `tiny_moveq_unlk_rts_2`: Small routine of 3 instructions that loads 1 into d0, then removes the stack frame held in a6, then returns.
- `handle_library_and_files`: Performs several conditional checks on global pointers, calls multiple routines including those that push addresses to the stack, and executes a final routine before returning.
- `allocate_and_initialize_structure_3`: It calls a routine, uses the result to access a structure, and then calls another routine with a pointer, a constant, and a value from a structure in a1.
- `allocate_and_copy_data`: Calls a routine to allocate memory of size 36, then if successful, calls another routine to initialize a structure, updates two global pointers using values from the allocated memory, and finally calls a third routine to copy data into the allocated memory.
- `allocate_and_initialize_structure_2`: Allocates memory, initializes a structure with several fields, and enters a loop that copies 16-bit words from one table to another based on a count, or performs a cleanup sequence involving multiple calls if the allocation fails.
- `dispatch_task_via_pointer`: Pushes d2 onto the stack, loads a pointer from an offset of 8 from the stack into d2, pushes a pointer from an offset of 12 from the stack onto the stack, pushes d2 onto the stack, pushes a pointer from an offset of 20 from the stack onto the stack, and calls a routine using a pointer from a6.
- `execute_with_status_check`: Calls a routine via a global pointer and returns either a byte from a stack-allocated buffer or a negative error code if the call fails or returns a non-success status.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_external_function`: Saves registers, loads a pointer from an offset of 20 from the stack into a3, loads a pointer from an offset of 24 from the stack into a0, loads a pointer from an offset of 28 from the stack into a1, loads a constant into a2, and calls a routine using a pointer from a6.
- `store_byte_and_increment`: Stores a byte from d0 into the memory location pointed to by a3 and increments a3.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers using multiple 16-bit multiplication and addition steps to produce a 32-bit result in the return register.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.
- `allocate_message_entry`: Attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.

### Stack

- `reallocate_and_copy_table_data_4`: Calls another routine to determine a size, then performs a memory reallocation by copying data to a new location and updating a pointer in a structure.
- `transfer_register_and_branch`: Copies the contents of a 32-bit register into another 32-bit register and then performs a short branch to another routine.

### Else

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_2`: Moves the value from d1 to d0 and branches to another location.

### Delete

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_and_branch_3`: Moves the value from d1 to d0 and then branches to another location.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `searches_and_appends_longword`: Stores a longword from the slot at a1 into a counter in the structure at a1, then scans a table in a0 for that value using a loop counter in a frame local.
- `stores_longword_into_indexed_table`: Increments a frame local longword, adds it to a second frame local to form an index, and stores the longword read from the location at a1 into the table at a0 at that index scaled by four.
- `loads_byte_and_compares_counter`: Toggles bit 3 at a byte offset from a2, reads a longword from a0 with post-decrement, and loads two longwords from a4-relative offsets, comparing the first against the second.
- `loads_byte_into_frame_slot`: Increments a frame local longword, uses it with a second frame local scaled by four to index a byte table at a0, and stores that zero-extended byte into another frame local.
- `toggles_bit_then_calls_pointers`: Toggles one bit, selected by the low three bits of d3, in a byte of a table addressed through a global variable offset from a4, then calls through the function pointer in a5 and conditionally calls it again when a stored word equals 39, before jumping through an indirect pointer.
- `stores_minus_one_then_jumps_2`: Tests a bit in a byte at an indexed address and branches away when it is clear, otherwise it stores a long from a global variable into the target at a1 and a second long at offset 4, sets d0 to 20, and calls through a5 before branching forward.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to the address in a6.
- `calls_twice_and_stores_longs`: Calls the routine in a5 twice, once after loading 32 into d0 and once after loading 20 into d0 with a4 adjusted by 276, then loads longs from the address in a1 into d2 and d1 and jumps through the pointer in a6.
- `stores_d1_then_conditionally_clears`: Calls the routine in a5, stores d1 at the address in a1, sets a 32-bit global variable at offset -52 from a4 to -1 when a word at offset -64 is not 41, then calls the routine in a5 again and jumps through the pointer in a6.
- `dispatches_on_structure_type_code`: Reads a longword at offset 4 of the structure at a1 and branches on it: for 35 it calls a routine in a5 twice before calling through the jump pointer, for 40 it calls a routine in a5, stores d1 into the longword at a1, and sets a global variable to minus one unless a second global equals 41.
- `toggles_bit_and_dispatches_loop`: Toggles a bit in a byte addressed by a5 using the low bits of d3 and clears the long at offset 4 of a1, then repeatedly calls through the pointer at a5, storing results into the structure at a1 and a global table, until a stack word is not the marker value, and finally jumps through an unrecovered jump table pointer.
- `stores_byte_then_calls`: Computes an offset from a long global variable shifted left by 2 plus the longword at a1, stores the low byte of another global long at that location in the buffer at a0, copies the global long into the longword at a1, sets d0 to 24, and calls through a5 before branching forward.
- `loads_values_and_calls_routine`: Loads a longword from a global variable at offset -340 into d2 and a longword at offset 8 of a1 into d1, sets d0 to 24, adjusts a4 by 136, then calls a routine through a5 and branches to a later point.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `walks_linked_nodes_swapping_bytes`: Loops over a chain of records through a1, and for each record swaps a byte from the buffer in a0 at an offset computed from a global variable with the byte at offset 7 of the record, copying the link word forward, until the link word is zero, then jumps through the pointer in a6.
- `frag_bchg_bvs_bcc_bcs_bra`: Short code fragment that flips bit d3 of the memory just below a6 (moving a6 down), then branches if the overflow flag is set, then branches if the carry flag is clear, then branches if the carry flag is set, then jumps to another point in the code.
- `allocate_two_memory_blocks`: Computes a size from offset 16 of the parameter block in a1 and stores it at offset 12, then calls a handler with function code 64 to allocate a block using that size and a second block using the pointer at offset 0 of a1; if the first allocation returns zero it jumps away, otherwise it sets d1 to negative one and jumps through a6.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_blocks_from_global_table`: If d1 is nonzero it branches away; otherwise it loads an address from offset 80 of a4 into a3, right-shifts by 2, calls a handler with function code 20 using the pointer at offset 292 of a2, then calls the same handler with function code 20 again using the pointer at offset 336 of a2.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.

### type

- `process_complex_data_2`: As library code, it calls a routine, performs arithmetic on a value in d1, accesses a table using a scaled index, and contains multiple loops that call another routine and copy data between structures.
- `copy_and_branch`: It moves the value from d1 to d0 and then branches to another location.

### Path

- `reallocate_and_copy_table_data_5`: Calls another routine to determine a size, then performs a memory reallocation by copying data from an old table to a new location.
- `transfer_long_word_and_branch_3`: Copies a 32-bit value from register d1 to register d0 and then branches to another routine.
- `sync_entity_state_and_list`: Updates an entity's status and coordinates by reading values from a table using an index, then performs a linked list removal if certain conditions are met.
- `update_linked_list_node_4`: Retrieves an index from a structure, scales it, and uses it to fetch a pointer from a table.
- `update_entity_linked_list_and_status`: Fetches a pointer from a table using an index scaled from a structure, then updates a linked list node by reading a value from a secondary array.
- `update_entity_status_and_indices`: Checks a value at offset 928 of a structure; if zero, it calls another routine to clear a value at offset 640 of the same structure, then proceeds to calculate an index by shifting a value from offset 888 of a structure and updates several offsets in the structure using values from offset 640 and offset 924.
- `execute_conditional_subroutine_calls_2`: Checks a signed value in a structure using an index derived from a longword at offset 600 of a2; if the value is negative, it calls a subroutine twice using a pointer from a5 and then branches to another location, otherwise it performs two separate subroutine calls using pointers from a2 and a1 with a constant count of 952 passed in d0.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `traverse_and_update_structure_array`: Iterates through a structure array by following indices stored at offset 932 of a structure, copying longwords from the array to the same offset until a null pointer is encountered.
- `update_structure_element_array`: Calculates an index by shifting a value from a structure, then copies a longword from one offset to another within a destination array, clears a longword at the same index, and finally writes a longword from a different offset into a fourth offset within that array before branching to another routine.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### EndCLI

- `reallocate_and_copy_table_data_6`: Calls another routine to determine a size, then reallocates a memory block by copying existing data to a new location and updating a pointer in a structure.
- `move_and_branch_6`: Moves the contents of d1 to d0 and then performs a short branch to another location.

### Dir

- `find_max_and_prepare_buffer_4`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_long_and_branch`: Copies a 32-bit value from register d1 to register d0 and branches to another routine.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `searches_and_appends_longword_2`: Stores a longword from the slot at a1 into a counter in the structure at a1, then scans a table in a0 for that value using a loop counter in a frame local.
- `stores_longword_into_indexed_table_2`: Increments a frame local longword, adds it to a second frame local to form an index, and stores the longword read from the location at a1 into the table at a0 at that index scaled by four.
- `loads_byte_and_compares_counter_2`: Toggles bit 3 at a byte offset from a2, reads a longword from a0 with post-decrement, and loads two longwords from a4-relative offsets, comparing the first against the second.
- `loads_byte_into_frame_slot_2`: Increments a frame local longword, uses it with a second frame local scaled by four to index a byte table at a0, and stores that zero-extended byte into another frame local.
- `toggles_bit_then_calls_pointers_2`: Toggles one bit, selected by the low three bits of d3, in a byte of a table addressed through a global variable offset from a4, then calls through the function pointer in a5 and conditionally calls it again when a stored word equals 39, before jumping through an indirect pointer.
- `stores_minus_one_then_jumps_2_2`: Tests a bit in a byte at an indexed address and branches away when it is clear, otherwise it stores a long from a global variable into the target at a1 and a second long at offset 4, sets d0 to 20, and calls through a5 before branching forward.
- `frag_moveq_move_jmp_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to the address in a6.
- `calls_twice_and_stores_longs_2`: Calls the routine in a5 twice, once after loading 32 into d0 and once after loading 20 into d0 with a4 adjusted by 276, then loads longs from the address in a1 into d2 and d1 and jumps through the pointer in a6.
- `stores_d1_then_conditionally_clears_2`: Calls the routine in a5, stores d1 at the address in a1, sets a 32-bit global variable at offset -52 from a4 to -1 when a word at offset -64 is not 41, then calls the routine in a5 again and jumps through the pointer in a6.
- `dispatch_command_type`: Reads a command type from offset 4 of the structure in a1 and branches on its value: types 35, 40, 41, 124, or -1 each select different handling paths that store -1 at offset -192 of the structure in a4 and call routines via pointers in a5.
- `toggles_bit_and_dispatches_loop_2`: Toggles a bit in a byte addressed by a5 using the low bits of d3 and clears the long at offset 4 of a1, then repeatedly calls through the pointer at a5, storing results into the structure at a1 and a global table, until a stack word is not the marker value, and finally jumps through an unrecovered jump table pointer.
- `stores_byte_then_calls_2`: Computes an offset from a long global variable shifted left by 2 plus the longword at a1, stores the low byte of another global long at that location in the buffer at a0, copies the global long into the longword at a1, sets d0 to 24, and calls through a5 before branching forward.
- `loads_values_and_calls_routine_2`: Loads a longword from a global variable at offset -340 into d2 and a longword at offset 8 of a1 into d1, sets d0 to 24, adjusts a4 by 136, then calls a routine through a5 and branches to a later point.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `walks_linked_nodes_swapping_bytes_2`: Loops over a chain of records through a1, and for each record swaps a byte from the buffer in a0 at an offset computed from a global variable with the byte at offset 7 of the record, copying the link word forward, until the link word is zero, then jumps through the pointer in a6.
- `frag_bchg_bvs_bcc_bcs_bra_2`: Short code fragment that flips bit d3 of the memory just below a6 (moving a6 down), then branches if the overflow flag is set, then branches if the carry flag is clear, then branches if the carry flag is set, then jumps to another point in the code.
- `compute_size_and_invoke_two_handlers`: Computes a value as (a1 plus 16) shifted right by 2 and stores it at offset 12 of a1.
- `call_handler_with_offset_field`: Reads the longword at offset 8 of a1 into d1, then calls through a5 with command code 24 and a pointer from offset 784 of a4.
- `validate_pointer_and_dispatch_handler`: Tests whether d1 is zero; if nonzero it branches forward.
- `swap_entry_into_indexed_table`: Reads the longword at offset 4 of the parameter block in a1, shifts it left by 2 to form an index, stores the value from offset 632 of a2 into the table at a0 plus that index, then stores the original pointer from a1 into the same slot and writes the offset-4 value back to offset 632 of a2 before jumping through a6.

### NewCLI

- `reallocate_and_copy_table_data_7`: Calls another routine to determine a size, then reallocates a memory block by copying existing data to a new location and updating a pointer in a structure.
- `transfer_register_and_branch_4`: Moves a 32-bit value from register d1 to register d0 and performs a short branch to another routine.

### Echo

- `find_max_and_prepare_buffer_5`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_d1_to_d0`: Moves the value in d1 to d0 and then performs a short branch to another location.

### Lab

- `tiny_eor_rts`: Small routine of 2 instructions that exclusive-ors d0 into d0, then returns.

### Skip

- `find_max_and_prepare_buffer_6`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_long_word_and_branch`: Copies a 32-bit value from register d1 to register d0 and then performs a short branch to another routine.

### Execute

- `find_max_and_prepare_buffer_7`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_long_word_and_branch_2`: Moves a 32-bit value from register d1 to register d0 and then performs a short branch to another routine.

### makedir

- `find_max_and_prepare_buffer_8`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_to_register`: Copies the contents of a 32-bit register into another 32-bit register and branches to another routine.

### CD

- `reallocate_and_copy_table_data_2`: Calls another routine to determine a size, then performs a memory reallocation by copying data to a new location and updating a pointer in a structure.
- `transfer_data_and_branch`: Moves a 32-bit value from register d1 to register d0 and then branches to another routine.
- `toggle_bit_then_init_tables`: Toggles a single bit in a byte at the address held in a1, selected by the low three bits of d0, then stores pointers into the structure at a2 at offsets 608 and 612 and zeroes the longword at offset 608 (decimal 608 region) of the same structure.
- `conditionally_stores_longword_then_calls`: Makes a series of calls through the function pointer in a5 and stores longwords into a structure at a2 offsets 608 and 612 when the tested values are zero or negative.
- `dispatches_indirect_calls_on_flags`: Makes a series of indirect calls through a function pointer held in a register, conditionally stores a longword from a4 into the structure at a1 offset 440 when d1 is zero, and checks a longword in a table indexed by a field of the structure in a2 for a negative value.

### EndIf

- `return_zero`: Clears register d0 and returns immediately.

### If

- `reallocate_and_copy_table_data_3`: Calls another routine to determine a size, then performs a memory reallocation by copying data from an old table to a new location and updating a pointer in a structure.
- `move_and_branch_5`: Copies a longword from register d1 to d0 and then branches to another location.

### LoadWB

- `execute_library_sequence`: Calls a library function, then performs a string parsing loop to populate a buffer, and finally calls two more library functions and another routine.
- `execute_library_calls`: Calls three different library functions using pointers from a structure and a table, then returns.
- `call_library_functions_twice`: Calls two different library functions using the same address offset from a pointer in a4, then returns.
- `execute_library_call`: Loads a pointer into a1, calls a routine using a pointer from a6, stores the result in an offset of 8 from a6, and if the result is zero, branches to another routine before returning.
- `initialize_workbench_loading`: Performs a series of initialization checks and calls, including XORing a global buffer with a constant and invoking various table-based or string-based routines to set up workbench loading.
- `compare_strings_byte_by_byte`: Compares two null-terminated strings byte by byte, returning a negative value if the first is lexicographically less than the second, a positive value if greater, and zero if they are equal.
- `build_linked_list_from_table`: Walks a table of pointers using the argument as an index, allocates a node via another routine, links the nodes into a chain, writes a value obtained from another routine into each node, and returns the head of the chain, stopping when the table entry is zero or allocation fails.
- `call_write_2`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input_2`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_2`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_dup_lock`: Library stub: loads its arguments and the dos library base, calls DupLock and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_find_task_2`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_put_msg_2`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_get_msg_2`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_wait_port_2`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `call_close_library_2`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_set_function`: Library stub: loads its arguments and the exec library base, calls SetFunction and returns its result to the caller.
- `call_open_library_2`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_copy_mem`: Library stub: loads its arguments and the exec library base, calls CopyMem and returns its result to the caller.
- `compare_memory_blocks`: Compares bytes from two memory locations, using a byte at offset 46 of the program counter as a condition, and branches if the bytes are not equal.
- `restore_registers_and_return_10`: Loads a constant into a2, restores a0 and a1 from the stack, pushes a constant from the program counter onto the stack, and returns.
- `execute_task_via_pointer`: Pushes a pointer from the stack to the stack, calls a routine at an address stored in a longword, and restores the stack pointer before returning.
- `call_global_and_checksum_buffer_2`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `store_byte_and_return`: Stores the byte from register d0 into the memory location pointed to by a3 and increments a3 before returning.

### Wait

- `find_max_and_prepare_buffer_9`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `transfer_register_to_register_2`: Moves a 32-bit value from register d1 to register d0 and branches to another routine.
- `parse_entity_string_attributes_2`: Iterates through a sequence of bytes from a data structure to convert ASCII numeric characters into integer values, while performing validation checks on the character ranges and updating various fields within a structure.
- `process_attribute_table_data`: Fetches an index from a structure, retrieves a byte from a table using that index, and enters a loop to process subsequent bytes.
- `test_and_copy_scaled_attribute`: Shifts a longword from a pointer in a1 left by two bits, tests a bit at an offset determined by this value within a structure in a0, and if non-zero, copies a longword from an offset in a1 to another offset in a1 before branching to another routine.
- `calculate_scaled_attribute_difference`: Divides a longword at offset 216 of a structure by two and stores the result at offset 212, then calls another routine to perform a calculation with the value 60, subtracts that result from the original value at offset 220, and stores the final difference at offset 208.
- `parse_entity_string_attributes`: Retrieves an index from a table and uses it to fetch a string from a data structure, then performs a series of checks and arithmetic to parse numeric values from that string into a structure.
- `validate_and_update_index_2`: Checks if two bytes retrieved from a table at offsets 220 and 236 of a structure in a1 fall within specific ranges, and if both conditions are met, calls another routine with a value of 3 in d1 and a constant in d0.
- `update_entity_attributes_and_counters`: Reads bytes from a table using an index in a structure, performs arithmetic with a constant of 48, and stores the results in offsets 236, 224, and 228 of that structure.
- `execute_conditional_sequence_3`: Sets a value of 60 at offset 364 of a structure in a1 and a value of 1 at offset 368, then enters a loop that calls a routine multiple times using parameters from a structure in a2 based on the results of those calls and values stored in a1.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Port-Handler

- `initialize_complex_structure`: Initializes a large structure by setting various offsets with calculated values, then performs multiple conditional calls to library functions to populate the structure based on data from a table.

### Disk-Validator

- `process_data_structures`: Performs complex manipulations on multiple data structures, including calling several routines via a function pointer in a6, updating various offsets in a structure in a1, and performing conditional bitwise operations and memory writes based on values retrieved from a2 and a0.

### Ram-Handler

- `copy_memory_wrapper`: Calls a function at an offset from a library pointer in a6 to copy memory from a source in a2 to a destination in a0, then returns the difference between the original and new destination pointer.
- `update_unit_status_and_clear_buffer`: Updates a unit status table with a value from a structure, sets a constant string 'SOS' at a specific offset, and clears a range of memory in a buffer using a loop.
- `initialize_unit_status_and_string`: Updates a table entry with a value from a structure, sets a constant string 'SOS' at a specific offset in another structure, and enters a loop that clears subsequent entries in a table based on a count stored in a structure.
- `initialize_unit_object_data`: Retrieves a value from a structure, uses it to index into a table to store a pointer and a constant string, and then performs a series of conditional checks based on the retrieved value to execute various sub-routines.
- `execute_dual_subroutine_calls`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 232, and calls a subroutine via a5 with a pointer from a4 offset 1956.
- `execute_dual_parameter_calls`: Loads a value from an offset in a1 into d1, sets d0 to 232, and calls a routine via a5.
- `dispatch_parameterized_function_call`: Loads three values from a structure pointed to by a1 into registers d1, d2, and d0, then calls a function using a pointer from a2 and a function pointer from a5.
- `dispatch_event_handler_2`: Calculates an index from a value at offset 200 of a structure in a1, uses it to fetch a sub-index from a table in a0, and calls a function twice with different parameters and offsets to handle the resulting event type.
- `dispatch_event_handler_3`: Calculates an index from a value at offset 200 of a structure in a1, uses it to fetch a sub-structure from a table in a0, and calls a function with specific parameters.
- `fetch_and_dispatch_event`: Fetches an index from a pointer in a1, scales it, and uses it to retrieve four values from a table in a0.
- `update_object_state_via_table_2`: Retrieves an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and updates the structure in a1 with the result.
- `invoke_subroutine_with_parameters`: Loads a value from an offset of 460 in a2 into d3, clears d2, loads a value from an offset of 200 in a1 into d1, sets d0 to 220, loads a pointer from an offset of 196 in a2 into a4, and calls a subroutine via the address in a5.
- `execute_dual_parameter_calls_2`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 232, and calls a function using a pointer from a structure in a2.
- `dispatch_entity_event_handler`: Retrieves an index from a structure in a1, uses it to fetch three related values from a table in a0, and performs two calls to a function in a5 with different parameters.
- `update_entity_state_via_table`: Fetches an index from a structure in a1, uses it to retrieve three related values from a table in a0, and performs two calls to a function in a5 with different parameters and data pointers.
- `update_object_state_via_table`: Calculates an index from a value in a1, uses it to fetch three pointers from a table in a0, and calls a function twice with different parameters and offsets.
- `dispatch_resource_request`: Calculates an index from a value at offset 200 of a structure in a1, uses this index to fetch three different values from a table in a0, and performs two consecutive calls to a function pointer in a5 using different parameters and structure offsets.
- `update_entity_state_via_table_2`: Retrieves an index from a structure in a1, uses it to fetch three related values from a table in a0, and performs two calls to a function in a5 using specific constants in d0.
- `dispatch_event_handler_4`: Fetches an index from a structure in a1, uses it to retrieve a value from a table in a0, and then performs a series of conditional calls to a function in a5 based on that value.
- `update_ram_handler_state_3`: Calculates an index into a table using a value from a structure, calls another routine with a pointer to a memory area, and updates two longwords in the original structure with the returned value and the original value.
- `update_ram_handler_state`: Calls a subroutine twice using parameters passed via registers and a pointer in a4, then updates two different offsets in a structure pointed to by a1 and a2 using values retrieved from the first call.
- `update_object_property_via_table`: Uses a value from a structure in a1 to index into a table in a0, then calls a function with a constant parameter.
- `execute_conditional_subroutine_calls`: Checks a value at offset 600 of a structure in a2; if zero, it performs three sequential calls to a subroutine using parameters passed via d1, d2, and d3, then branches to another routine.
- `update_ram_handler_state_2`: Performs two sequential calls to a function using different parameters; the first call uses a value from an offset in a1 and a constant of 232, while the second call uses a value from an offset in a2 and a constant of 216.
- `dispatch_event_type_handler`: Retrieves an index from a structure, uses it to look up a type value in a table, and executes a series of conditional branches that call a handler routine based on that type.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_event_handler_6`: Loads a value from a pointer in a1, uses it to index into a table pointed to by a2, and calls a subroutine to process the resulting event type through a large conditional branch structure.
- `execute_indirect_function_call_2`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 216, loads a pointer from an offset of 196 in a2 into a4, and calls a function via a pointer in a5.
- `dispatch_event_type_handler_5`: Fetches a value from a structure at offset 200, uses it to index into a table to retrieve a sub-index, and then performs a series of conditional subroutine calls based on that sub-index.
- `dispatch_event_type_handler_3`: Compares a value loaded from offset 200 of a structure in a1 against several constants and branches to specific subroutines based on the match.
- `dispatch_event_type_handler_4`: Compares a value in register d1 against several constants and branches to different subroutines based on the match; otherwise it returns.
- `dispatch_event_type_handler_2`: Compares a value in register d1 against several constants and branches to different routines based on the match.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `allocate_memory_for_parameter_block`: Computes sizes from offsets 24 and 60 of the parameter block in a1, stores them at offsets 20 and 56 respectively, sets offset 144 to negative one, then calls a handler with function code 160 using an address derived from offset 3336 of a4; if the returned pointer in d1 is zero it returns zero through a6.
- `allocate_memory_block`: Loads the size from offset 20 of the parameter block in a1 into d3, the source pointer from offset 4 into d2, and the destination address from offset 8 into d1, then calls a handler at offset 160 from a base loaded into a4 with function code 160.
- `frag_move_lea_jsr_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `reallocate_and_copy_memory_block`: Loads the size from offset 20 and the address from offset 8 of the structure in a1, calls a handler with function code 160 to reallocate; if successful it adds 25 to the value at offset 608 of a2 to form a new address, loads the size from offset 56 of a1, and calls the handler again with function code 160 using the pointer at offset 460 of a2.
- `clear_field_and_allocate_memory`: Clears the longword at offset 144 of the structure in a1, then loads the size from offset 20 into d2, the address from offset 8 into d1, and calls a handler with function code 160 using a base address loaded from offset 2624 of a4.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 45 into d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `process_command_entry`: Processes a command entry by reading an index from offset 8 of the structure in a1, scaling it by four, and storing value 2 at offset 176 while clearing offsets 180 through 188.
- `process_command_input_loop`: Calls a handler multiple times with different function codes (20, 32, 24) and offsets to read characters from an input buffer at offset 12 of the parameter block in a1.
- `allocate_block_for_parameter_entry`: Calls a handler with function code 20 using an address derived from offset 2428 of a4, stores the returned pointer into offset 8 of a1, computes a value from offset 24 of a1 shifted right by 2 and stores it at offset 20 of a1; if the allocation returned zero it returns zero through a6.
- `validate_and_display_string`: Calls a handler with function code 68 three times: first to read a character from the buffer at offset 20 of the parameter block in a1, then to copy data using offsets from fields 4 and 8, and finally to display text indexed by field 20.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `allocate_node_and_check_result`: Copies the longword at offset 4 of the table entry in a1 into d1, then calls through a5 with command code 32 and a pointer derived from a4.
- `set_up_linked_list_node`: Copies the longword at offset 4 of the table entry indexed by field 12 of a1 into field 16, then stores -3 at offset 8 of that new entry.
- `allocate_node_and_store_result`: Copies d3 into d2, loads the longword at offset 4 of the parameter block in a1 into d1, adjusts a4 by negative 104, calls through a5 with command code 24, then stores d1 into offset 12 of a1.
- `lookup_entry_and_allocate_node`: Reads the index at offset 12 of a1, scales it by 4, and loads the linked-list pointer from offset 4 of that table entry into offset 16.
- `copy_data_between_entries`: Copies the longword at offset 12 of the table entry indexed by field 16 of a1 into offset 20 of the entry indexed by field 12.
- `copy_four_fields_from_table`: Shifts d1 left by 2 and copies four consecutive longwords from offsets 4, 20, 24, and 28 of the table entry in a0 into offsets 16, 20, 24, and 28 of the parameter block in a1.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `compute_allocation_span_fields`: Computes two span values for the allocation structure in a1: stores (value at offset 32 minus value at offset 24 plus one) into offset 40, and (value at offset 8 minus value at offset 36) into offset 44.
- `lookup_index_and_allocate_on_failure`: Scales the longword at offset 20 of a1 left by 2, reads the longword at that index in the table in a0, and stores it at offset 52 of a1.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `clear_table_slot_and_set_type_field`: Stores the constant 488 decimal into offset 56 of a1, then scales offset 52 left by 2 and clears the longword at that index in the table in a0.
- `store_pointer_into_indexed_table_slot`: Scales the longword at offset 20 of a1 left by 2 and stores the longword from offset 52 of a1 into the table in a0 at that index.
- `initialize_allocation_size_fields`: Stores the constant 495 decimal into offset 32 of a1, then stores 8 into offset 24.
- `compute_allocation_address_and_call`: Copies the longword at offset 44 of a1 into offset 48, then tests offset 12; if zero it branches forward.
- `advance_allocation_and_update_bounds`: Computes an address from offsets 4, 36, 20, and 24 of the parameter block in a1, then calls through a5 with command code 64.
- `copy_fields_from_indexed_entry`: Scales d1 by 4 and uses it as an index into the table at a0, copying longwords from offsets 4, 20, and 24 of that entry into offsets 12, 16, and 20 of a1 respectively.
- `traverse_linked_list_accumulating`: Loops by reading the next-pointer at offset 0 of the table entry indexed by field 24 of a1, adding the value at offset 4 of that entry plus 1 minus 8 to the accumulator in field 28, and repeating until field 24 equals field 16.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `compute_end_position_and_store`: Reads offset 24 of a1, scales by 4, adds the longword at offset 4 of the indexed table entry plus offset 20 of a1, then subtracts 7 to produce a new position stored at offset 28.
- `store_end_position_in_entry`: Stores field 24 of the parameter block in a1 into offset 20 of the table entry indexed by the value at offset 0 of a1.
- `initialize_node_fields_and_call_handler`: Computes two values by adding constants 20 and 56 to the pointer in a1, right-shifts each by 2, and stores them at offsets 16 and 52 of the structure.
- `frag_move_moveq_lea_jsr_tst_bne_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_two_nodes_and_check`: Calls through a5 twice with command code 120: first with d3 from offset 52, d2 from offset 4, and d1 from offset 88 of a1, storing the result into offset 88; then with d2 from offset 52.
- `copy_global_pointer_and_call_handler`: Copies the long at offset 376 of a2 into offset 100 of the structure in a1, then loads values from offsets 16, 12, and 92 of a1 into d3, d2, and d1 respectively.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `call_handler_twice_with_different`: Loads the longword at offset 16 of a1 into d1, adjusts a4 by negative 5A0 hex, calls through a5 with command code 78, then tests d1; if nonzero it branches forward.
- `compare_fields_and_allocate_node`: Compares the longwords at offsets 88 and 92 of a1; if they differ it branches forward.
- `swap_table_entries_and_scan_bytes`: Calls through a5 with values from offsets 52 and 88 of a1, then swaps long entries between two indexed positions in the table at a0 using scaled indices from offsets 100 and 92.
- `frag_move_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `compute_index_and_allocate_node`: Adds 20 to the address in a1, shifts right by 2 to compute an index, and stores it at offset 16 of a1.
- `validate_type_and_check_flag`: Copies the long at offset 608 of a2 into offset 8 of the structure in a1, then scales it by 4 and compares the indexed entry at a0 with the constant 2.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_3`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `allocate_block_and_copy_data`: Reads a value from offset 16 of the indexed structure at a0, decrements it, and stores related values at offsets 52 and 56 of a1.
- `initialize_entry_fields_from_table`: Scales d1 left by 2 to index into the table in a0, copies the longword at that scaled offset plus 8 into offset 4 of a1.
- `check_flag_and_byte_threshold`: Tests whether offset 8 of a1 is zero; if so it branches forward.
- `call_handler_twice_with_structure_fields`: Scales the value at offset 0 of a1 by 4, reads a long from offset 28 of the indexed table entry into d2, then calls through a5 with d0 set to 72 and a4 adjusted by negative 2456.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `copy_data_when_pointer_nonzero`: Tests the long at offset 8 of a1; if zero it skips ahead.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `check_type_and_store_counter_entries`: Scales the value at offset 0 of a1 by 4 and compares the indexed entry at a0 with 34; if not equal it branches ahead.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `copy_pointer_and_call_handler`: Scales d1 by 4, copies the long at offset 20 of the indexed entry at a0 into offset 4 of a1, then calls through a5 with d0 set to 20 and a4 advanced by 84.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `manage_linked_list_and_validate_entries`: A large routine that calls through a5 multiple times with various d0 values (28, 24, 60, 64) to allocate or look up nodes.
- `copy_word_between_indexed_slots`: Stores the value at offset 68 of the structure in a1, then loops copying longwords from a source table indexed by a1 base plus offset 8 into a destination table indexed by the value at offset 0 of that structure, advancing an index stored at offset 72 until it exceeds the count at offset 68.
- `frag_move_jmp_6`: Short code fragment that copies the memory at a1 to d1, then jumps to the address in a6.

### serial.device

- `return_immediately`: The routine does nothing and returns immediately.
- `reinit_serial_buffer_fields`: Calls a routine via a pointer in a6 if a1 is non-zero, then updates several fields in a structure at a6 with a value from d2, including setting half-size and quarter-size values.
- `dispatch_table_entry_2`: Writes five to a byte at offset 8 of a structure in a1, compares a word at offset 28 of a1 to eleven, and if greater, clears a word at offset 28 and a byte at offset 31 of a1 before jumping to a table entry.
- `check_and_call_routine`: Checks a bit in a byte at an offset from a1 against a mask, and if the result is non-zero, calls a routine via a function pointer in a6.
- `write_status_byte`: Writes the byte value 253 to an offset of 31 from a1 and then branches to another location.
- `toggle_interrupt_enable_2`: Writes values to the INTENA register to enable and then disable interrupts, calls a routine, and then writes to INTENA again before returning.
- `check_status_type`: Clears a byte at offset 31 of a structure in a1 and branches to different locations based on whether a word at offset 28 of that structure is equal to 2, 3, or 10.
- `clear_status_on_mismatch`: Compares a pointer in a1 with a value at offset 74 of a6, and if they are not equal, clears bit 1 of offset 474 of a6 and clears the pointer at offset 74 of a6.
- `swap_structure_pointers`: Tests bit 6 of a byte at offset 30 of a1; if set, it performs a series of pointer swaps between a structure in a1 and another structure, decrements a 16-bit value at offset 70 of a6, and branches to another location.
- `update_library_and_hardware`: Compares a1 with a value at offset 78 of a6; if they are not equal and the word at offset 28 of a1 is 10, it clears bit 5 of a byte at offset 294 of a6, writes 2048 to a hardware register, calls another routine, clears a value at offset 78 of a6, clears bit 4 of a byte at offset 296 of a6, and branches to another location.
- `unlink_second_queue_request`: If a bit is set in a byte at offset 30 of a structure in a1, it unlinks that structure from a list, decrements a counter in a6, and calls a routine via a pointer in a6 if a bit is not set.
- `call_library_vector_480`: Library stub: loads a library base from a global variable and calls the library function at offset minus 480 of that base, returning its result to the caller.
- `set_status_bit_2`: Sets d0 to 0; if the word at offset 32 of a6 is non-zero, it sets bit 6 of a byte at offset 296 of a6 and returns.
- `invoke_vectors_then_unlink`: Calls several routines via pointers in a6 and a structure, copies a longword from a field at offset 426 of a6 as the return value, then unlinks a block from a doubly linked list by updating the surrounding pointers.
- `exchange_list_nodes`: Clears a 32-bit value at offset 50 of a1, loads a 32-bit value from offset 54 of a1 into d1, and if d1 is not zero, checks two values in a6; if certain conditions are met, it clears bit 0 and sets bit 6 of a byte at offset 48 of a1, performs a pointer exchange between a1 and a structure at offset 258 of a6, increments a 16-bit value at offset 112 of a6, and calls a routine at offset -180 of a6.
- `process_serial_data_2`: It saves d2 and a6 to the stack, loads a pointer from a1 into a6, and if a longword at offset 116 of a6 is zero, it performs several operations including updating a pointer at offset 116, decrementing a word at offset 112, clearing a longword at offset 144, and setting or clearing bits in a structure at offset 48.
- `process_serial_status`: Checks a value at offset 56 of a6, and if it is non-zero, performs several bit tests on offsets 472, 69, 445, and 472 of a6, and if certain conditions are met, clears bit 0 of d0 using a byte from offset 66 of a6.
- `test_bit_and_branch_2`: Tests bit 0 of a byte at offset 445 of a structure in a6 and branches to different locations based on the result.
- `set_byte_and_branch_2`: Calls a routine, and if the result is zero, sets a byte at offset 31 of a structure in a1 before branching.
- `process_serial_data`: Loads a byte from offset 66 of a6 into d1, clears bit 0 of d0, and moves a 32-bit value from offset 54 of a1 to a location pointed to by offset 82 of a6; it then enters a loop that decrements d1 and compares a byte from a table to d0, and if the loop completes, it clears several bits in a6 and a1 and calls a routine at offset -378 of a6.
- `restores_registers`: restores d2 and a6 from the stack and returns.
- `test_bit_in_value`: Performs bitwise transformations on d0 to derive a bit index, then tests that bit against a value retrieved from an offset in a6, returning based on the result.
- `clear_status_bit`: Clears bit 2 of a byte at offset 470 of a structure in a6, and if bit 2 was already clear, stores the value of 15 in a byte at offset 31 of a structure in a1, then branches to another routine.
- `clear_bit_and_set_byte`: Clears bit 7 of a byte at offset 470 of a structure in a6 and, if the bit was already clear, sets a byte at offset 31 of a structure in a1 before branching.
- `modify_status_byte`: Sets a byte at offset 31 of a structure in a1, tests bit 0 of offset 470 of a6, and if set, sets a different byte at offset 31 of a1 and clears offset 478 of a6.
- `process_serial_interrupt`: Clears bit 6 of a byte at offset 470 of a structure in a6, and if bit 0 of a byte at offset 69 of a6 is set, it clears bit 2 of a byte at offset 472 of a6 after comparing a byte from offset 66 of a6 with a byte at offset 35 of a6.
- `disable_serial_interrupts`: It compares a byte at offset 34 of a6 with d1, and if the byte at offset 472 of a6 has bit 2 set, it clears bit 2 of that same byte and writes the value 32769 to the INTENA hardware register.
- `test_serial_bits`: Tests bit 5 of an offset in a6, bit 1 of another offset in a6, and bit 8 of d0, and calls another routine if bit 1 is set and bit 8 is not clear.
- `test_status_bit`: Tests bit 8 of d0, and if bit 8 is set, branches to another routine; otherwise it branches to another routine.
- `test_bit_and_branch`: Tests bit 0 of a byte at offset 445 of a6 and branches to another location.
- `set_bit_and_move_pointer`: Sets bit 7 of a byte at offset 470 of a structure in a6 and, if a longword at offset 62 of that structure is non-zero, moves a longword from offset 42 to offset 62 before branching.
- `process_data_buffer`: Compares two longwords at offsets 54 and 58 of a structure in a6, and if the first is not less than or equal to the second, stores a byte from d0 to a pointer at offset 42 of a6, increments offsets 42 and 58 of a6, and then performs a series of pointer manipulations and conditional branches.
- `transfer_pointer_and_call_2`: Moves a longword from offset 42 of a6 to offset 62 of a6, calls a routine using a pointer from a6, and restores registers before returning.
- `clear_hardware_bit`: Moves a byte from offset 34 of a6 to offset 473 of a6, clears bit 3 of offset 472 of a6, and if bit 2 of offset 69 of a6 is set, clears bit 6 of the hardware register at offset bf d000.
- `configure_interrupts`: Moves a byte from offset 35 of a6 to offset 473 of a6, sets bit 3 of a byte at offset 472 of a6, tests bit 2 of a byte at offset 69 of a6, and if set, sets bit 6 of a hardware register and writes 32769 to a hardware register before returning.
- `clear_status_byte`: clears a byte at an offset from a6 and returns.
- `toggle_device_bit`: Tests bit 6 of offset 470 of a6 and sets it if it is not set, then prepares a structure in a1 to call a routine at offset 20 of a1 using a pointer from a6, and finally updates offset 31 of a1 based on the return value in d0.
- `update_serial_config`: Saves d2, a3, and a6 to the stack, sets a6 to a1, clears bit 6 of a byte at offset 470 of the structure in a6, and if bit 6 was set, tests bit 0 of the word at the address in the custom device register and, if non-zero, sets bit 2 of a byte at offset 470 of the structure in a6 before branching to another routine; otherwise it branches to another routine.
- `call_subroutine_via_offset`: Loads the address at offset 386 of a6 into a0, calls another routine, and branches to another location.
- `set_status_bit_3`: Sets bit 0 of a byte at offset 470 of a structure in a6 and branches to another routine.
- `swap_structure_pointers_3`: Clears offset 32 of a1, and if offset 36 of a1 is non-zero, performs a series of pointer swaps between a structure in a1 and another structure, then increments a 16-bit value at offset 72 of a6.
- `handle_interrupt_status`: Tests bit 2 of a byte at offset 69 of a6; if set, it calls another routine, tests a byte at offset 31 of a1, and if non-zero, sets bit 4 of a byte at offset 30 of a1, clears a 32-bit value at offset 94 of a6, copies two pointers from a1 into a6, and writes 32769 to two hardware registers.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `check_serial_status`: Reads a byte from a hardware register, checks if bits 3 and 4 are set, and if so, writes the value 13 to an offset of 31 in a structure pointed to by a6.
- `update_serial_state`: It tests a byte at offset 473 of a1, saves d2 and a6 to the stack, and if several conditions regarding bits in a6 and a1 are met, it decrements a word at offset 470 of a6, performs a left shift on a word from offset 462 of a6, and calls another routine.
- `update_serial_register_2`: Writes 504 to an offset in a6, loads a byte from a pointer in a6 into d0, and if a value at offset 36 of a1 is positive, decrements a value at offset 94 of a6.
- `update_serial_status_2`: Compares a value in a structure to a register, sets a bit in the interrupt request register, and performs conditional bit tests and clears on a structure in a6 before returning.
- `update_serial_register`: Calls another routine, sets a bit in a byte from offset 67 of a6 and writes the result to the serial data register, increments offsets 86 and 94 of a6, and then performs a loop to compare a byte against a value in a table before calling another routine via a pointer in a6.
- `rotate_serial_buffer_node`: Updates a linked list by replacing a node with a new one, modifies status bits in the node structure, and calls another routine if a specific field equals ten.
- `enable_interrupts`: Saves registers to the stack and writes the value 1 to the INTENA hardware register.
- `update_interrupt_mask`: Writes 1 to the interrupt enable register, clears d1, loads a byte from offset 417 of a1 into d1, performs a bitwise OR between d1 and a word from offset 412 of a1, clears the byte at offset 417 of a1, writes d1 to the interrupt mask register, and branches based on the value at offset 78 of a1 or the value at offset 72 of a1.
- `reconfigure_serial_interrupts`: Enables interrupts via the hardware register, updates several longword fields in a structure, and then disables interrupts before branching to another routine.
- `call_subroutine_and_branch`: Calls a subroutine and then performs a branch.
- `copy_structure_fields`: Copies a longword from offset 38 of a structure in a6 to offset 42 of the same structure, copies it again to offset 46, and clears the longword at offset 58.
- `handle_serial_event`: If the longword at offset 46 of a6 is non-zero, it sets bit 2 of offset 1d8 of a6; then, if the longword at offset 4a of a6 is non-zero, it calls another routine before branching to another location.
- `clear_interrupt_flag`: Clears bit 2 of offset 440 of a6, and if a longword at offset 74 of a6 is non-zero, calls another routine and writes the value 32769 to offset 156 of a6.
- `toggle_interrupt_enable`: Writes 2049 to the interrupt enable register, calls another routine, and then writes 34817 to the interrupt enable register.
- `clear_serial_buffers`: Pushes a1 to the stack, loads the address of offset a2 of a6 into a0 and calls another routine, loads the address of offset b0 of a6 into a0 and calls another routine, clears offset 46 of a6, and restores a1 from the stack before returning.
- `transfer_pointer_and_call`: Copies a longword from a1 to a0, stores a0 at offset 4 of a1, and if d0 is not zero, calls a subroutine and then branches back to the start of this routine.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `set_serial_parameters`: Sets bit 5 of an offset 30 in a structure in a1, writes 254 to offset 31, and if bit 0 of offset 30 is not set, calls a routine via a pointer found at offset 98 of a structure in a6; otherwise it returns.
- `modify_status_and_branch`: Loads a byte from offset 194 of a0, masks it, checks bits in a6, sets bit 4 of the masked byte, stores it at offset 81 of a1, copies a byte from offset 470 of a6 to offset 80 of a1, masks it, copies a longword from offset 58 of a6 to offset 32 of a1, and branches to another routine.
- `test_status_bits`: Clears bit 0 of offset 30 of a1, tests bit 3 of offset 79 of a1, and then checks if the longwords at offsets 72 and 78 of a6 are non-zero.
- `update_serial_status`: Loads a longword from a global variable into a register, calls another routine, and if a specific byte in a structure is non-zero, updates a global pointer, sets bit 5 of a byte at offset 471 of a structure in a6, and writes a value to the interrupt enable register before branching to another routine.
- `clear_structure_field`: Calls a routine via a pointer found at offset 98 of a structure in a6 and then clears the longword at offset 78 of that structure.
- `clear_uart_break_and_reply`: Clears bit 5 of a byte at offset 470 of a1, and if bit 5 was set, a non-zero value is in a6, and a short at offset 1c of a pointer in a1 is 10, it sets bit 1 of the byte at offset 470 of a6, clears a 32-bit value at offset 78 of a6, writes 2048 to a global variable, calls a routine via a pointer, and sets a global variable to 32769.
- `start_timed_read_request`: Writes one to the interrupt enable register, stores a 32-bit value from d0 at offset 146 of a structure in a6, sets a 16-bit value at offset 13e to nine, calls a routine via a pointer, and if a byte at offset 31 of a1 is non-zero, sets that byte to 11.
- `modify_status_byte_2`: Tests bit 7 of an offset in a1, and if set, sets bit 7 of an offset in a6, clears bit 2 of an offset in a6, and calls another routine if bit 3 of an offset in a6 is set.
- `check_and_set_status_byte`: Clears bit 7 of a byte at offset 69 in a structure, then performs several conditional checks on bits and values at offsets 49, 48, and 30 of structures in a6 and a1, finally setting bit 0 of a byte at offset 31 in a1 if certain conditions are met.
- `toggle_interrupt_enable_and_call_routine`: Disables interrupts by writing to the INTENA register, calls another routine, re-enables interrupts by writing to the INTENA register, and then branches to another routine.
- `validate_and_update_device_parameters`: Validates three bytes and a longword within a structure, updates several fields in a second structure based on bit tests, and calls two subroutines before writing a byte to offset 31 of the input structure.
- `compute_unit_channel_masks`: Calculates a 16-bit mask based on a byte at offset 77 of a1, modifies it based on a byte at offset 78 of a1 and a bit in a byte at offset 69 of a6, stores the result in a structure in a6, and calls two other routines to store results at offsets 468, 466, and 464 of a6.
- `fetch_table_value`: Checks bit 0 of an offset 69 in a structure in a6; if set, it decrements d0, shifts it left by 1, and uses the result to fetch a word from a table located at a specific offset relative to the program counter.
- `set_byte_and_branch`: Writes 5 to offset 31 of a1 and branches to another routine.
- `calculate_scaled_division`: Loads a longword from offset 450 of a6 into d0 and d1, shifts d0 left by 3, subtracts d1 from d0, compares d0 to 65535, and if not less than or equal, performs a series of shifts and a division before branching back.
- `configure_serial_device_2`: Calls a library function, then if successful, sets values in a structure and calls two more library functions, including one with a zero argument and one with a one argument.
- `load_serial_pointers`: Loads two addresses into a0 and a3 from offsets of a6 and calls another routine twice before branching to another location.
- `store_pointer`: Stores the longword in a0 into offset 16 of a structure pointed to by a1.
- `update_serial_structure`: Writes the value 16 to offset 9 of a structure in a0, stores 56 at offset 16 of the structure in a0, and copies the contents of a3 and a6 to offsets 18 and 14 of that structure before returning.
- `initialize_serial_parameters`: Writes 56 to offset 16 of a structure in a1, sets bytes at offsets 9, 14, and 8 to 0, 1, and 4 respectively, and calls a library function using a pointer from a6.
- `configure_serial_device`: Library code that performs several subroutine calls to set up device parameters, calls a library function using a pointer from a6, and writes a value to the INTENA hardware register.
- `call_library_vector_162`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `clear_d0_and_branch`: Clears the d0 register and performs a short branch to a previous instruction.

### dk

- `modify_d0_and_memory`: Performs several bitwise OR operations on d0 and subtracts 0 from a 16-bit value at offset 76 of a structure in a6 using d0 as an index.

### is

- `clear_d0_and_decrement_a6`: Performs three bitwise OR operations on d0 and subtracts 0 from the address stored in a6.

### d

- `execute_thirteen_instructions`: Performs thirteen instructions without a return or a loop.

### e

- `initialize_keymap_data`: Clears a 16-bit value in a global variable using a zeroed register as an index, then performs a series of byte-wise logical OR operations on the same register with various constants.

### f

- `clear_d0_and_decrement_stack`: Clears the lower byte of register d0 three times and subtracts zero from the value pointed to by the address in register a6.

### cdn

- `initialize_keymap_data_2`: Clears a 16-bit value in a global variable using an offset of 76 from a base pointer in a6 and performs a series of byte-wise logical OR operations on the d0 register with various constants.

### usa0

- `initialize_program_execution`: Sets the initial state of the processor and prepares the environment for the main program execution before returning.

### i

- `clear_d0_and_decrement_a6_2`: Clears the byte in d0 three times and subtracts zero from a 16-bit value at the address pointed to by a6, decrementing a6.

### usa1

- `clear_d0_and_decrement_a6_post_inc`: Clears the byte in d0 three times and subtracts zero from a 16-bit value at the address pointed to by a6, then increments a6.

### usa2

- `tiny_ori_ori_ori`: Small routine of 3 instructions that merges 0 into d0, then merges 0 into d0, then merges 0 into d0.

### n

- `initialize_keymap_n`: Clears d0 three times, subtracts zero from a 16-bit value at offset 76 of a structure using d0 as an index, and then writes several specific bytes into d0.

### s

- `initialize_keymap_data_3`: Clears a 16-bit word in a global variable using a zeroed register and then performs a sequence of byte-wise logical OR operations to populate a register with a specific bitmask pattern.

### gb

- `initialize_keymap_gb`: Clears d0 three times, subtracts zero from a 16-bit value at offset 76 of a structure pointed to by a2 using d0 as an index, and then writes several specific bytes into d0.

### ch1

- `initialize_keymap_ch1`: Clears d0 three times, subtracts 76 from a 32-bit value in d5, and then writes several specific bytes into d0.

### ch2

- `modify_data_register_sequence`: Subtracts seventy-six from a long word in register d5 and performs a series of logical OR operations on register d0 using several constant byte values.

### parallel.device

- `process_parallel_handler`: Sets d0 and d1 to 97, performs conditional branches based on status flags, and if certain conditions are met, writes specific bytes to the address in a0 and the address in a2, then clears bit 0 of a byte at the address pointed to by a6.
- `update_parallel_device_state`: Clears a byte at offset 118 of a structure, checks bit 5 of a byte at offset 53 of a structure, and if certain conditions are met, increments a word at offset 32 of a structure, moves a byte to offset 53 of a structure, sets bit 4 of a byte at offset 118 of a structure, and moves two longwords into offsets 54 and 58 of a structure.
- `decrement_port_counter`: Clears a byte at offset 31 of a structure in a1, decrements a word at offset 32 of a structure in a6, and if it reaches zero, clears several fields in a6 and calls a library function.
- `tiny_move`: Small routine of 1 instruction that copies 144 to d0.
- `call_library_vector_18`: Library stub: loads a library base from a global variable and calls the library function at offset minus 18 of that base, returning its result to the caller.
- `write_parallel_byte`: Writes the byte value 253 to offset 1f of a1 and branches to another location.
- `clear_request_list`: Loads the value sixteen into d0, calls another routine, compares a pointer in a1 with a value at offset 38 of a6, and if they are not equal, clears the value at offset 38 of a6 before branching.
- `remove_request_from_list_and_signal`: Unlinks the request at a1 from its list, decrements the port counter, updates status bits, calls the library abort vector and a cleanup subroutine, then returns.
- `frag_move_tst_beq_bset_rts`: Short code fragment that copies 0 to d0, then tests the memory at an offset from a6, then branches if the last result was zero, then sets bit 0 of the memory at an offset from a6, then returns.
- `unlink_and_cleanup_request`: Calls three library routines, unlinks a structure from a list by updating pointers, and calls another library routine.
- `check_parallel_status`: If the longword at offset 24 of a1 is non-zero, it branches to another location; otherwise, it clears offset 20 of a1 and branches to another location.
- `swap_structure_pointers_2`: Clears bit 0 of offset 30 of a1, checks bit 2 of offset 118 of a6, and if set, sets bit 6 of offset 30 of a1 and performs a series of pointer swaps between a1 and a structure in a6 before incrementing a word at offset 114 of a6.
- `update_device_status`: Sets bit 4 of the byte at offset 30 of the structure in a1, stores a long word from that structure at offset 42 of the structure in a6, clears the long word at offset 46, and saves the pointer at offset 38.
- `process_parallel_device_queue`: Decrements a counter in a structure, updates a pointer in a linked list, clears bit 6 of a status byte at offset 30, and calls another routine.
- `handle_parallel_data`: Tests bit 5 of offset 46 of a1 and bit 3 of offset 118 of a6, reads a byte from a hardware register, stores it at a pointer from offset 42 of a6, and performs a loop to compare a byte against a table before returning.
- `update_parallel_device_status`: Copies a longword from offset 46 of a structure in a6 to offset 32 of a1, clears bit 3 of offset 118 in a6 and bit 4 of offset 30 in a1, calls a routine at offset 50 of a6, clears offset 38 of a6, and if offset 114 of a6 is not zero, clears bit 2 of offset 118 in a6 and calls a routine at offset 34 of a6 with d0 set to 16.
- `poll_parallel_device_status`: Reads a byte from a hardware register via a pointer and branches based on the result, then checks bit 3 of a byte at offset 118 of a structure in a6 and branches to another routine or back to the start of this routine depending on the bit state.
- `call_device_handler`: Calls a routine using a pointer from a structure in a6, after loading a longword from a specific offset into d0 and updating a pointer in a1.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `call_library_function_offset_16`: Checks if a value at offset 26 of a6 is non-zero, then calls a library function at an offset of minus 18 from a library base found at offset 22 of a6, passing a pointer from offset 26 of a6 and the constant 16 as arguments.
- `call_library_function_offset_144`: Checks if a value at offset 26 of a6 is non-zero, then calls a library function at an offset of minus 18 from a library base found at offset 22 of a6, passing a pointer from offset 26 of a6 and the constant 144 as arguments.
- `update_handler_pointer`: Loads a pointer from offset 4c of a6 into a1, loads a longword from a1 into d0, and if non-zero, writes d0 back to a1, swaps d0 and a1, stores a0 at offset 4 of the new a1, and if d0 is non-zero, calls another routine before branching to another location.
- `clear_word_at_offset_114`: Clears a 16-bit word at offset 72 of a6 and returns.
- `set_hardware_bits_and_call_library`: Sets bit 5 of an offset 30 byte and sets an offset 31 byte to a specific value in a structure pointed to by a1, then calls a library function at an offset of minus 378 from a library base found at offset 50 of a6.
- `update_global_and_field`: It calls a routine that loads a value into d0, then masks the low three bits of the byte at offset 240 of the CIAB port into d1 and clears those bits there.
- `set_parallel_flag`: Tests bit 2 of offset 76 of a6, and if zero, writes the byte value 1 to offset 1f of a1 before branching to another location.
- `transfer_structure_fields`: Tests bit 1 of a byte at offset 53 of a1; if set, it copies a 32-bit word from offset 54 of a1 to offset 85 of a6 and another 32-bit word from offset 58 of a1 to offset 94 of a6.
- `handle_parallel_queue`: Calls several routines using a pointer in a6, performs a loop that updates a linked list and clears a byte at offset 12 of a structure, and eventually calls two more routines using a pointer from a structure in a6.
- `clear_d0_and_branch_2`: Clears d0 and branches to another routine.

### clipboard.device

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `execute_handler_call`: Saves a0 and a6 to the stack, calls another routine, increments the stack pointer by 8, and returns.
- `call_clipboard_handler`: Saves d0 and a1 to the stack, calls a routine at an address in a pointer, and then increments the stack pointer before returning.
- `dispatch_clipboard_callback`: It pushes a pointer from a1 onto the stack, calls a routine at a specific address, increments the stack pointer, and returns.
- `jump_to_clipboard_handler`: Performs a long jump to the address at offset f76.
- `call_handler_function`: Pushes the value of a1 onto the stack, calls a routine at a specific address, and then returns.
- `dispatch_library_call_2`: Pushes a1 onto the stack, calls another routine, and increments the stack pointer by 4.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `execute_library_loop`: Enters a loop that stores a longword from d3 into a structure at an offset of a pointer in d2 and calls a routine using a pointer from the stack.
- `execute_library_calls_4`: Stores a longword from d3 into a structure at an offset of a pointer in d2, calls two library functions using a pointer from the stack, and then calls a third routine using a pointer from a structure in d2 if a specific byte is non-zero.
- `execute_multiple_library_calls`: Calls two library functions at offsets of minus 138 and minus 432 from library bases stored in a pointer on the stack, then restores registers and returns.
- `update_structure_data`: Calls two routines, then if a returned value is non-zero, it accesses a structure via a pointer in a2 to check a byte at offset 4 of a sub-structure and potentially increments a longword at offset 14 of a different structure pointed to by a3.
- `clear_offset_e_and_call`: Clears a longword at offset 14 of a3, pushes the value at offset 72 of a2 onto the stack, calls a routine, and branches to another routine.
- `clear_and_call_library`: Clears a 16-bit word at offset 94 of a2, calls a library function at offset minus 138 from a library base, and returns d0 with the value of a3.
- `process_pointer_data`: Saves registers, loads a pointer from a stack offset into a2, calls a routine, and if a value at offset 72 of a2 is non-zero, it calls another routine using a pointer from offset 48 of a2.
- `call_library_and_clear_offset`: Pushes the value at offset 72 of a2 onto the stack, calls a routine, clears offset 86 of a2, calls another routine, and returns.
- `dispatch_clipboard_task`: Calls a routine using a pointer from the stack, then if a byte at offset 94 of a2 is not zero and a longword at offset 68 of a2 is not zero, it sets bit 6 of a byte at offset 30 of a4 and calls another routine using values from the stack.
- `compare_pointer_values_2`: It loads a longword from offset 90 of a2 into d0, compares it with a longword on the stack, and if the value on the stack is not lower than d0, it performs arithmetic using values from offset 44 and offset 44 of a2 and the stack.
- `compare_pointer_values`: Checks a value on the stack, performs a logical shift right on a value from the stack, and if a pointer at offset 86 of a2 is non-zero, compares a value in d0 with a longword at offset 14 of a structure in a1.
- `compare_and_branch_long`: Moves a long value from d1 to d0, compares d0 with a long value at offset 14 of a1, and branches if d0 is less than or equal to that value; otherwise, it updates a1 with a pointer from a1 and branches.
- `compare_and_branch_4`: Compares d5 with the result of subtracting d2 from 256, and if d5 is less than or equal to that result, it moves d2 into d4 and branches to another routine; otherwise it returns.
- `copy_bytes_with_limit`: Copies bytes from a table at offset 18 of a1 to a destination at a3 using d4 as an index in a loop, then performs arithmetic using d2, d5, and d0 before branching to another routine.
- `move_word_to_register`: Moves a 16-bit word from d2 to d4 and branches to another routine.
- `copy_bytes_and_compare`: Copies bytes from a table at offset 18 of a1 to a destination at a3 using d4 as an index in a loop, then compares the extended version of d4 against the sum of d1 and d2 before branching to another routine.
- `store_pointer_and_call_library`: Stores a pointer from a1 into offset 86 of a2, calls a library function at offset minus 138 from a library base, and returns d0 with the value of d3.
- `manage_clipboard_data`: Calls several library functions and other routines to manipulate data structures, including conditional loops and stack manipulations based on values in a2.
- `call_multiple_library_functions`: Pushes a value from a global address onto the stack, calls a routine, and if d0 is not 256, clears offset 94 of a2 and calls another routine using a pointer in d4.
- `execute_clipboard_jump`: Pushes the address of a value at an offset of a2 onto the stack, calls a routine, increments the stack pointer, and branches to another location.
- `execute_clipboard_operation`: Clears a word at offset 94 of a2, and if the word is not zero and a longword at offset 68 of a2 is not zero, it sets bit 6 of a byte at offset 30 of a4, calls a routine using a pointer from offset 24 of a6, and calls another routine using a pointer from offset 20 of a6.
- `traverse_structure_list`: It loads a longword from offset 36 of a6 into d2, performs a logical shift right on d2 by 9, loads a longword from offset 36 of a6 into d3, and if a pointer from offset 134 of a2 is zero, it calls another routine and then enters a loop that compares d0 with a longword at offset 20 of a structure in a1.
- `loop_structure_updates`: Contains a loop that tests d4 and compares d0 with a longword at offset 14 of a structure in a1, and if conditions are met, calls another routine and repeats the loop.
- `check_offset_and_branch`: Tests d4 and branches if zero, tests a long value at offset 20 of a6 and branches if less than or equal, then compares 256 minus d3 with a long value at offset 20 of a6; if d3 is less than that value, it moves d3 into d1 and branches, otherwise it moves 256 minus d3 into d0 and branches.
- `copy_bytes_in_loop_3`: Runs a loop that copies bytes from a source at a3 to a destination at an offset of a1 using d1 as a counter, then performs arithmetic on a6 and calls another routine.
- `move_word_to_register_offset`: Moves a 16-bit word from d3 to d1 and branches to another routine.
- `copy_bytes_with_offset_check`: Copies bytes from a table at offset 18 of a1 to a destination at a3 using d1 as an index in a loop, compares the extended d1 against the sum of d2 and d3, and if the condition is met, adds offset 20 of a6 to d5, clears offset 20 of a6, and branches to another routine.
- `call_library_function`: Stores the value from d4 into a structure at offset 86 of a2, calls a library function, moves the result from d5 to d0, restores registers, unlinks a6, and returns.
- `check_bits_and_call`: Calls a routine using a pointer from a stack offset, then checks bits 7 and 0 of a byte at offset 30 of a structure in a2, and if both are zero, calls another routine using a pointer from a2.
- `modify_byte_and_call`: Clears bit 1 of a byte at offset 30 of a2, sets bit 7 of the same byte, calls a library function, and restores a2 before returning.
- `modify_byte_bits`: Clears or sets specific bits in a byte at an offset from a pointer and calls another routine.
- `compare_structure_values`: Loads two structures from offsets 4 and 70 of a0, checks if the pointer at offset 112 of the second structure is null, checks if the pointer at offset 96 of the first structure is null, and compares a longword at offset 48 of the first structure with a longword at offset 48 of the second structure.
- `set_zero_and_branch`: Sets d0 to zero and branches to another routine.
- `set_d0_and_branch`: Sets register d0 to zero and performs a short branch to another routine.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `copy_structure_members_2`: Pushes d2 onto the stack, loads pointers from offsets 8 and 12 of the stack into a0 and a1, moves a long value from offset 16 of a7 into d2, copies values between a0 and a1 at specific offsets, pushes d2 and a1 onto the stack, calls another routine, and returns d2.
- `modify_clipboard_status_byte`: Sets bit 5 of a byte at offset 30 of a structure in a3, and if a byte at offset 66 of a structure in a2 is zero, it clears bit 1 of that same byte and branches; otherwise it branches to another location.
- `modify_clipboard_status`: Sets a byte at offset 66 of a structure in a2, and if a word at offset 64 is zero, it calls a subroutine.
- `clear_d3_and_branch_2`: Clears a 16-bit word in register d3 and performs a short branch to another routine.
- `handle_clipboard_request_2`: Checks if a pointer at an offset of a2 is non-zero, copies a word from a structure to an offset in a2, and if that word is 9, calls three different routines including a library function.
- `call_and_set_word`: Saves a2 to the stack, calls another routine, increments the stack pointer by 4, writes 1 to an offset of 5e of the structure in a2, and branches to another location.
- `handle_clipboard_request`: Compares a word at offset 64 of a structure in a2 to 9, calls two routines, and if a pointer at offset 96 of a4 is non-zero, calls another routine and writes 3 to offset 64 of a2.
- `clear_register_and_branch`: Clears register d3 and branches to another location.
- `update_clipboard_pointer`: Loads a pointer from a structure in a2, and if non-zero, updates a pointer in a2 from a structure in a4, compares a word from a4 to nine, and if they match, calls another routine.
- `process_clipboard_request`: Compares a word at offset 64 of a2 to 2, and if equal, performs several checks on a structure at a4, pushes multiple pointers onto the stack, calls another routine, and updates a value in a4.
- `compare_and_update_offset`: Loads a longword from offset 91 of a structure in a2, adds two longwords from offset 36 and 44 of a structure in a4, compares the result to the value from a2, and if the result is not lower, stores the value from offset 36 of a4 into offset 32 of a4.
- `update_offset_value_2`: Subtracts a longword at an offset of a4 from a longword at an offset of a2, stores the result in a longword at an offset of a4, and then adds that result back to the longword at an offset of a4 before branching.
- `update_clipboard_state`: It clears a longword at an offset of a4, decrements a word in a structure in a2, calls another routine, and then enters a loop that clears a word in a2 and branches back to the start of the loop.
- `manage_clipboard_data_2`: Compares a word at offset 64 of a structure in a2 to 3, and if equal, checks a pointer at offset 112 of a2 and performs a series of stack operations and a routine call.
- `copy_and_call_data`: Moves a longword from an offset of a4 to d2, stores d2 at an offset of a2, pushes a4 and a3 onto the stack, calls another routine, and branches to another location.
- `check_clipboard_offset`: Compares a word at offset 28 of a structure in a4 to 4; if equal, it writes 4 to offset 64 of a structure in a2 and branches.
- `clear_d3_and_branch`: Clears the word in d3 and branches to another location.
- `clear_clipboard_offset`: Compares a word at an offset of a2 to 4, and if equal, checks if a longword at an offset of a2 is greater than 8; if so, it pushes several values onto the stack, calls a routine, and then either branches or increments a longword at an offset of a2.
- `clear_clipboard_data`: Clears a longword at offset 90 of a2 and branches to another location.
- `clear_and_modify_bits`: Clears a long value at offset 90 and a word at offset 110 of a2, pushes a3 and a4 onto the stack, calls another routine, clears a word at offset 64 of a2, and if d3 is not zero, checks bit 5 of a byte at offset 30 of a3 and clears bit 7 of that byte if the bit is set, before clearing a byte at offset 66 of a2 and returning.
- `compare_and_load_values`: Loads a pointer from a stack offset into a2, retrieves a longword from a structure pointed to by a2 into d1, and if d1 is non-zero, compares a longword at offset 48 of a structure in a2 with a longword at offset 48 of a structure in a0.
- `set_d1_and_branch`: Sets d1 to zero and branches to another routine.
- `call_library_with_stack_args`: Pushes the contents of a2 offset 4, a0, and a1 onto the stack, calls a library function, cleans up the stack, restores a2, and returns.
- `write_byte_and_call`: Writes the byte value 253 to an offset of 31 from a pointer in a0, then calls another routine.
- `execute_handler_via_stack`: Pushes d2 onto the stack, loads a value from offset 8 of the stack into d2, pushes d2 onto the stack, calls another routine, and returns d2.
- `write_byte_and_call_wrapper`: Pushes two values onto the stack, calls another routine, and then restores the stack and a register before returning.
- `write_byte_and_call_wrapper_2`: Pushes two values onto the stack, calls another routine, and then restores the stack before returning.
- `push_and_call_subroutine_3`: Pushes a value from a stack-relative location onto the stack, calls another routine, and then restores the stack and a register before returning.
- `execute_multiple_wrappers`: Pushes three values from the stack into d2, then calls three different routines using d2 as an argument before returning.
- `update_clipboard_data`: Saves registers to the stack, loads two pointers from the stack, tests a longword at an offset of the first pointer, and if zero, copies a longword from a third pointer to that offset and calls another routine.
- `call_subroutine_with_pointer`: Pushes a pointer from a2 to the stack, calls a subroutine with a pointer from a3, and then calls another subroutine before restoring a2 and a3 from the stack.
- `increment_clipboard_pointer`: Saves registers to the stack, loads two pointers from the stack, and if a longword at an offset of the first pointer is zero, increments a longword at an offset of the second pointer and calls another routine.
- `call_subroutine_with_offset_pointer`: Pushes a pointer from a2 to the stack, calls a subroutine with a pointer from a3 at offset 112, and then calls another subroutine before restoring a2 and a3 from the stack.
- `store_offset_38_and_call`: Loads a pointer from offset 24 of a structure in a0, retrieves a longword from offset 56 of that pointer, and stores it at offset 48 of the structure in a0 before calling another routine.
- `store_offset_3c_and_call`: Loads a pointer from offset 24 of a structure in a0, retrieves a longword from offset 60 of that pointer, and stores it at offset 48 of the structure in a0 before calling another routine.
- `compare_clipboard_data`: Calls a routine using a pointer from a4, then if a byte at offset 69 of a2 masked with 247 is not zero, it compares a longword at offset 14 of a structure in a3 with a longword from offset 8 of a6.
- `compare_and_branch`: Compares a longword at a pointer in a3 with d3, then branches to another routine if they are not equal; otherwise it clears d4 and d2 and branches to another routine.
- `handle_clipboard_error`: It tests d4, and if non-zero, pushes a constant onto the stack, calls another routine, compares the result in d0 with zero, and if zero, writes a byte to offset 49 of a2 and calls another routine.
- `process_clipboard_structure`: Sets several fields in a structure at a3, calls four different routines, and performs conditional logic involving clearing a word at offset 94 of the structure and iterating through a loop based on a value in a6.
- `call_library_and_modify`: Pushes two values onto the stack, calls a library function, and if the result in d0 is 512, it clears a word at offset 94 of a structure in a3 and subtracts 512 from a value at offset minus 4 of a6; otherwise it returns via a branch.
- `test_and_clear_word`: Tests a word at offset 94 of a3 and branches if zero, tests a long value at offset -4 of a6 and branches if less than or equal, otherwise it pushes a3 onto the stack, calls another routine, and if the result in d0 is not zero, clears a word at offset 94 of a3 and branches.
- `process_clipboard_data`: Pushes a pointer from the stack, calls a routine, and if the result is not equal to a value from the stack, clears a word at offset 94 of a structure in a3, calls another routine, and performs several conditional calls involving a structure in a0 and a pointer in a3.
- `process_complex_structure`: Increments a long value at offset 24 of a3, increments a word at an offset in a memory location pointed to by d2, stores a3 into a2 at offset 24, and performs several conditional calls and data manipulations involving a6 and a3 before returning a signed long value from a byte at offset 31 of a2.
- `dispatch_structure_callbacks`: Calls a routine using a pointer from a2, decrements a value at offset 18 of a3, and conditionally calls several other routines using pointers from a structure, including a loop that processes data in increments of 512.
- `call_library_and_clear`: Pushes d4 and d3 onto the stack, calls a library function, and if d4 matches d0, it clears a word at offset 94 of a structure in a3, clears d4, updates a4 from a pointer, and branches to another routine; otherwise it returns via a branch.
- `clear_and_branch`: Clears a word at offset 94 of a structure in a3 and branches to another routine.
- `call_multiple_pointers`: Pushes d3 onto the stack and calls a routine, pushes d5 onto the stack and calls a routine, pushes d6 onto the stack and calls a routine, and if a long value at offset 104 of a3 is non-zero, pushes that value onto the stack and calls a routine.
- `cleanup_structure_data`: Resets two 32-bit fields at offsets 20 and 24 of a structure in a2 to zero, decrements a global byte, and conditionally calls another routine if the byte is zero and bit 3 of a global variable is set.
- `execute_conditional_calls`: Tests a word at offset 252 of a structure, and if it is non-zero, it pushes a pointer from a global variable to the stack, calls a library function, pushes a pointer from offset 220, calls another routine, moves a value from offset 218 into d0, cleans the stack, and branches to another routine.
- `set_bit_and_return`: Sets bit 3 of a byte at the address stored in a5 and returns with d0 set to zero.
- `process_handler_data`: Saves registers to the stack, loads a pointer from the stack into a2, writes the byte value 5 to an offset of 8 from that pointer, performs a comparison between a word at offset 28 of a2 and 12, and then either calls a routine at an offset of 966 from the program counter or calls another routine via a pointer in a2.
- `call_table_function`: Pushes a2 to the stack, calculates an offset from a word at offset 28 of a2, calls a function from a table at offset 332, calls a library function, and restores registers before returning.
- `check_bits_and_set_byte`: Checks certain bits in a byte and, if they are not set, writes a constant byte to a structure and calls another routine.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_216`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `call_library_vector_234`: Library stub: loads a library base from a global variable and calls the library function at offset minus 234 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_252`: Library stub: loads a library base from a global variable and calls the library function at offset minus 252 of that base, returning its result to the caller.
- `call_library_vector_276`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_324`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `call_library_vector_330`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_378`: Library stub: loads a library base from a global variable and calls the library function at offset minus 378 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_432`: Library stub: loads a library base from a global variable and calls the library function at offset minus 432 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `update_linked_list`: Loads a pointer from offset 4 of the stack into a0, stores a0 at its own address, increments the value at that address by 4, clears a long value at offset 4 of the structure, and stores a0 at offset 8 of the structure.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `call_library_vector_66`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_84`: Library stub: loads a library base from a global variable and calls the library function at offset minus 84 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_120`: Library stub: loads a library base from a global variable and calls the library function at offset minus 120 of that base, returning its result to the caller.
- `call_exec_rawdofmt`: Saves registers a2-a4 and a6, loads pointers from the stack into a3, a0, and a1, loads a library base into a6, calls a library function at an offset from a6, and restores the registers before returning.
- `store_byte_and_increment_2`: Stores a byte from d0 at the address in a3 and increments a3.

### printer.device

- `branch_to_next_routine`: Performs a short branch to another location.
- `load_and_branch`: Loads the value negative 2 in d0 and branches to another routine before returning.
- `manage_linked_list`: It calls a routine through a pointer retrieved from a table, sets bit 7 of the byte at offset 30 of the structure in a3, and stores the original byte into offset 31 if that bit was clear.
- `execute_library_call_3`: Saves registers to the stack, loads three addresses into a0, a1, and a2, calls a library function with a value in d0, and if the return value in d0 is non-zero, updates a global pointer with the value in a1, writes the value in a0 to an offset of 34 of the structure in a1, calls another library function, and returns with d0 set to 1.
- `perform_library_operations_2`: Calls several library functions using a base address from a global variable, updates multiple offsets in a structure with the results, and if a specific condition is met, enters a loop that writes a sequence of words to a memory location.
- `perform_multiple_library_calls`: Performs three consecutive sequences of pushing a pointer from a table into a1, pushing a6 to the stack, calling a library function at offset minus 414 from a library base, and popping a6; then it performs arithmetic on a1 and d0 using values from a6 and calls a library function at offset minus 210 from a library base before branching to another routine.
- `call_three_subroutines`: Calls three different subroutines in sequence and then returns.
- `closes_device_and_unlinks_node`: When a word at offset 8 of a6 is zero it runs a callback, then makes four calls through a library base at negative offsets, reads a longword at offset 34 and returns it after unlinking a node from its list.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 7 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `copies_block_and_signals_counter`: Increments a word counter in a6 at offset 32 and, on reaching 1, calls a library routine through a global base pointer and copies 40 words from offset 108 to offset 190 of a6, clearing bit 7 of a byte at offset 2486 when the call returns zero.
- `copies_block_and_clears_flag`: Calls a library function through a global base pointer and, if it returns zero, copies 40 words from the buffer at offset 108 of a6 to the buffer at offset 190, then calls another library function and clears bit 7 of the byte at offset 2486 of a6 when it returns zero.
- `signals_exec_counter_decrement`: Loads the address at offset 108 of a6 into a1, saves a6, loads the exec base from absolute address 4 and calls the library routine at negative offset 450 through it, then restores a6 and branches forward.
- `signals_and_decrements_counter`: Saves a6, loads the exec base from absolute address 4 and calls a library routine at negative offset 138, then restores a6.
- `load_and_branch_short`: Loads the value negative 3 in d0 and branches to another routine before returning.
- `set_status_bit_zero`: Sets bit 0 of a byte at offset 3d of a structure in a6 and returns.
- `clear_status_bit_zero`: Clears bit 0 of a byte at offset 3d of a structure in a6 and returns.
- `branch_on_pointer_test`: Loads a pointer from an offset of a6 into a1, tests the value at that pointer, and if it is zero, calls a routine and branches back to the start of this routine; otherwise it calls another routine and branches away.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `branch_to_another_routine`: Performs a short branch to another routine.
- `manage_library_state`: Performs multiple library calls to update various offsets in structures, including clearing a longword at offset 4 of a new structure, setting bits in d7, and conditionally clearing bit 0 at offset 2486 of a structure in a6.
- `clear_bit_conditionally`: Loads an address from an offset of a6 into a1, compares d0 to a1, and if they are equal, clears bit 1 of a byte at offset 2454 of a structure in a6 before branching to another routine.
- `set_bit_and_call_function`: Checks two bits in d5 and d2, then if both are set, sets bit 5 at offset 30 of a structure in a1, stores a1 into a location pointed to by d1, and calls a routine using a pointer found in a table at offset 42 of a6.
- `call_subroutine_via_stack`: Loads a pointer from offset 4 of the stack into a0, loads a value from offset 8 of the stack into d0, and calls a subroutine using a branch and link instruction.
- `modify_structure_and_call`: Calls a routine, and if the result in d0 is zero, sets bit 0 of offset 2486 of a structure in a6, then populates a structure in a1 with values from d0 and a0 before calling another routine.
- `adjust_stack_and_branch`: Increments the stack pointer by 8 and branches to a different location within the routine.
- `set_bit_and_branch`: Sets bit 0 of a byte at offset 190 of a structure in a6, loads the address of a location at offset 190 of a6 into a1, and branches to a different location.
- `check_byte_and_modify_d0`: Loads a pointer from a constant address, checks a byte at offset 31 of that pointer, and if it is not zero, branches to another routine; otherwise, it performs bitwise operations on a byte from offset 1554 of a6 and returns.
- `execute_library_calls_6`: Calls three library functions using a pointer from a structure in a6, sets bit 0 of a byte from a6, and clears bit 0 of a byte at offset 2486 of a6 if a comparison between d0 and offset 108 of a6 succeeds, then calls another routine.
- `compare_and_branch_on_offset`: Compares a value in d0 with an offset of 58 from a6, and if they are equal, clears bit 1 of an offset from a6, calls another routine, and branches.
- `compare_and_call_3`: Loads a longword from an offset of 176 from a6 into a1, compares it with d0, and if they are not equal, calls a subroutine and then branches based on the result in d0.
- `call_and_branch`: Calls a subroutine and then branches to a different location.
- `initialize_structure_fields`: Loads a pointer from offset 4 of a structure into a0, then writes a word to offset 28 of a structure in a1, a word from offset 32 of a0 to offset 20 of a1, and clears a long value at offset 24 of a1.
- `call_offset_routine`: Clears a byte at offset 1e of a structure in a1, then calls a routine using a pointer found at offset 14 of that same structure.
- `compare_byte_at_offset`: Loads a pointer from offset 272 of a6 and returns if the byte at offset 8 of that pointer is not equal to 7; otherwise, it returns.
- `execute_indirect_calls`: Calls a routine using a pointer at offset 14 of a structure in a1, then calls another routine using a pointer at offset 12 of a structure in a6.
- `check_byte_and_pointer`: Saves a pointer to the stack, loads a pointer into a0, reads a byte from an offset of 31 of that pointer, and if the byte is non-zero, loads a pointer from a global variable into a6, reads a byte from an offset of 982 of that pointer, performs a bitwise AND with 3, and if the result is non-zero, returns.
- `perform_printer_library_operations`: Calls a subroutine, performs several library calls using a pointer from a table, sets a bit in d1, and then conditionally clears a bit at a specific offset and calls another subroutine.
- `compare_and_set_bit`: Compares d0 with a value at offset 46 of a6, and if they are not equal, it clears bit 1 of a byte at offset 470 of a6 and calls another routine.
- `branch_on_comparison`: Compares a value in d0 with the address in a1, and if they are equal, calls another routine; otherwise it branches if d0 is not zero or branches to another location.
- `call_and_branch_2`: Calls another routine and then branches to another location.
- `branch_on_offset_check`: Saves registers to the stack, compares a byte at offset 955 of a structure in a6 to 1, and if they are not equal, branches to a different location.
- `modify_interrupt_and_call`: Sets a0 to a constant, loads a pointer from offset 4 of the stack into a2, and enables interrupts by writing to the INTENA register.
- `execute_conditional_subroutine`: Calls a routine using a pointer from a structure in d1, then checks d0; if d0 is zero, it clears bit 0 at offset 2486 of a6 and calls another routine with a pointer from offset 108 of a6; if bit 1 at offset 2486 is also set, it calls another routine with a pointer from offset 190 of a6.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `call_via_stack_pointer`: Pushes the value of a1 onto the stack twice, calls a routine using a pointer at the top of the stack, and then calls another routine using a value retrieved from the stack.
- `reset_structure_field`: Clears the longword at offset 32 of the structure in a1, calls a routine, and if that routine returns zero it copies the longword from offset 36 into offset 32, then calls two more routines.
- `execute_printer_command_2`: Pushes the value in a1 onto the stack twice, calls a routine using a pointer from a1, and then calls another routine using a value from a1 before returning.
- `dispatch_printer_command`: As library code, it pushes two copies of a1 onto the stack, calls a subroutine via a pointer, and then calls another subroutine via a branch and link instruction.
- `dispatch_pending_entry`: Calls a routine through a pointer at offset 104 of a global base and, if it returns nonzero, stores the two parameters at offsets 304 and 308 of that base, clears the byte at offset 302, then invokes several routines through pointers in the global library base and returns the initial result.
- `modular_inverse_32bit`: The routine performs a 32-bit modular reduction or a 16-bit modulo operation depending on the size of an input value, using repeated doubling and subtraction, and returns a combined 32-bit result.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `push_registers_and_call`: Pushes d2, d1, and d0 onto the stack, calls a routine, and then restores d2 from the stack before returning.
- `push_registers_and_call_modified`: Pushes d2, d1, and d0 onto the stack, calls a routine, moves the value from d1 to d0, and then restores d2 from the stack before returning.
- `negate_result_on_flag`: Pushes d2 onto the stack, manipulates d1 and d0 based on their signs, and if d1 is not zero, calls a routine and potentially restores d2 before returning.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `call_subroutine_with_parameters`: Links a6 and saves registers, then calls a subroutine at offset 936 using a2, a3, and a4 as arguments.
- `clear_table_entry`: Compares a longword at an offset of a2 to negative one, and if equal, calculates an address using a value from a2 and an offset, checks a byte at that address, and clears two longwords if the byte is zero.
- `store_pointer_and_clear_word`: Stores a longword from a3 into a global address and clears a word at a global address.
- `transfer_printer_buffer_to_device`: Iterates through a buffer to copy bytes into a destination table using an index, then calls another routine to process the data and subsequently calls two more routines based on the results of the first call and a byte check in a global structure.
- `zero_registers_and_branch`: Clears registers d4, d6, and d2 to zero and branches to another routine.
- `process_table_data`: Performs a loop that compares a byte from a table at an offset of a6 with d3, calls a routine with a pointer to a table element, calls another routine, and conditionally calls a third routine based on comparisons and register values.
- `copy_table_data_loop`: Copies bytes from one table to another in a loop based on a comparison with a global value, then either branches to another routine or stores d5 at offset 32 of a structure in a2.
- `clear_and_restore_registers_2`: Clears a longword at offset 32 from a pointer in a2, moves a byte from d2 into d0, and restores registers d2 through d6 and a2 through a4 from the stack before returning.
- `process_printer_byte`: Calls another routine, performs comparisons on a byte from a3, and conditionally calls another routine before branching to another location.
- `clear_and_branch_3`: Clears a longword at a negative offset of a6 and branches to another location.
- `update_byte_with_offset`: Compares a byte from a3 with a byte from a table at an offset determined by a word from a3, and if they match and a global longword is zero, adds 55 to a byte from a4 and stores it at the address in a2.
- `compare_and_set_byte`: Compares a value in d0 to 1 and 5, and if d0 is 5, writes a byte value of 255 to the location pointed to by a2, otherwise it returns.
- `write_conditional_byte`: Compares a value in d0 to 2, and if it is not equal, compares d0 to 12, and if d0 is 12, writes the byte value 75 to a location pointed to by a2 before branching.
- `set_conditional_byte`: Compares d5 to 9 and checks a byte at a4; if d5 is not 9 and the byte at a4 is not zero, it branches, otherwise it stores a byte into the location pointed to by a2 and branches.
- `copy_byte_from_table`: Compares a longword in d5 to 6, and if it is greater than or equal to 6, it uses the value in d5 as an offset to copy a byte from a table at address 266 to the location pointed to by a2.
- `check_byte_and_store`: Checks if d5 is non-zero and if a byte at a pointer in a4 is at least 29; if either condition fails, it branches, otherwise it stores the value 12 at a pointer in a2 and branches.
- `update_printer_byte`: Compares a byte from a4 with a byte from a table at an offset calculated from d5, and if they match, it extends a byte from a table into a longword, adds d6 to it, and writes the result to a2, potentially calling another routine and entering a loop that increments d5 and d6.
- `clear_printer_memory_tables`: Clears several longwords at specific offsets in various memory locations and tables, then branches to another routine.
- `process_printer_command_sequence`: Fetches a byte from a table using an incrementing index, compares it against a value, and calls another routine to execute commands.
- `handle_printer_sequence`: It compares a byte at a pointer in a3 to 40, and if equal, calls another routine, updates a byte at a4, and enters a loop that compares a value from a table against a register and branches back to the start of the loop.
- `compare_printer_byte`: Compares a byte at a pointer in a3 to 91; if they are not equal, it branches to another routine, otherwise it branches to another routine.
- `process_printer_sequence`: Compares a byte from a table at an offset in d0 with a byte at a pointer in a3, and if they match, it copies a byte from another table into a4, clears three bytes in a global structure, and calls another routine.
- `check_printer_status_2`: Compares a byte at a pointer in a3 to 10; if they are not equal, it checks a word at offset 104 and branches if it is not zero; otherwise, it writes 3 to a byte at a pointer in a4 and branches to another routine.
- `write_printer_data`: Writes a byte to a4, calls another routine using a pointer from a global structure, and if a byte at offset 4 of a global structure is zero, it performs arithmetic on a longword from a2 and updates two global longwords.
- `write_two_bytes_to_table`: Writes the value 10 to a byte at a calculated offset in a table, increments the table pointer, and then writes the value 13 to a second calculated offset in the table before branching.
- `write_single_byte_to_table`: Writes the value 10 to a byte at a calculated offset in a table, increments the table pointer, and then branches.
- `handle_printer_byte`: Compares a byte at a pointer in a3 to 155; if equal, it pushes two longwords onto the stack, calls a routine, and branches.
- `calculate_pointer_offset_2`: Compares a byte at a3 with 160, and if it is not less, performs several checks on a structure in a0 and a structure in a pointer from a global variable, eventually calculates an address using d1 and d4 and loads a longword into a1.
- `check_ascii_range`: Compares a byte at a pointer in a1 with specific character ranges and increments a counter in d5 if certain conditions are met, then branches to another routine.
- `increment_and_update_pointer`: Increments a pointer in a1 and a value at a global location, then checks if a value at a pointer in a0 is greater than 256; if so, it updates a global pointer with a value from another location, otherwise it returns.
- `calculate_target_pointer`: Loads a byte from a3 into d1, subtracts 160 from d1, shifts d1 left by 2, adds d4 to the result to form a pointer in a0, loads a pointer from that address into a1, and branches.
- `skip_non_numeric_characters`: Checks if a byte at a1 is 92, and if not, increments a1 and checks if the new byte is between 48 and 57 inclusive, otherwise it increments a1 again and branches.
- `convert_ascii_digit`: Checks if a byte at a1 is a numeric character, performs arithmetic to convert it to a value, and writes the result to a destination at a0 calculated using a2 and d2.
- `move_byte_to_offset`: Calculates a destination address by adding a2 and d2 to a value from a pointer, moves a byte from a1 to that destination, and then branches based on the next byte in a1.
- `process_byte_and_check_bounds`: Loads a longword from a2, increments a2, fetches a byte from a3 at an offset determined by a2 and d2, compares d3 to a global longword, and performs several conditional branches based on comparisons with other global longwords.
- `subtract_and_clear_pointers`: Performs subtractions using d3 and values from two different global pointers, clears a long integer at an offset of a global pointer, and moves a value from a2 into d0.
- `call_and_extend_byte`: Clears a global longword, extends a byte from a6 to a word in d1, pushes a pointer from a6 and the word in d0 onto the stack, and calls another routine.
- `update_pointer_and_branch`: Adds d3 to a longword from a global variable at offset 124, and if the result is greater than 256, it stores d3 in a global variable at offset 128, checks a byte at offset 27 of a6, and either calls a routine at a specific address or branches.
- `update_global_pointer`: Decrements a longword from a global variable, stores the result in another global variable, and branches to another routine.
- `set_d4_and_branch`: Sets d4 to zero and branches to another routine.
- `copy_memory_block`: Copies a sequence of bytes from a source address to a destination address, incrementing a global pointer for each byte.
- `clear_byte_and_branch`: Saves registers to the stack, loads three values from the stack into d3, d2, and a2, clears the byte at the address in a2, and branches to another routine.
- `clear_byte_at_offset`: Compares d1 to 59, and if it is not 59, increments a3, sets a0 to a3 plus a2, and clears the byte at that location before branching.
- `set_flag_and_store_pointer`: Compares d1 to 32, and if it is equal, it loads a pointer from offset 32 of the stack into a0 and stores the value 1 at the location pointed to by a0.
- `check_d1_and_load`: Compares d1 to 34 and, if equal, loads a pointer from a stack offset into a0 and branches to another routine.
- `update_and_call_handler`: Calculates an address by adding a2 and a3, computes a value by subtracting 48 from d1 and adding the result of a byte at an offset of a2 and a3 multiplied by 10, stores this value at the calculated address, pushes d2 and d3 onto the stack, calls a subroutine, and then performs several comparisons on the result in d0 before storing a3 into a global variable at an offset of 288.
- `increment_counter_and_call_handler`: Increments a longword at a pointer from the stack, fetches a byte from a table using the new value as an offset, compares a longword from the stack to a global variable, and if it is less than 256, calls a routine at an address stored in a pointer.
- `transfer_byte`: Moves a byte from d0 to d1, clears d0, and then moves the byte from d1 back into d0 before returning.
- `update_pointer_table_2`: Sets a1 to a constant, decrements a longword from a global variable, and stores the result in another global variable before branching to another routine.
- `decrement_and_check_table`: Decrements a value pointed to by a register and keeps looping while it stays positive and a masked table byte equals a specific pattern, then sets a global flag and returns the decremented value.
- `initialize_and_call_subroutines`: Clears three bytes at specific offsets, clears a byte at offset 2720 of a structure pointed to by a pointer in d1, sets a value at offset 58 of a structure pointed to by a pointer in d1, and calls two different routines based on the results of tests on d1 and a pointer at offset 12 of d3.
- `copy_data_to_globals`: Reads six 16-bit values from offsets 2646, 2648, 2650, 2652, 2654 and 2666 of a structure and stores them into consecutive global variables, then returns.
- `compare_table_values`: Compares six 16-bit values from a structure against a table in d3, returning zero if all match or negative one if any mismatch occurs.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `process_device_data`: Stores four bytes from a pointer in a0 onto the stack, pushes a word from offset 32 of a0 and a value from offset 260 of a6 onto the stack, and calls another routine via a pointer.
- `dispatch_conditional_routines`: Calls a routine with parameters one and zero, and if the result is zero, calls a routine with a pointer from a structure in a6.
- `call_library_function_9`: Saves registers, loads a pointer from a structure in a2, pushes several values onto the stack, and calls a routine via a pointer found at an offset from a global variable.
- `update_status_byte_2`: Compares a word at offset 22 of the stack to 54 and 53, and if the word is 53, clears d1, sets it to the value at offset 22 of the stack, performs a bitwise AND with 1, stores the result in a global variable at offset 262, and returns.
- `calculate_address_offset`: Compares a word at offset 22 of the stack to 51 and a byte at a global location to 1, then if both match, calculates a pointer by shifting a value from the stack and adding an offset from a structure in a1.
- `compare_and_set_d1`: Compares the byte in d1 to 255; if it is not equal, it branches to another location, otherwise it sets d1 to 255 and branches to another location.
- `loop_and_copy_bytes`: Compares d1 to 254, and if equal, clears d1 and enters a loop that increments d3, calculates addresses using d2 and d4, and moves bytes between memory locations until a condition is met.
- `dispatch_jump_table`: Compares a value in d2 against a constant, and if it is not less than seven, uses a value from a table to perform a jump.
- `update_printer_status_2`: Copies several values from a structure in a6 to specific memory locations and calls a routine using a pointer from a structure, then conditionally clears a word at a specific location.
- `update_printer_status`: Writes a word to a location, pushes two values onto the stack, calls a routine using a pointer from a structure, and branches based on a bit test in a structure.
- `check_printer_status_and_scale`: Checks bits in a structure in a2 to determine status, updates several bytes in a structure using values from a table, and scales a word from a structure by eight to store it in a global variable.
- `calculate_printer_offsets`: Calculates two values by subtracting a word at offset 16 of a structure in a1 from a word at offset 20 of the same structure, and stores the results into locations pointed to by d7.
- `process_printer_scaling`: Loads a value from a structure in a2, scales it, and stores it in a global variable; it then performs several comparisons of values from a structure and calls a routine via a pointer if certain conditions are met.
- `calculate_printer_scaling_offset`: Calculates a value by subtracting two words from a structure in a2, calls a subroutine via a pointer, and then compares the result to zero.
- `compare_and_branch_word_2`: Compares a word in d0 to 32768 and branches to one of two locations based on the result.
- `branch_with_constant_4`: Loads the constant 12 into d1 and branches to another location.
- `branch_with_constant_alternative`: Loads the constant 15 into d1 and branches to another location.
- `update_printer_scaling`: Calls a subroutine with d3 in d0, then compares a longword from a structure in a2 to d3, and if d3 is smaller, performs a multiplication using a word from a structure in a1 and stores the result in d3.
- `handle_printer_data`: Calls a subroutine, compares a longword from a structure in a2 to d3, and if d3 is larger, performs several operations including multiplying a word from a2 by 10 and calling subroutines.
- `update_device_pointer`: Sets d6 to 6 and d0 to 7, then stores d0 at offset -4 of a6.
- `prepare_device_call`: Clears a byte at offset 460 of a global variable, checks if a byte at offset 350 is zero, and if not, checks if a byte at offset 358 is zero; if both are non-zero, it clears the stack and pushes a longword from a global variable.
- `update_device_status_and_counters`: Performs several arithmetic operations on words stored at various offsets to update counters, moves a longword from a structure in a4 to another location, and performs bitwise operations on a word at a specific offset before branching.
- `update_printer_status_and_scale_values`: Calculates two sums from 16-bit values stored in a table and writes them to specific memory locations, then updates a signed value in a structure and conditionally scales it using two different offsets from a structure in a2 via calls to multiply_32_bit_integers and call_and_negate_on_flag.
- `scale_and_update_printer_data`: Checks bit 4 of a value at a pointer in d7, performs bitwise shifts on values in a4, calls a routine using a pointer in a6, and then conditionally moves a value from offset -14 of a6 into a location pointed to by d4.
- `update_printer_scaling_and_bounds`: Checks a bit in a global variable and, if set, performs bitwise shifts on values stored in a table and calls several routines to perform arithmetic comparisons and updates a structure's fields based on the results.
- `execute_printer_calculations`: Calls several routines to perform arithmetic, compares results, and if conditions are met, accesses a structure via a5 and compares its members with values in a4 and d4.
- `compare_and_copy_words`: Loads a word from a location pointed to by a register, compares it with a value in a0, and if not equal, performs several word moves between memory locations pointed to by d4 and other registers.
- `calculate_printer_difference`: Copies a word from a global variable to another, calculates the difference between two words, stores the result in a global variable, and performs conditional logic involving a bit shift and negation before branching.
- `update_printer_status_table_2`: Copies a word from a pointer in a global variable to another global variable, calculates the difference between two words, stores the result in a global variable, and then enters a loop that clears a byte at an offset of a table based on a counter.
- `update_printer_status_table`: Iterates through a loop to extract bit-field values from a word and stores them into a table, then performs conditional logic to update a second table with processed data or calls another routine to handle specific data values.
- `execute_printer_command_3`: Writes values to memory locations pointed to by d7, loads a word from an offset of a structure in d7 into d0, and calls a subroutine using a pointer from a2.
- `call_library_function_10`: Pushes a longword onto the stack, clears three longwords on the stack, loads a pointer from a global variable into a2, calls the routine at that pointer, and stores the result in a global variable.
- `test_and_branch_printer`: Tests bytes at offsets 156 and 158 of a global variable; if both are zero, it branches to another location, otherwise it calls another routine and branches to another location.
- `test_and_call_printer_routine`: Tests a byte at a global offset, calls a routine if the byte is non-zero, and then branches to another location.
- `test_and_call_routine`: Tests a byte at a global offset, and if non-zero, calls a routine and branches to another location.
- `update_global_pointer_2`: Calls another routine, stores the result in a global word variable, and branches to another instruction if that variable is non-zero.
- `divide_and_call_subroutine`: Loads a word from a global variable into d2, performs a division using a value at offset 24 of a structure in a2, and if the result is non-zero, calls a subroutine using a pointer from a global variable and stores the result in a global variable.
- `call_and_restore_registers`: Clears two 32-bit values on the stack, calls a routine, and then restores d2 through d6 and a2 through a5 from the stack before returning.
- `calculate_weighted_sum`: Checks a byte at offset 256 of d7, and if set, performs a series of multiplications and additions on bytes from the stack, then compares a value in a table to 1 and performs further arithmetic on d0 and d1.
- `find_minimum_byte`: Checks bit 2 of the byte at offset 21 of a global variable and, if set, finds the smallest of three bytes passed on the stack and stores it at offset 11, otherwise returns the second parameter unchanged.
- `calculate_printer_values`: Performs arithmetic using values from a table, including a multiplication, and stores the result in a longword on the stack before branching to another location.
- `calculate_and_store_table_address`: Performs arithmetic using values from a table pointed to by d7, calls a routine, and if the result is not equal to 65535, stores a value from a table into a location pointed to by a2.
- `calculate_table_offset`: Tests a byte at a pointer in d7, and if it is non-zero, it calculates an offset using d3, performs bitwise operations on d3, and loads a word from a table into a2 using an offset derived from d3.
- `modify_memory_and_register`: Stores a longword from an offset into the address in a2, checks bit 3 of a byte at offset 21 of a structure in a0, and if bit 3 is not set, subtracts d2 from 15 and stores the result in d1.
- `shift_and_compare_values`: Moves d2 to d1, moves d3 to d0, performs a logical shift right on d0, and branches based on the result of a comparison with one.
- `branch_on_value`: Compares a word in d0 to 2, and if it is not equal, branches to another location; otherwise, it branches to another location.
- `decrement_and_branch_3`: Decrements a word in d0 and branches to different locations depending on whether the result is non-zero.
- `store_byte_and_branch`: Stores a byte from d1 into a memory location and then branches to another routine.
- `store_byte_and_branch_2`: Stores a byte from d1 into a different memory location and then branches to another routine.
- `call_and_store_pointer`: Moves a byte from d1 to a location at offset 433, pushes a pointer from a2 onto the stack, calls a subroutine, stores the result in the location pointed to by a2, and branches to a different location.
- `update_pointer_table_5`: Loads a 32-bit value from a table using an index scaled by four and stores it through a pointer, then adds a global base address to four global pointers and returns.
- `calculate_and_update_pointers`: Calculates a value based on the product or sum of two globals and updates four global variables by calling another routine multiple times.
- `execute_nested_callbacks`: Clears a byte at a global offset, calls a routine with two values from a3 and a4 pushed onto the stack, and if the result is non-zero, calls another routine using a pointer from a global variable.
- `dispatch_nested_calls`: Checks two bytes at specific offsets in d7, and if both are zero, pushes two words from a3 and a4 onto the stack, pushes a pointer from a global variable onto the stack, and calls a subroutine; if the result is non-zero, it pushes the words from a3 and a4 again, pushes a value onto the stack, loads a pointer from a global variable into a0, calls that pointer, and stores the result in a location pointed to by a2.
- `call_with_parameters`: Pushes two words from a3 and a4 onto the stack, calls a routine with a pointer from a global variable, and if the result is non-zero, pushes two more words and calls a second routine using a pointer from a global variable.
- `push_and_call_twice`: Pushes two words from a3 and a4 onto the stack, calls a subroutine using a pointer from a global variable, and if the result is non-zero, performs a second sequence of pushing values and calling a subroutine using a pointer from a global variable.
- `clear_and_restore_registers`: Sets d0 to zero and restores a2, a3, and a4 from the stack before returning.
- `increment_and_conditional_call`: Increments a word at a global address, performs a division using a value at offset 24 of a structure pointed to by a value from that global address, and if the result is zero, calls a subroutine using a pointer from a global variable and stores the result in a location pointed to by a2.
- `call_and_store_result`: Pushes the address of a constant onto the stack, clears three 32-bit values on the stack, calls a routine using a pointer from offset 494 of a0, stores the result in d0 into the location pointed to by a2, and then branches based on a condition.
- `tiny_moveq_movea_rts`: Small routine of 3 instructions that loads 0 into d0, then copies (a7)+ to a2, then returns.
- `setup_printer_pointers`: Saves registers a2 through a4 to the stack, loads three constant addresses into a2, a3, and a4, moves a word from a global variable to an offset of a4, and branches to another instruction.
- `push_printer_parameters`: Pushes two words from global memory onto the stack, calls another routine, and then stores the result in a location pointed to by a3 before branching.
- `update_printer_state`: Pushes two words from memory onto the stack, calls another routine, and then writes the result to several memory locations and clears a word at a global offset.
- `clear_long_and_branch`: Clears a longword at a specific memory location and branches to another routine.
- `update_printer_counters`: Calls a routine, increments a counter in a global variable, and if a comparison with another global value passes, calls two more routines and stores a longword in a structure.
- `calculate_printer_increment`: It multiplies a byte from a global pointer by a word from another global pointer, adds the result to a third global value, increments a fourth global value, and then calls another routine if a comparison between two global values succeeds.
- `increment_and_check_limit`: Adds a word from a structure in a3 to a word at a location in a4, compares the new value in a4 to a constant, and if it is not lower, clears d0 and returns.
- `clear_and_copy_printer_data`: Saves registers a2 through a4 to the stack, loads three constant addresses into a2, a3, and a4, clears a global word variable, copies a word from a global variable to an offset of a4, and branches to another instruction.
- `update_printer_status_and_pointers`: Pushes two 16-bit values onto the stack, calls another routine, stores the result in a word at a pointer in a3, clears a global word, and updates three global pointers or values using data from the stack and other global locations.
- `clear_printer_table`: Clears four longwords at offsets 11c, 120, 124, and 128 of a global structure and clears a word at offset 154, then branches to another routine.
- `increment_printer_table`: Calls a routine, increments a counter in a global variable, and if a comparison passes, calls two more routines and another routine with two words pushed onto the stack.
- `call_and_store_result_2`: Calls another routine, stores the result in d0 at the address in a2, and if d0 is zero, loads d0 from the address in a2 before branching.
- `process_printer_decrement`: It increments a global word, decrements another global word, and if that word is not greater than zero, performs a multiplication and addition before potentially calling another routine and branching.
- `increment_printer_buffer_counter`: Adds a 16-bit value from a pointer in a3 to a 16-bit value at a pointer in a4, then compares the result against a global constant.
- `initialize_printer_buffer_pointers`: Clears a 16-bit value at a global offset, copies a 16-bit word from a global location to a pointer at offset 320, and branches to another routine.
- `push_arguments_and_call`: Pushes two words from global memory onto the stack and calls another routine, then stores the result in a location pointed to by a3 and branches.
- `copy_global_values`: Clears a word at a global offset, copies several longwords and a word between various global locations, and then branches to another routine.
- `update_printer_state_2`: Pushes two words from a structure onto the stack, calls another routine, stores the result in four longwords at offsets 11c, 120, 124, and 128 of a global structure, clears a word at offset 13c, and branches to another routine.
- `loop_printer_updates`: Calls a routine, increments a counter in a global variable, and if a comparison passes, calls two more routines and stores a longword in a structure.
- `execute_printer_update`: It performs a multiplication of a byte and a word from global pointers, adds the result to a global value, increments a counter, and calls another routine if a comparison succeeds.
- `decrement_and_check_limit`: Decrements a word at a location in a3, increments a word at a location in a4, compares the value in a4 to a constant, and if it is not lower, clears d0 and returns.
- `initialize_printer_counters`: Saves registers a2 through a4 to the stack, sets a2, a3, and a4 to specific constants, clears d0, writes d0 to two global word locations, and writes a word from a location in a4 to another location.
- `push_arguments_and_call_alt`: Pushes two words from global memory onto the stack and calls another routine, then stores the result in a location pointed to by a3 and branches to a different location.
- `copy_printer_parameters`: It clears a word at a global offset, copies several longwords and a word between various global locations, and then branches to another routine.
- `reset_printer_values`: Clears four longwords in a global structure, calls a routine, and then pushes two words onto the stack before calling another routine and storing a word in a global variable.
- `update_pointer_from_call`: Calls another routine, stores the returned value into a location pointed to by a2, and if the value is zero, branches to another routine; otherwise, it reloads the value into d0 and branches to another routine.
- `modify_printer_counters`: Increments a word at offset 142, decrements a word at offset 13e, and if that word is not greater than zero, adds a sign-extended byte from offset 15a to a word at offset 13a.
- `decrement_and_check_counter`: Decrements a word at a location pointed to by a3, increments a word at a location pointed to by a4, and if the value in a4 is greater than or equal to a global word, it restores registers and returns.
- `accumulate_scaled_values`: Iteratively adds a doubled value to a pointer's target until the target is no longer less than one, counting the iterations, then subtracts a doubled second parameter from that target and returns the count.
- `compare_masked_values`: Saves registers to the stack, loads several values from the stack, and performs a comparison between a value in d1 and a calculated value derived from d2 and a byte at a global location, then branches.
- `compare_table_value`: Performs a comparison between a byte retrieved from a table using bitwise-derived indices and a provided byte.
- `negate_boolean_results`: Calls two different routines and returns the negation of the first return value based on the status of a second return value.
- `initialize_printer_structure`: Clears a longword at offset 58 of a structure in a2, pushes two values onto the stack, calls another routine, and then performs conditional branches based on a word at offset 2614 of a structure in a2.
- `fetch_table_pointer`: Shifts d3 left by two, uses the result to index into a table at address 14, loads the resulting pointer into a2 and d5, then branches.
- `branch_to_middle_of_routine`: Performs a short branch into the middle of another routine.
- `branch_on_byte`: Tests a byte at a location pointed to by a2 and branches to another routine if it is non-zero, otherwise it branches to a different location.
- `set_pointer_constant`: It loads the constant value of 32 into a4 and branches to another routine.
- `process_byte_sequence`: Increments a2, sign-extends bytes from a4 and a2 into longwords, pushes them onto the stack, calls another routine, and if the result is not zero, loops by checking bytes in a4.
- `manage_device_locking`: Checks a value in a structure, calls a routine to clear it, then performs a sequence of library calls including loading and unloading segments, and finally loops to copy bytes from one location to another.
- `call_dos_functions`: Calls two library routines using d6 and d4 as arguments and returns a constant value of negative one in d0.
- `execute_unloader`: Checks a value at an offset of a pointer in a global variable; if non-zero, it calls a routine at an offset of a second pointer and then calls another routine using a value from the first pointer as an argument.
- `compare_ascii_characters`: Compares two bytes from the stack by converting them to lowercase if they are within the range of ASCII letters, and returns one if they are equal or zero otherwise.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `call_read_pixel`: Library stub: loads its arguments and the graphics library base, calls ReadPixel and returns its result to the caller.
- `call_get_r_g_b4`: Library stub: loads its arguments and the graphics library base, calls GetRGB4 and returns its result to the caller.
- `call_get_prefs`: Library stub: loads its arguments and the intuition library base, calls GetPrefs and returns its result to the caller.
- `call_lock_2`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock_2`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_current_dir_2`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.

### generic

- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_8`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_9`: Returns the constant an address in d0 to the caller without any other effect.
- `clear_registers`: Loads three values from the stack into d0 and then clears d0 before returning.

### Epson

- `return_constant_10`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_library_pointers`: Stores a pointer from the stack into a destination, loads a library base into a6, and performs three consecutive calls to routines via a6, storing each return value in a destination table and branching if a return value is zero.
- `call_library_functions_4`: Loads two different pointers from global variables and calls a routine at each pointer using a6 as a base, then sets d0 to 255 and branches to another routine.
- `call_library_functions`: Calls a library function three times using different pointers retrieved from a structure in d1, saving and restoring a6 on the stack for each call.
- `return_constant_11`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_12`: Returns the constant an address in d0 to the caller without any other effect.
- `dispatch_pending_entry_2`: Calls a routine through a pointer at offset 104 of a global base and, if it returns nonzero, stores the two parameters at offsets 304 and 308 of that base, clears the byte at offset 302, then invokes several routines through pointers in the global library base and returns the initial result.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `dispatch_via_table_2`: Saves registers to the stack, loads several values from the stack, and performs a jump to an address retrieved from a table based on a value in d0.
- `return_zero_2`: Clears d2 and moves the zero value into d0 before returning.
- `initialize_printer_parameters`: Loads several values from the stack into a1, a3, and a4, sets d2, d3, d4, and d5 to specific constants, and branches to another location.
- `process_printer_data_loop`: Copies bytes from a table into a destination buffer using a loop that runs up to 18 times, then performs several conditional checks on a structure pointed to by d1 to write specific bytes to a location at offset 48 of the stack.
- `process_printer_data`: Checks if a word at offset 2646 of a structure pointed to by a pointer in d1 is 2048; if so, it increments a value in d3, stores a byte at a calculated address in a2, copies bytes from two different locations to a destination pointed to by a stack pointer, writes 65 to a1, and if a byte at offset 2720 of a structure in a0 is non-zero, clears a byte at a0.
- `copy_bytes_from_stack`: Loads a pointer from the stack, moves a byte from that location into d0, decrements d0, and stores it in a1; then it loads a second pointer from the stack, increments it, and moves the byte from that location into the location pointed to by a0.
- `copy_byte_from_table_2`: Copies a byte from a table at offset zero into a destination address calculated from a pointer in a6 and a value in d3, then enters a loop that continues while d5 is greater than 8.
- `write_printer_control_bytes`: Compares a word at a1 with 66, and if equal, writes a byte to an offset of a structure in a0, clears a byte at a1, and if a word at offset 2646 of a structure in a0 is 2048, writes a byte to the address in a0.
- `check_printer_status`: Loads a pointer from a memory location, compares a word at offset 104 of that pointer to 1024, and if equal, stores the byte 137 at the address in a0, otherwise it branches.
- `store_constant_byte`: Moves the value in d2 to a0 and stores the byte 80 at the location pointed to by a0, then branches.
- `update_printer_data_table`: Increments two counters and copies a byte from a table at offset zero to a destination address calculated from a pointer and an offset, then repeats this process if the counter is less than eight; otherwise it returns.
- `update_control_byte_2`: Compares a word at the address in a1 to 32, and if equal, checks a byte at a3; if that byte is zero, it writes 1 to a3 and 27 to the word at a1, otherwise it returns.
- `update_byte_on_condition`: Checks a byte at the address in a3; if it is non-negative, it clears that byte, otherwise it writes the word 30 to the address in a1 and branches to another routine.
- `set_d0_and_branch_2`: Sets d0 to 255 and branches to another routine.
- `update_control_byte`: Compares a word at the address in a1 to 33; if equal, it tests a byte in a3, and if that byte is zero, writes 255 to a3 and 29 to the word at a1, otherwise it returns.
- `update_byte_on_condition_2`: Tests a byte in a3; if it is less than or equal to zero, it clears the byte in a3 and writes 28 to the word at the address in a1, otherwise it branches to another routine.
- `branch_to_offset`: Performs a short branch to a relative offset.
- `process_control_codes`: Compares a word at a1 against several constants to set a byte at a3 to specific values, and if a1 matches 2, performs a series of writes to a destination calculated from a2 and a4.
- `write_byte_on_condition`: Checks a word at the address in a1; if it is non-zero, it branches; otherwise, it loads a pointer from a table in d1 and writes the byte 253 to an offset of 2720 from that pointer.

### Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf:Preferences

- `initialize_preferences`: Calls several library functions to manage files and tasks, processes a string by copying specific characters into a new buffer, and performs multiple calls to other routines using values from a structure.
- `execute_library_operations`: Loads a pointer from a stack offset into a6, then performs several conditional calls to library functions using values from a table, including a call with a specific constant in d7, before returning.
- `call_library_functions_2`: Calls two different library functions at offsets minus 180 and minus 174 from a base address in a6, using a value from offset 92 of a4 in a0.
- `call_library_function_and_store_result`: Loads a pointer into a1, clears d0, calls a function via a pointer relative to a6, stores the return value in a global variable at offset 8, and branches to another routine if the result is zero; otherwise it returns.
- `initialize_preference_data`: Initializes several global variables, copies data from a table into a buffer, and performs conditional updates to specific memory ranges.
- `initialize_preference_system`: Initializes the preference management system by setting up internal structures, loading library vectors, and configuring a task for handling user settings.
- `initialize_preference_system_2`: Manages complex preference initialization by handling semaphores, message ports, and grid-based data structures.
- `release_resource_structure_2`: Pushes several long words onto the stack, calls five different routines, and then restores the stack pointer before returning.
- `iterate_preference_table_entries`: Calls another routine twice with different first arguments, passing a calculated address derived from a global variable and a constant offset as the second argument and the input parameter as the third.
- `decode_input_words`: The routine selects one of two offsets from a base pointer depending on a flag and then loops four times calling another routine with a constant, an index and a word read from the selected offset.
- `decode_input_word`: The routine checks whether a 16-bit value exceeds four and clears the first argument if so, then forwards the arguments to another routine after splitting the third argument into three 4-bit fields.
- `initialize_preference_structures`: The routine builds a table of 112 entries, each 44 bytes, linking each entry to the next and copying six 16-bit fields from a source table into fixed offsets.
- `dispatch_via_jump_table`: Uses a value from a structure to index into a jump table, and if the value is within a specific range, it performs a single byte write and calls another routine.
- `process_preference_data_2`: Pushes a pointer to the stack, performs several conditional library calls based on values in a structure, and executes bitwise operations and arithmetic before returning a pointer in a2.
- `initialize_preference_handlers`: The routine calls another routine several times with a global variable and values taken from a table indexed by the parameter, then returns zero.
- `update_control_parameters`: Calculates several values from a structure and a global variable, then calls another routine multiple times to update specific fields.
- `clamp_and_update_control_values`: The routine clamps two signed byte parameters to a range, optionally stores them into a structure and updates two short fields in a structure obtained from another routine.
- `call_library_vector_42_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_66_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `call_library_vector_72_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 72 of that base, returning its result to the caller.
- `call_library_vector_90_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `call_library_vector_132_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_156`: Library stub: loads a library base from a global variable and calls the library function at offset minus 156 of that base, returning its result to the caller.
- `call_library_vector_162_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `call_library_vector_198_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_204`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `call_library_vector_222`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_276_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `call_library_vector_294_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_324_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 324 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_396`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `call_library_vector_408`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `call_forbid_2`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit_2`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_3`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem_2`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_add_task`: Library stub: loads its arguments and the exec library base, calls AddTask and returns its result to the caller.
- `call_rem_task`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_find_task_3`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_signal_2`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal_2`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_add_port_2`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `call_rem_port_2`: Library stub: loads its arguments and the exec library base, calls RemPort and returns its result to the caller.
- `call_get_msg_3`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_reply_msg`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `call_find_port`: Library stub: loads its arguments and the exec library base, calls FindPort and returns its result to the caller.
- `call_close_library_3`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_device`: Library stub: loads its arguments and the exec library base, calls OpenDevice and returns its result to the caller.
- `call_close_device`: Library stub: loads its arguments and the exec library base, calls CloseDevice and returns its result to the caller.
- `call_do_i_o`: Library stub: loads its arguments and the exec library base, calls DoIO and returns its result to the caller.
- `call_send_i_o`: Library stub: loads its arguments and the exec library base, calls SendIO and returns its result to the caller.
- `call_abort_i_o`: Library stub: loads its arguments and the exec library base, calls AbortIO and returns its result to the caller.
- `call_open_library_3`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_init_semaphore`: Library stub: loads its arguments and the exec library base, calls InitSemaphore and returns its result to the caller.
- `call_obtain_semaphore`: Library stub: loads its arguments and the exec library base, calls ObtainSemaphore and returns its result to the caller.
- `call_release_semaphore`: Library stub: loads its arguments and the exec library base, calls ReleaseSemaphore and returns its result to the caller.
- `call_attempt_semaphore`: Library stub: loads its arguments and the exec library base, calls AttemptSemaphore and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_init_code`: Library stub: loads its arguments and the exec library base, calls InitCode and returns its result to the caller.
- `call_init_struct`: Library stub: loads its arguments and the exec library base, calls InitStruct and returns its result to the caller.
- `call_deallocate`: Library stub: loads its arguments and the exec library base, calls Deallocate and returns its result to the caller.
- `call_add_head`: Library stub: loads its arguments and the exec library base, calls AddHead and returns its result to the caller.
- `call_add_tail_2`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_rem_task_2`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_set_signal`: Library stub: loads its arguments and the exec library base, calls SetSignal and returns its result to the caller.
- `call_wait_2`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal_2`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_trap`: Library stub: loads its arguments and the exec library base, calls AllocTrap and returns its result to the caller.
- `call_free_trap`: Library stub: loads its arguments and the exec library base, calls FreeTrap and returns its result to the caller.
- `call_add_port_3`: Library stub: loads its arguments and the exec library base, calls AddPort and returns its result to the caller.
- `calculate_and_store_offset_2`: Calculates a value based on three 16-bit words from the stack, stores the result in a memory location, and calls another routine with several arguments from the stack.
- `decode_parameter_and_update_tables`: The routine extracts nibbles from a word taken from a global table using an input parameter, stores the nibbles in global variables, computes a 32-bit product via a helper, and updates three separate data structures using library calls.
- `process_preference_grid`: Iterates through multiple loops to extract values from tables and calls another routine with derived parameters based on a grid structure.
- `calculate_pointer_offset`: Loads a pointer from offset 4 of the stack into a0 and a1, then iterates through a memory range to find the distance between a1 and the end of a sequence of non-zero bytes, returning that distance in d0.
- `call_library_vector`: Pushes several values onto the stack, including a value from offset 4 of the stack and the constant minus 1, then calls a library function at offset 296 of a base address loaded from offset 8 of the stack.
- `configure_trap_with_semaphore`: The routine calls another routine with a global variable, adjusts a parameter, then performs several calls to another routine with computed offsets and constant values, and finally calls the first routine again with the global variable.
- `apply_preference_masks`: The routine calls another routine repeatedly with arguments derived from a mask in the third parameter and bits of the second parameter, using different constant offsets for each mask bit.
- `compare_and_return_constant`: Compares a 16-bit value from offset 6 of the stack to 9; if equal, it returns 0, otherwise it returns 8.
- `decrement_and_compare`: Decrements a 16-bit value from offset 6 of the stack by 1; if the result is not zero, it branches to another location, otherwise it returns 0 or 16 based on the result.
- `call_other_routines_with_params`: Calls another routine repeatedly with different combinations of the four short parameters and values derived from a global variable.
- `push_values_to_stack`: Checks if a word at offset 6 of the stack is non-zero; if so, it pushes four specific constant values onto the stack and branches to another routine.
- `update_preference_structure_2`: Pushes three 16-bit values onto the stack, calls a routine, and then restores the stack pointer before returning.
- `calculate_offset_address_3`: Performs several arithmetic operations and divisions on a 16-bit value from the stack, writes bytes to a destination pointed to by a structure, and calls another routine multiple times.
- `perform_division_loop_2`: If a longword is not negative, it performs a series of divisions and swaps; otherwise, it enters a loop that performs 16 iterations of addition and subtraction to update a value and a counter.
- `calculate_offset_address_2`: Performs multiple signed multiplications and swaps on registers to calculate a value, adds this value to a base pointer, and returns the resulting address in d0.
- `swap_and_call`: Pushes d2 to the stack, swaps d0 and d1, calls another routine, and then restores d2 before returning.
- `swap_and_call_variant`: Pushes d2 to the stack, swaps d0 and d1, calls another routine, moves d1 to d0, and restores d2 before returning.
- `negate_result_on_flag_2`: Pushes d2 to the stack, performs conditional negation on d2 and d1, and calls another routine if certain conditions are met.
- `call_and_negate_on_flag_2`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `transfer_stack_parameters`: Saves two registers to the stack, loads two 16-bit values from the stack, and branches to another location.
- `iterate_and_process_entries`: The routine loops over a range defined by two registers, building a pointer from a global variable and an index and calling another routine with a constant and that pointer on each iteration.
- `transfer_stack_words_and_branch`: Saves registers d2 and d3 to the stack, loads two 16-bit words from offsets 14 and 18 on the stack into those registers, and performs a short branch to another routine.
- `iterate_and_clear_entries`: The routine loops over a range defined by two registers, building a pointer from a global variable and an index and calling another routine with a constant, that pointer and an all-ones argument on each iteration.
- `dispatch_preference_updates`: The routine dispatches based on a global selector.
- `process_signed_values_variant_2`: Loads a value from a global pointer into d3, writes 47 to two global byte locations, clears a byte at a global location, writes 58 to a global location, calls another routine, and performs a series of arithmetic operations involving shifts, subtractions, and divisions before storing results into several global byte locations.
- `calculate_table_indices_2`: Initializes several registers, loads a value from a global pointer, and enters a conditional sequence that calls another routine multiple times, performs subtractions and comparisons, and eventually calls another routine with three values pushed onto the stack.
- `format_three_digits`: The routine converts the three integer parameters into decimal digits by division and subtraction, stores the resulting characters into a global variable sequentially, and returns zero.
- `initialize_system_resources_2`: Calls three different routines with specific constants, then performs a series of table lookups and assignments to two global variables, calculates an index using arithmetic and bit shifts, and calls a routine using a pointer retrieved from a table.
- `calculate_message_parameters`: Computes a series of values based on a global variable and performs conditional arithmetic to prepare parameters for a message allocation routine.
- `calculate_table_indices`: Updates three bytes in a table based on comparisons, performs arithmetic on several values, and calls another routine if a condition is met.
- `fills_digit_table_then_increments`: Writes five byte values through the pointer in a0, stepping forward and back, then sets d0 to 31 and compares it with d2, branching to a point that calls the digit-increment routine when the value is not below d2 and otherwise branching to a loop-continuation point.
- `frag_moveq_cmp_bge_bra`: Short code fragment that loads 30 into d0, then compares d0 with d2, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `increment_and_format_digits`: Increments d3 and, if the result exceeds 12, resets it to 1 and increments d4, wrapping d4 to 0 once it reaches 100.
- `decrement_and_call_2`: Loads three global pointers into registers, performs several conditional byte updates to those locations, calculates a series of values using arithmetic and shifts based on values at several global offsets, and finally performs a jump to an address stored in a table.
- `clamp_and_format_digits`: The routine clamps two input values, wrapping the first value to a minimum of zero and the second value to a range with a lower bound, then calls another routine to format the two values as three decimal digits.
- `allocate_and_configure_port_2`: Loads two values from the stack, calls another routine, and then conditionally calls several other routines to manage memory or devices, performs arithmetic on d2 and d3, and writes a value to an offset of 32 in a structure pointed to by a2.
- `manage_system_resources`: Clears two stack slots, calls a routine, and then performs a series of conditional checks and calls to various routines involving memory, semaphores, and device operations, including a call to a routine using a pointer from a global variable.
- `setup_preference_task`: Initializes message ports and adds a task to the system using a global variable as a parameter.
- `release_resource_structure_3`: Loads a value from the stack and two global pointers, performs a bitwise check, and then conditionally calls several routines to free memory, close devices, or remove tasks, and finally clears a global location.
- `send_io_request`: Populates an I/O request structure with a command, a longword, and a pointer from the stack, then calls a routine to process the request.
- `build_preferences_list`: The routine initializes a few globals, opens a DOS lock on a device and examines its directory entries, copying each name into a temporary buffer and printing it.
- `compare_byte_sequences_2`: Compares two byte sequences pointed to by arguments on the stack and returns 1 if the first sequence is less than or equal to the second, otherwise it returns 0.
- `initiate_preferences_buffer`: The routine allocates a block of memory for a preferences structure, stores the pointer in a global variable and writes the first word of the block with a pointer to the global variable itself.
- `free_linked_list_entries`: Iterates through a linked list of memory blocks pointed to by a global variable, freeing each block by calling another routine, and finally resets the global list pointers to zero.
- `iterate_table_and_compare`: The routine walks a table of routine pointers stored in a global variable, calling each in turn until one returns non-zero, then clears a 30-byte global buffer and returns a flag.
- `compare_padded_string`: Builds a 30-byte stack buffer filled with spaces and a null terminator, copies up to 29 characters from a global variable into it, then compares the buffer byte-for-byte with the input string and returns one on a full match or zero otherwise.
- `update_preference_attributes`: Calculates several values using multiplication and bit shifts, then performs multiple subroutine calls to update structure members and global variables.
- `dispatch_table_entry_3`: Clears d2, loads a pointer from a global variable, compares a value at offset 20 of that pointer to 16, and if equal, calls a routine at an address stored in a global variable.
- `dispatch_message_result`: Calls a subroutine, moves the result to d2, calls another subroutine using a pointer from a memory location, and then branches based on whether the result in d0 is less than 1, equal to 1, or greater than 1.
- `decrement_and_branch_4`: Decrements d0 by 2; if it is not zero, it branches to an earlier instruction, otherwise it branches to another location.
- `restore_and_branch`: Pushes two values onto the stack, calls another routine, and then branches to another location.
- `push_and_branch_2`: Pushes two longwords onto the stack and branches to another location.
- `call_external_routine`: Copies the value from a2 to a0, pushes a longword from an offset of a0 onto the stack, calls a routine at an address in a global variable, stores the result in a global variable, and then branches to another location or continues.
- `restore_registers_from_stack`: Restores the d2, a2, and a3 registers from the stack using the address pointed to by the stack pointer and then returns immediately.
- `copy_word_values`: Copies four 16-bit values from a structure pointed to by a register to another structure pointed to by a register.
- `dispatch_via_table_5`: Loads a pointer from a structure, retrieves a word from an offset of that pointer, and jumps to an address found in a table using that word as an index.
- `load_and_branch_2`: Pushes a value onto the stack, calls another routine, and then branches to another location.
- `conditionally_reset_global_flag`: The routine checks a global variable and a global byte for specific constant values and, if they match, calls another routine with a constant argument and clears the global variable.
- `decrement_and_branch`: Decrements a 16-bit value from the stack, and if the result is not zero, branches to another location; otherwise it sets d0 to zero and branches to another location.
- `return_constant_13`: Returns the constant an address in d0 to the caller without any other effect.
- `load_long_word`: Loads a 32-bit value from the stack into d0 and returns.
- `set_signal_and_store_byte`: The routine calls another routine twice with arguments derived from a global variable and a parameter, stores a byte from a register through a pointer, and then stores a different byte value through the same pointer.
- `store_and_clear`: Stores a word from the stack into d1, pushes d2 onto the stack, and clears d2 before branching.
- `compare_and_decrement`: Increments d2, compares a value at an offset of a0 with d1, and branches based on the result and the value of d2.
- `decrement_d2_and_pop`: Sets d0 to the value in d2, decrements d2 by one, and pops a long word from the stack into d2 before returning.
- `initialize_table_and_copy_data`: The routine clears a global variable, loops over a table to call another routine and copy word data from a table into memory, then copies several global values and inverts a block of words in a global variable.
- `call_library_function_2`: Pushes two long words onto the stack and calls a routine at a library vector.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_2`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write_3`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input_3`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output_3`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_delete_file`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `call_rename`: Library stub: loads its arguments and the dos library base, calls Rename and returns its result to the caller.
- `call_lock_3`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock_3`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine_2`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_date_stamp`: Library stub: loads its arguments and the dos library base, calls DateStamp and returns its result to the caller.
- `call_delay_2`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `update_pointer_structure`: Takes a pointer from the stack, sets the value at that pointer to itself, increments the value at that address by four, clears a longword at an offset of four, and sets a longword at an offset of eight.
- `manage_system_files`: Attempts to open and read files using library calls, and if certain conditions are met, performs write and delete operations on files specified by pointers in a table.
- `write_system_configuration_file`: The routine attempts to open the file named DEVS:system-configuration for writing using library stubs, writes 232 bytes from an input pointer, and closes the file.
- `allocate_message_entry_2`: Attempts to allocate a message buffer, and if successful, populates several fields of that buffer with parameters and a value from another routine before dispatching it.
- `delete_port_2`: Removes the port from a global list if a specific field is non-zero, sets status fields to indicate deletion, frees the associated signal bit, and releases the memory block.
- `setup_message_ports`: The routine calls another routine twice with the first argument and different constants, stores the results, and if either result is zero it calls another routine with the first argument and 1 and returns zero.
- `wait_for_signal`: The routine checks a global variable for non-zero, sets a bit in another global variable, calls another routine with a signal mask derived from a global variable, then repeatedly calls a delay routine while the first global variable remains non-zero, and optionally calls another routine with the parameter and 1 before returning.
- `validate_and_initialize_preferences`: Iterates through a table to copy bytes into a structure, then performs multiple subroutine calls to initialize various system parameters and update global variables.
- `validate_preference_count`: Clears d2, sets a byte at a global location, compares a value in a structure against 64 and 32, calls a subroutine, and then branches based on the result in d0 and the value of a global byte.
- `decrement_and_branch_preference_counter`: Decrements a 16-bit word in register d0 by two and branches to another routine if the result is not zero, otherwise it branches to a third routine.
- `copy_and_validate_data`: Calls two routines, then enters a loop that copies bytes from a table to a global variable and another table based on a counter up to 30.
- `copy_preference_bytes`: Checks a global word, then enters a loop that copies bytes from one table to two other locations based on a counter up to 30.
- `copy_and_call_preference`: Enters a loop to copy bytes between tables, then copies a long word from a global variable to another location and calls another routine.
- `call_message_handler`: Loads a pointer from a structure in a2, pushes a value from offset 86 of that structure onto the stack, calls a routine, and stores the result in a location pointed to by a4.
- `restore_registers_extended`: Restores registers d2 through d4 and a2 through a4 from the stack and returns.
- `copy_struct_fields_and_clear_flag`: The routine copies several word and byte fields between two memory blocks, copies a block of bytes between the blocks, and clears a global variable.
- `dispatch_via_table_3`: Loads a pointer from a global variable, retrieves a word from an offset, and if the word is within a specific range, uses it to calculate an offset for a jump to another location.
- `computes_mode_bits_and_calls`: Derives a value from a word at offset 38 of the structure at a0, masks it to two bits and shifts it left by 10 into a global variable.
- `passes_two_values_through_pointer`: Calls through a4 with the long at offset 50 of the structure pointed to by a2 and a global variable together with the constant 8.
- `passes_two_values_through_pointer_variant`: Calls through a4 with the long at offset 50 of the structure pointed to by a2, a global variable and the constant 16.
- `passes_masked_value_through_pointer`: Calls through a4 with the long at offset 50 of the structure pointed to by a2, a global variable and the constant 2.
- `passes_stored_long_to_pointer`: Pushes d0 onto the stack, loads the pointer at the address in a2, pushes the long at offset 50 of that structure, calls through a4, pops the stack frame and branches to a shared exit.
- `frag_clr_jsr_addq_bra`: Short code fragment that clears the stack, then calls clear_d0_and_restore, then adds 4 to a7, then jumps to another point in the code.
- `copies_value_and_calls_entry`: Copies a long from a global variable into another global variable, calls a library vector with an entry address computed from a table index, a pointer read through a register and a zero argument, then calls another routine and returns zero.
- `validate_and_process_data_2`: Copies a word value from one memory location to another, performs arithmetic operations on data from a structure, compares results against specific values, and calls a library function with calculated parameters when conditions are met.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `increments_word_global_conditionally`: Clears the data register d0 and loads a word global variable into it, compares it with a long global value and branches out when it is not lower, otherwise it increments the word global variable and stores the new value in a second global word, then branches to another routine.
- `frag_tst_bls_subq_bra`: Short code fragment that tests a fixed memory address, then branches if the comparison was lower or same (unsigned), then subtracts 1 from a fixed memory address, then jumps to another point in the code.
- `clears_long_when_marker_matches`: Compares the high and low words of the long at the address in a3 and checks that the high word equals the constant 53970; when both hold it calls a library routine with a global base and then clears that long to zero, otherwise it returns zero.
- `sets_flag_and_checks_marker_word`: Tests a global byte against 1 and a long at offset 20 of a global structure against 32, then calls a routine with the global byte, sets that global byte to 1, calls the routine with 1, and when the long at a3 has its halves equal to the marker 55838 it calls a library routine with argument 365 and clears the long.
- `frag_move_bra`: Short code fragment that copies d0 to the stack, then jumps to another point in the code.
- `clear_d0_and_restore`: Sets register d0 to zero and restores registers d2 through d3 and a2 through a4 from the stack.
- `dispatch_multiple_operations`: The routine conditionally calls another routine multiple times with different arguments derived from global variables and then calls it again with fixed arguments.
- `zero_d0_and_return`: Loads a 16-bit word from an offset of 6 from the stack into d0, sets d0 to zero, and returns.
- `update_display_bounds_high`: Compares global variables to update a specific global value and calls another routine to update display fields.
- `update_display_fields`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `update_display_bounds_low`: Compares global variables to update a different global value and calls another routine to update display fields.
- `update_display_fields_2`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `compare_and_call_2`: Compares 1 to a longword at a specific address; if 1 is less than or equal to that value, it branches to another location, otherwise it writes 1 to a global variable and calls another routine.
- `update_display_fields_3`: The routine calls another routine with a pointer to a global structure and a global variable, stores a global value into a global variable, calls another routine with a global variable and a global value, calls another routine with a global structure and a global variable and a constant, and calls another routine with an offset address and a global structure.
- `execute_preference_callback`: Saves registers, loads a pointer into a2, calls another routine, loads a pointer from offset 8 of a structure, follows a pointer at offset 56 of that structure to a byte at offset f, sign-extends it, and calls another routine with the result multiplied by 1.
- `dispatch_preference_message_2`: It clears d3, compares a longword at offset 20 of a structure in a2 to 16, and if equal, calls another routine and branches.
- `dispatch_preference_message`: Loads a pointer from a2, compares a longword at offset 20 of that pointer to 64 or 32, calls another routine, and if the result in d3 is not zero, pushes a pointer from a2 onto the stack and calls another routine.
- `decrement_and_branch_5`: Decrements a word in d0, branches if it is not zero, otherwise it branches to another location.
- `call_routine_with_parameters`: Pushes two longwords onto the stack, calls a routine at an address in a register, increments the stack pointer, and branches to another routine.
- `push_parameters_and_branch`: Pushes two longword constants onto the stack and performs a short branch to another routine.
- `transfer_and_call_message`: Loads a pointer into a0, pushes a value from an offset of a0 onto the stack, calls another routine, stores the result in a2, and branches to another location.
- `return_immediately_2`: Returns immediately after restoring registers d2, d3, and a2 from the stack.
- `copy_preference_struct`: The routine copies a set of fields from one structure to another, including several word fields, a byte field and an array of words, then calls another routine three times with fixed data pointers.
- `process_preference_structure_2`: Performs a complex sequence of table lookups, memory copies, and multiple subroutine calls to update various global variables and structure members based on calculated offsets and bitwise operations.
- `dispatch_signal_handler`: Loads several pointers from a structure, performs a comparison on a 16-bit value, and jumps to an address determined by a table lookup.
- `check_and_branch_to_table`: Saves registers to the stack, checks a word at offset 22 of the stack, and if a byte at offset 20 of a pointer in a1 is 3, it branches to a routine that clears d0 and branches to another routine.
- `process_preference_tables`: The routine reads a word from a table using an index, splits it into four nibbles into a global variable and then calls another routine three times with data from three different tables and a computed value.
- `store_computed_byte_and_recurse`: Stores a byte computed from three short parameters into a global variable at an offset derived from the first short parameter and then calls another routine with the first parameter increased by four.
- `set_preference_values`: The routine repeatedly calls another routine with arguments derived from a global variable table and a fixed data table, using the same handler pointer stored in a global variable.
- `call_other_routines_with_constants`: Calls another routine three times with the same arguments derived from a global variable and a constant using a library vector call.
- `handle_preference_signal`: The routine adjusts a short parameter with wrap-around and then calls another routine repeatedly with offsets derived from two word parameters and a global variable, conditionally invoking another routine based on a comparison with a global variable.
- `handle_preference_signal_2`: The routine calls a library vector function and then loops over a 16 by 16 grid, calling another routine with values derived from two words in a global variable.
- `modify_two_word_bits`: Clears a bit in two words of a global variable selected by the short parameter and then sets bits in those words based on the ushort parameter.
- `set_preferences_signal_handler`: The routine configures a signal handler for a preferences structure by invoking another routine with offsets derived from a global variable, checks the returned status, and if a specific condition is met updates the handler with a value obtained from the same helper.
- `dispatch_port_attributes`: Performs bitwise masking and subtraction to calculate values, then executes several subroutine calls to update status bytes and structure members.
- `process_preference_data`: Compares values in a structure against 64 and 32, calls a subroutine, then calls another subroutine using a pointer from a4, and branches based on the result in d0.
- `decrement_and_branch_counter`: Decrements a 16-bit value in register d0 and branches to another routine if the result is not zero, otherwise it branches to a third routine.
- `push_arguments_and_call_byte_copier`: Pushes two 32-bit values onto the stack, calls a routine to copy a 16-bit word and three bytes between structures, clears register d0, adjusts the stack pointer, and branches to another location.
- `push_two_pointers_and_branch`: Pushes two 32-bit pointers onto the stack and performs a short branch to another routine.
- `execute_message_call`: Loads a pointer from a structure in a2, pushes a value from offset 86 of that structure onto the stack, calls a routine, and stores the result in a location pointed to by a4, then branches based on the result.
- `restore_registers_2`: Restores registers d2, a2, a3, and a4 from the stack and returns.
- `copy_specific_bytes`: Copies a 16-bit word and three bytes from one structure to another using pointers provided on the stack.
- `dispatch_indexed_jump`: Loads a pointer from a global table, retrieves a word from offset 38 of the pointed structure, and performs a jump to an address calculated from a table using that word as an index after checking if it is between 94 and 111.
- `set_d0_and_branch_3`: Sets register d0 to 1 and branches to another routine.
- `branch_to_address`: Performs a short branch to a specific address.
- `execute_resource_setup`: Calls several routines using a pointer from a structure, performs a calculation using a value from a global table, and calls another routine with the result.
- `apply_preferences_screen_settings`: Pushes arguments to five graphics routines using the display structure pointer, then masks and sets the low nibble of a preference byte and returns zero.
- `call_allocation_routine`: Pushes d2 to the stack, loads a value from the stack into d2, pushes a constant, calls another routine, and restores d2 before returning.
- `call_free_block`: Loads a pointer from the stack and calls a routine to free a block of memory.
- `create_ext_io`: The routine allocates memory for an I/O request structure when the first argument is non-zero, initializes specific fields with constants and arguments, and returns the pointer to the block or zero.
- `delete_ext_io`: The routine clears specific fields in the I/O request structure and frees the memory block using the size stored within the structure, performing no operation if the pointer is zero.

### Empire - War Game of the Century v2.05 (1987)(Interstel Corporation)[cr VF].adf:Empire

- `branch_to_offset_2`: Performs a short branch to an offset of 272.
- `update_table_entry_2`: Saves registers to the stack, calculates an offset into a table using a value from d0, compares a longword at an offset of the table with a value at another location, and either stores a new longword or clears a longword at an incremented pointer.
- `copy_memory_block_with_loop`: Calls a library function, performs arithmetic on a pointer, and uses two loops to copy bytes from one memory area to another.
- `cleanup_multiple_pointers`: Loads a pointer from the stack, calls a routine at that pointer, and then sequentially checks and calls various routines using pointers stored at various offsets from a4 and a6.
- `call_library_functions_3`: Loads a pointer from an offset of 92 in a3 into a0, calls a routine at an offset of -384 in a6, loads the same pointer into a0 again, calls a routine at an offset of -372 in a6, and then returns.
- `execute_library_call_4`: Loads an address into a1, clears d0, calls a library function, stores the result in a location relative to a4, and otherwise returns.
- `jump_to_address_38`: Performs an absolute jump to an address.
- `call_global_library_function`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `calculate_offset_address_4`: Checks a value at offset 8 of a structure in a5 and compares a value at offset -420 of a4 against it, then performs multiplication and pointer arithmetic to update a destination address if certain conditions are met.
- `process_stack_and_branch`: Pushes a word from a structure in a5 onto the stack, calls another routine, and if the returned value in d0 is non-zero, stores d0 into a structure in a5, otherwise it sets d0 to 255 and branches.
- `test_and_clear_word_2`: Tests bit 2 of a byte at an offset of a pointer, and if set, clears a word at that pointer's location before branching to another routine.
- `execute_library_call_with_status`: Clears a word at offset -2 of a structure in a5, calls another routine using a pointer from a0, and if a word at a specific offset in a4 is non-zero, sets offset -2 of the structure in a5 to negative one and clears a word at an offset of a structure in a0 before returning.
- `check_device_status`: Sets up a stack frame, calculates a difference between two values from a structure pointed to by a2, stores the result in offset 4 of a5, and if the result is non-zero, pushes three values onto the stack and calls another routine before branching.
- `process_conditional_data_2`: Links a5, tests bit 1 of a word at an offset of a pointer from a5, and if set, pushes a pointer and two values to the stack, calls another routine, and stores the result at a negative offset from a5.
- `process_structure_data`: Clears a word at offset -2 of a5, loads a pointer from offset 8 of a5, and if specific bits in a word at offset 18 of that pointer are zero and a word at offset 16 is zero, it calls two different routines using values from the pointer before storing a word in offset -4 of a5.
- `tiny_moveq_unlk_rts_3`: Small routine of 3 instructions that loads 0 into d0, then removes the stack frame held in a5, then returns.
- `update_pointer_from_table`: Loads a pointer from an offset of a table into a global variable, checks if the pointer is null, and if not, performs several checks on the data at that pointer before updating a value at offset -8 of a structure in a5 and branching to another routine.
- `check_and_store_value`: Checks a longword at offset -4 of a5, calls a subroutine, and if the result is non-zero, stores that result back at offset -4 of a5.
- `clear_structure_bytes`: Copies a pointer from offset -4 of a structure in a5 to offset -8 of the same structure, then clears 24 bytes starting at that pointer using a loop.
- `process_conditional_pointer`: Tests bit 1 of a word at an offset of a pointer from a5; if set, it calls a routine and then checks a byte at an offset of a pointer to determine whether to clear a word at an offset of a5.
- `process_indexed_entry`: Writes 8000 hex to offset minus 6 of a5, increments a value at offset minus 10 of a5, calls another routine with several parameters on the stack, and enters a loop that updates a value in a5 based on the result.
- `test_byte_and_branch`: Tests a byte at offset negative 11 from a5; if the byte is zero, it branches to another location, otherwise it sets d0 to 128 and branches to another location.
- `set_structure_word`: Sets a 16-bit value of 16386 at offset -2 of a structure in a5 and branches to another location.
- `check_byte_and_set_register`: Tests a byte at offset minus 11 of a structure in a5 and, if it is zero, branches to another location; otherwise it sets d0 to 2 and branches to another location.
- `process_indexed_loop`: Pushes several values onto the stack, calls another routine, and then enters a loop that updates a value at offset minus 4 of a structure in a5 until d0 reaches zero.
- `test_and_set_flag`: Tests a byte at offset 11 of the structure in a5; if the byte is zero, it branches to another routine, otherwise it loads the value 128 into d0 and branches to another routine.
- `set_structure_word_small`: Sets a 16-bit value of 1 at offset -2 of a structure in a5 and branches to another location.
- `test_and_branch_byte`: Tests a byte at an offset of negative eleven from a pointer in a5; if the byte is zero, it branches to another routine, otherwise it loads the value two into d0 and branches to another routine.
- `process_indexed_loop_with_mask`: Pushes several values onto the stack, including a masked constant, calls another routine, and then enters a loop that updates a value at offset minus 4 of a structure in a5 until d0 reaches zero.
- `test_and_set_flag_2`: Tests a byte at offset negative 11 of the structure in a5; if the byte is zero, it branches to another routine, otherwise it loads the value 128 into d0 and branches to another routine.
- `set_structure_word_alt`: Sets a 16-bit value of 2 at offset -2 of a structure in a5 and branches to another location.
- `clear_d0_and_branch_3`: Sets d0 to zero and branches to another location.
- `initialize_structure_fields_2`: Clears several fields in a structure pointed to by a value at offset 16 of a5 and sets a bit in a field at offset 18 if a specific condition is met.
- `check_condition_and_branch`: Saves registers to the stack, loads a word from offset 8 of a structure in a5 into a2, loads a word from offset c of a5 into d7, and if d7 is not zero, branches to another routine; otherwise, it sets d0 to zero and branches to another routine.
- `increment_and_modify_data`: Compares d5 and d4 against d6 and d7, then if conditions are met, modifies a word at offset 8 of a structure in a0 and copies a byte from an address in a1 to d0.
- `update_and_branch`: Pushes a0 onto the stack, calls another routine, and if the result in d0 is not 65535, stores d0 at offset -6 of a5 and either branches or moves d5 to d0.
- `copy_byte_and_increment`: Copies a byte from offset -6 of a structure in a5 to the address in a2, then increments a2 and d4 before branching to another location.
- `increment_d5_and_branch`: Increments d5 by 1 and branches to another location.
- `move_d5_to_d0`: Copies the value from d5 to d0, restores d4 through d7 and a2 from the stack, unlocks a5, and returns.
- `update_buffer_from_structure`: Compares two words from a structure against zero, and if both are non-negative, reads a byte from a pointer, masks it, increments the pointer, and writes the byte to another pointer if a counter is non-negative.
- `loop_and_call_routine_2`: Masks a word from a negative offset of a5, pushes a pointer and the masked word to the stack, calls another routine, and then enters a loop that increments d0 and branches if it is not zero.
- `increment_d4_and_branch`: Increments d4 by 1 and branches to another location.
- `increment_register_and_branch`: Increments a 16-bit value in register d5 and performs a short branch to another routine.
- `move_d5_to_d0_alt`: Copies the value from d5 to d0, restores d2 and d4 through d7 and a2 from the stack, unlocks a5, and returns.
- `call_subroutine_with_word`: Links a5, loads a word from offset 8 of a5 into d0, pushes d0 to the stack, and calls a subroutine at offset 6fc.
- `check_and_branch_on_pointer`: Saves registers, loads a word from an offset of a5, and if that word is greater than zero, sets d0 to zero and branches; otherwise it returns.
- `compare_and_update_pointer`: Compares d7 to 8, and if less, performs arithmetic on d7, loads a pointer from a structure at offset -430 of a4 into a2, and if the pointer is not zero, compares a value at offset 4 of a2 with d7 and potentially updates a pointer at offset -8 of a5.
- `update_pointer_structure_4`: Subtracts d7 from a value at offset 4 of a2, and if the result is not less than 8, it calculates a new address using a2 and d7, stores a value from a structure at that address into offset 4 of a new location, and updates a pointer at offset -8 of a5.
- `update_and_dereference_pointer`: Stores a pointer from a2 into a location at an offset of a5, loads a new pointer from the address pointed to by a2 into a2, and branches.
- `calculate_and_store_results`: Performs arithmetic on d0 and d1, calls two subroutines, performs bit shifts and arithmetic on d0, calls a third subroutine, stores a value in a structure at offset -16 of a5, and calls a fourth subroutine if d0 is non-zero.
- `clear_d0_and_restore_2`: Sets d0 to zero, restores d6 through d7 and a2 from the stack, unlocks a5, and returns.
- `check_ascii_range_2`: Loads a 16-bit word from an offset of 8 in a5 and compares it against the range between 48 and 57 inclusive; if it falls within this range, it sets d0 to 1 and branches, otherwise it returns.
- `call_and_store_result_3`: Pushes a word from a structure onto the stack, calls another routine, and stores the result in a longword at an offset of a structure, otherwise it sets d0 to negative 255 and branches.
- `increment_list_pointer`: Adds 10 to a 32-bit value from offset 8 of a5, stores the result at offset -4 of a5, and calls another routine.
- `update_list_pointer`: Adds 10 to a 32-bit value from offset 8 of a5, stores the result at offset 8 of a structure pointed to by -4 of a5, calls another routine with a parameter from a4, and if a global variable at offset -440 of a4 is not null, updates that variable with a pointer derived from the structure in a5.
- `call_and_store_result_6`: Loads a word from the stack, pushes it onto the stack, calls another routine, and then stores the result in a local stack variable before returning or branching.
- `initialize_and_allocate`: Clears several memory locations with zero values, performs arithmetic operations on word values, calculates a size for allocation, and calls functions to free and allocate memory blocks.
- `call_push_and_branch`: Pushes d7 and a2 onto the stack, calls another routine, and then returns.
- `free_memory_block`: Checks if a pointer at offset 25708 of a4 is non-null, and if so, retrieves a 16-bit word from offset 8 of a structure pointed to by the value at offset -4 of a5, then calls another routine using that word as a parameter.
- `update_linked_list_2`: Calculates the difference between two pointers, stores the result in a structure, and if a global pointer is null, updates that pointer or a pointer within a second structure with the new address.
- `process_indexed_table_entry`: Clears a byte at offset minus 1 of a structure in a5, clears a word at offset minus 32744 of a structure in a4, and enters a loop that compares a word from offset minus 6 of a5 with a word from offset minus 420 of a4, performing arithmetic and checking a table at an offset of a4 before incrementing a value at offset minus 6 of a5.
- `compare_and_clear_word`: Compares a word from offset minus 6 of a structure in a5 with a word from offset minus 612 of a structure in a4, and if they are equal, stores 24 at offset minus 576 of a structure in a4 before branching to another routine.
- `calculate_offset_and_clear`: Multiplies a word by six, adds it to a base address in a4, stores the result in a location in a5, and clears a word in a5 if certain bit conditions are met.
- `modify_offset_word`: Sets a byte at offset -10 of a5 to 1, modifies a word at offset 12 of a5 based on a bitwise operation with a word at offset -452 of a4, and if bit 3 of a byte at offset 13 of a5 is set, performs further bitwise manipulations on the word at offset 12 of a5.
- `write_constant_and_branch`: Stores the constant 22 in a 16-bit word at offset -576 of a4 and branches.
- `evaluate_and_call_subroutine`: Loads a word from offset 12 of a5 into d0, and if bit 10 of d0 is set, sets a byte at offset -1 of a5, pushes two words from a5 onto the stack, calls another routine, and stores d0 at offset -14 of a5.
- `update_status_and_call_subroutines`: Tests bit 9 of d0, and if clear, calls a subroutine with a constant and a value from a structure, updates a longword, and performs further conditional subroutine calls based on bit tests and sign checks.
- `store_constant_and_call`: Pushes the word 1003 onto the stack, pushes a word from offset 8 of a5 onto the stack, calls a subroutine, adjusts the stack pointer, stores d0 into a structure at offset -14 of a5, and then either returns or sets d0 to negative one based on a test of a value at offset -32720 of a4.
- `write_structure_values`: Writes a 16-bit word from an offset of the stack frame to a location pointed to by another offset, and writes a 32-bit long from a third offset to a location at a 2-byte offset from that same destination.
- `recursively_update_entity_hierarchy_2`: Manipulates a word from a structure in a5, pushes several values onto the stack, and calls another routine.
- `update_scaled_value`: Multiplies a 16-bit word from a global variable by 3677, adds 3, masks the result with 32767, and stores the new value back into the global variable.
- `store_word_to_offset`: Stores a 16-bit word from an offset of 8 in a5 to an offset of -572 in a4 and returns.
- `call_and_store_result_4`: Pushes a word from a structure in a5 onto the stack, calls another routine, stores the returned longword at offset -4 of the structure in a5, and otherwise sets d0 to negative 1 and branches.
- `load_and_call_pointer`: Pushes two words from a structure in a5 onto the stack, loads a pointer from offset -4 of a5 into a0, pushes a word from offset 2 of a0 onto the stack, calls a subroutine, restores the stack pointer, stores d0 into a structure at offset -8 of a5, and then either returns or sets d0 to negative one based on a test of a value at offset -32720 of a4.
- `load_pointer_from_stack`: Loads a 32-bit long from an offset of the stack frame into register d0.
- `push_and_call_routine_2`: Sets up a stack frame, moves a word from an offset of a5 into d0, pushes d0, pushes a word from an offset of a5, pushes a value from an offset of a5, calls another routine, cleans the stack, unlinks a5, and returns.
- `compare_and_branch_6`: Saves registers to the stack, loads a value from an offset in the stack frame into d7, and if d7 is not greater than zero, it sets d0 to negative one and branches.
- `update_pointer_structure_3`: Calculates a value based on d7, updates a pointer at offset -12 of a5, and if a pointer from a stack location is non-zero, updates a location at offset -20 of a5 and potentially updates a pointer at offset -12 of a5.
- `update_pointer_structure_2`: Compares a pointer in a2 with d2 and, if they are not equal, copies a pointer from a2 to a location at offset -12 of a5, copies a value from offset 4 of a2 to d0, adds d7 to d0, stores the result at offset 4 of the location in a3, and finally stores a3 at offset -8 of a5.
- `subtract_and_branch_2`: Compares a longword at an offset of a5 with a0, and if a0 is greater or equal, subtracts d7 from a longword at an offset of a4 and branches to another location; otherwise it sets d0 to negative one and branches.
- `compare_and_subtract_long`: Compares a0 and a1, and if they are not equal, branches to another location; otherwise, it checks if the long value at a2 is non-zero, and if so, compares the long value at a2 with d2, potentially subtracting d7 from a value at an offset of a4 before branching.
- `modify_structure_data`: Adds d7 to a 32-bit value at offset 4 of a2, and if a comparison between a2 and d2 matches, it adds a 32-bit value from offset 4 of a structure pointed to by d2 to the value at offset 4 of a2 and updates the pointer at a2.
- `update_pointers_and_branch`: Stores the value of a2 into an offset of the stack frame, stores a value from another offset of the stack frame into a different offset of the stack frame, updates a2 with a pointer from a2, and branches.
- `clear_and_set_long`: Clears a 32-bit long at a location pointed to by an offset in the stack frame and then stores the value of register d7 into a 4-byte offset of that same location.
- `increment_and_store_byte`: Increments a 16-bit value at a global offset, loads a byte from an offset in the stack frame, stores it at a location pointed to by another global offset, and then increments that global offset.
- `clear_and_store_data`: Clears a word at a specific offset in a4, moves a value from a5 into a location in a4, pushes a value from a5 onto the stack, calls another routine, and then clears a byte at a location pointed to by a0 before returning.
- `parse_signed_decimal_string`: Reads an optional leading sign and then consumes decimal digits from a character string, accumulating them into a signed word stored through the second argument.
- `format_signed_integer`: Loads a pointer from a structure, checks if a longword is negative, and if so, writes a hyphen to the buffer and negates the value before calling another routine to convert the absolute value to a string and performing arithmetic on the result.
- `convert_hex_to_string`: Converts a 32-bit value into a hexadecimal string representation by extracting nibbles, mapping them to characters, and copying the resulting string to an output buffer.
- `convert_hex_to_string_2`: Extends a word from offset 12 of a5 to a longword, pushes it and a pointer from offset 8 of a5 onto the stack, and calls another routine.
- `convert_3bit_to_string`: Converts a 32-bit value into a string of ASCII digits by extracting 3-bit segments, adding 48 to each, and copying the resulting bytes to a destination buffer.
- `convert_hex_to_string_2_2`: Extends a word from offset 12 of a5 to a longword, pushes it and a pointer from offset 8 of a5 onto the stack, and calls another routine.
- `convert_math_result_to_string`: Calls another routine twice to obtain values, converts these values into ASCII characters by adding 48, stores them in a buffer, and returns the count.
- `compare_and_assign_pointer`: Checks if a byte at a pointer from offset 8 of a5 is non-zero, then compares a byte from a pointer at offset 12 of a5 with a byte from offset 8 of a5, and if they match, stores that pointer in d0.
- `increment_stack_value`: Increments a 32-bit value at offset -4 of a5 and branches.
- `increment_offset_value`: Increments a 16-bit word at offset 8 of a5 and branches.
- `zero_d0_and_return_2`: Sets register d0 to zero and returns.
- `call_subroutine_with_args_3`: Pushes two longwords from offsets 12 and 8 of a5 onto the stack and calls another routine.
- `compare_case_insensitive_strings`: The routine compares two byte strings character by character, converting uppercase letters to lowercase for comparison, and returns the difference between the first mismatching characters or zero if equal.
- `process_dual_byte_conversion`: Checks if words at offsets 16, 8, and 12 of a5 are non-zero, then calls another routine twice using bytes from offsets 8 and 12 as arguments, and finally stores the result of a subtraction into offset -2 of the structure in a5.
- `decrement_offset_value`: Decrements a 16-bit word at offset 16 of a5 and branches.
- `check_status_byte`: Tests a word at offset 16 of a5 and, if the byte at the pointer in offset 8 of a5 is non-zero, sets d0 to 1 and branches.
- `check_byte_status`: Loads a pointer from offset 12 of a5 into a0, and if the byte at that pointer is non-zero, sets d0 to 255 and branches.
- `unlock_mutex_and_clear_d0`: Clears register d0 and unlocks the mutex held in address a5 before returning.
- `convert_string_to_uppercase`: Iterates through a null-terminated string, calls another routine to convert each non-zero byte to uppercase, and writes the result back to the same memory location.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `convert_ascii_to_integer`: Loads a word from the stack, compares it against the decimal values 97 and 122, and if it falls within that range, subtracts 32 from it before returning.
- `call_and_store_result_5`: Pushes a word from offset 8 of a5 onto the stack, calls another routine, and then stores the returned value in offset -6 of a5, otherwise it sets d0 to -1 and branches.
- `increment_and_dispatch_byte`: Increments a word at offset 8 of a5, stores a byte from that location at offset -1 of a5, and then uses a value from offset 8 of a5 to perform a jump to an address from a table if a comparison succeeds.
- `frag_ori_bra_2`: Short code fragment that merges 24576 into the memory just below a4 (moving a4 down), then merges 120 into an indexed entry from a4, then merges 112 into the memory at a4 (advancing a4), then jumps to another point in the code.
- `frag_ori_movea_move_addq_bra`: Short code fragment that merges 24576 into an indexed entry from a3, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to the memory at an offset from a5, then adds 4 to the memory at an offset from a5, then jumps to another point in the code.
- `copy_character_data`: Reads character data from a table using a counter value as index, writes it to a buffer, and updates the counter and index values in local storage.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_jsr_addq_add_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls increment_and_dispatch_byte, then adds 4 to a7, then adds d0 to the memory at an offset from a5, then jumps to another point in the code.
- `increment_and_copy_byte`: Increments a word at an offset of a5, decrements a word at an offset of a4, and if the latter is non-negative, copies a masked byte from an offset of a5 to a location pointed to by a global variable.
- `process_masked_byte`: Loads a byte from an offset of minus one from a5 into d0, performs a bitwise AND on d0 with 255, pushes d0 onto the stack, calls another routine, adjusts the stack pointer, and branches to another location.
- `decrement_and_update_byte_buffer`: Decrements a 16-bit value in a global variable and, if the result is non-negative, copies a byte from an offset of minus one from a5 to a destination pointer stored at an offset of minus 496 from a4, then increments that pointer and masks the byte before branching to another routine.
- `mask_and_process_byte`: Loads a byte from an offset of minus one from a5, masks it to eight bits, pushes it onto the stack along with a pointer to an offset of minus five hundred four from a4, calls process_masked_word, cleans the stack, and branches to another routine.
- `execute_masked_word_call`: Pushes a pointer from an offset of minus 500 from a4 onto the stack, loads 255 into d0, pushes d0 onto the stack, calls another routine, adjusts the stack pointer, loads a word from an offset of minus 4 from a5 into d0, unlinks a5, and returns.
- `process_string_data_2`: Reads characters from a string until null terminator is found, updates a counter in a global variable, and writes each character to a buffer pointed to by another global variable.
- `frag_move_andi_pea_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to d0, then masks d0 with 255, then pushes the address of the memory at an offset from a4 onto the stack, then copies d0 to the stack, then calls process_masked_word, then adds 6 to a7, then jumps to another point in the code.
- `frag_pea_moveq_move_jsr_addq_movem_unlk`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then loads 255 into d0, then copies d0 to the stack, then calls process_masked_word, then adds 6 to a7, then copies the memory at an offset from a5 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `update_status_bit`: Reads a word from a structure, checks bit 15 to set or clear a byte at an offset of a5, and if bits 4 or 5 of the word are set, clears a word at an offset of the structure.
- `validate_and_update_status_structure`: Tests bits 6 and 7 of a byte at offset 19 of a structure; if both are set, it pushes the structure pointer and a value of negative one onto the stack and calls another routine.
- `call_status_update`: Pushes a2 to the stack, calls another routine, restores the stack, tests d0, and if non-zero, sets bit 5 of a byte at an offset of a2.
- `update_counter_and_byte`: Tests a byte at offset -1 of a5, and if not zero, increments a word at offset 8 of a2, then if that word is not greater than zero, it loads a byte from a pointer in a2, stores it in offset -4 of a5, and performs conditional branches based on its value.
- `call_subroutine_with_a2`: Pushes a2 onto the stack, calls another routine, and then branches.
- `set_bit_and_branch_2`: Sets bit 4 of a byte at offset 19 of a2, sets d0 to 255, and branches.
- `move_and_branch_4`: Moves a 16-bit word from offset -4 of a5 into d0 and branches.
- `update_status_via_subroutine_call`: Tests bit 1 of a byte at offset 25 of a structure in a2; if not set, it sets bit 0 of that byte, pushes three values from the structure onto the stack, and calls another routine.
- `update_status_and_register`: Stores d0 at offset 8 of a2, loads a pointer from offset 12 of a2, and if a bitwise test on a word from offset 18 of a2 passes and a byte at offset -1 of a5 is non-zero, sets d0 to 255 and stores it at offset 8 of a2.
- `clear_and_set_d0`: Sets d0 to 0, stores it at offset 8 of a2, sets d0 to 255, and branches.
- `decrement_and_copy_byte`: Decrements a word at offset 8 of a2, and if the result is non-negative, copies a byte from a pointer at offset 4 of a2 to d0 and increments that pointer.
- `call_subroutine_with_registers`: Pushes a2 onto the stack, calls another routine, restores d2 and a2 from the stack, unlocks a5, and returns.
- `process_masked_word`: Links a5, saves registers, loads a word from an offset of a2, performs a bitwise AND on a copy of it, stores a word at a negative offset from a5, and branches based on the result.
- `process_conditional_logic`: Performs bitwise operations on d0, stores a signed byte at a negative offset of a5, checks a word at an offset of a2, and calls another routine if certain conditions are met.
- `set_bit_and_negate_word`: Sets bit 0 of a byte at offset 19 of a structure in a2, checks a byte at offset -2 of a5, and if it is not zero, negates a word at offset 16 of a2 and stores the result at offset 10 of a2.
- `update_and_copy_data`: Decrements a word at offset 10 of a2, and if the result is non-negative, copies a byte from a pointer at offset 4 of a2 using a byte from offset 8 of a5 and increments that pointer.
- `push_masked_word`: Masks a word from offset 8 of a structure in a5 with 255, pushes the result and the value of a2 onto the stack, calls another routine, and branches to another location.
- `check_conditional_flag`: Tests bit 2 of a byte at offset 19 of a structure in a2, and if set, compares a word from offset 8 of a structure in a5 with the value 65535, otherwise it sets d0 to zero and branches.
- `execute_conditional_call`: Stores a byte from d1 at offset minus 1 of a structure in a5, and if a byte at offset minus 2 of a5 is non-zero and d1 equals 10, it pushes 2 to the stack, pushes an address from a4 minus 532, pushes a word from offset 20 of a2, pushes 2 to offset minus 10 of a5, calls another routine, cleans the stack, and stores 2 at offset minus 6 of a5 before branching to another routine.
- `call_and_set_values`: Pushes a word and a value from a structure onto the stack, calls another routine, stores the result in a location in a5, and sets a word at an offset in a5 to negative one.
- `execute_complex_update`: Sets a bit in a structure, performs multiple conditional checks on values in a5 and a2, and calls several different routines to update various longwords and words in a5 and a2.
- `reset_word_and_set_bit`: Sets a word at an offset of a5 to zero, compares that word to negative one, and if it is not negative one, sets bit 5 of a byte at an offset of a2.
- `set_bit_and_negate_word_2`: Compares a word at an offset of a5 with d1, and if they are equal, branches to another location; otherwise, it sets bit 4 of a byte at an offset of a2, checks a byte at an offset of a5, and if that byte is zero, branches to another location, otherwise it negates a word from an offset of a2 and stores it at another offset of a2 before branching.
- `test_bit_and_store`: Tests bit 2 of a byte at an offset of a2, and if that bit is clear, it stores zero into a different offset of a2 and branches.
- `copy_and_decrement_counter`: Copies a word from offset 16 of a2 to offset 10 of a2, moves a pointer from offset 12 of a2 to offset 4 of a2, and if a word at offset 8 of a5 is not 65535, decrements the word at offset 10 of a2 and, if it is non-negative, copies a byte from the pointer at offset 4 of a2 to the address in a0 and increments that pointer.
- `process_structure_byte`: Masks a byte from offset 8 of a structure in a5, pushes a2 and the masked byte onto the stack, calls another routine, and then checks if bit 4 or 5 of a byte at offset 18 of a2 is set, branching or returning -1 based on the result.
- `compare_word_and_branch`: Loads a word from offset minus 8 of a structure in a5 into d1, compares it to 65535, and branches to another location if they are not equal; otherwise it clears d0 and branches to another location.
- `restore_registers_and_return_2`: Moves the contents of d1 into d0, restores d2 and a2 from the stack, unlocks a5, and returns.
- `check_structure_status`: Links a stack frame, loads a pointer from an offset of the stack, tests a word at an offset of that pointer, and branches if it is zero or if bit 3 of a byte at another offset is set.
- `copy_values_to_structure`: Calls a subroutine, and if d0 is non-zero, copies d0 to offsets 4 and 12 of a structure in a0; otherwise it writes a word to offset -848 of a4 and sets d0 to 255.
- `update_structure_fields`: Copies a word from an offset of minus 844 from a4 to offset 16 of a0, performs a bitwise AND on offset 18 of a0 with 40949, and writes 0 to offsets 10 and 8 of a0 before unlocking a5 and returning.
- `dispatch_table_entry_4`: Initializes a stack frame with several zeroed bytes and a pointer, then checks a byte at a pointer in a0; if non-zero, it masks the byte, calculates an index, and jumps to a location in a jump table based on that index.
- `perform_bitwise_operations`: Performs bitwise OR operations on a byte at offset 96 of a4, a byte at offset 42 of a6, and a byte at offset 43 of a6, then branches to another location.
- `frag_ori_move_bra`: Short code fragment that merges 0 into the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `write_byte_and_branch`: Writes the byte value 1 to offset -2 of a structure in a5 and branches to another location.
- `frag_move_bra_2`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `increment_global_long`: Increments a longword at offset 8 of a structure in a5 and branches to another location.
- `frag_ori_andi_bra`: Short code fragment that merges 24576 into the memory just below a3 (moving a3 down), then masks the memory at a2 with 115, then jumps to another point in the code.
- `update_counter_and_process`: Updates a counter in a global structure and processes data based on comparisons with other values.
- `update_status_and_load_word`: Stores a 16-bit constant at offset negative twenty of a structure in a5, loads a pointer from offset twelve of the structure into a1, increments the value at that pointer, loads a 16-bit word from the address in a0 into d0, stores that word at offset negative forty of the structure, clears a byte at offset negative thirty-nine of the structure, and branches to another routine.
- `compare_and_reset_counter`: Compares two 16-bit words from offsets -20 and -8 of a structure in a5, and if the value at offset -20 is greater than or equal to the value at offset -8, it branches to another location; otherwise, it sets a 16-bit value at offset -8 of the structure in a5 to zero and branches to another location.
- `iterate_pointer_list_2`: Decrements a 16-bit value at offset -8 of a structure, and if the result is non-negative, it decrements a 16-bit value at offset -20, then potentially calls a routine using a pointer from offset -44 and a byte from a data buffer.
- `loop_and_call_function`: Decrements a 16-bit value at offset -8 of a structure in a6, and if the result is not negative, it pushes a byte from offset -5 of the structure to the stack, calls a function from a pointer at offset 16 of the structure, and loops.
- `loop_and_call_function_2`: Decrements a 16-bit value at offset -8 of a structure in a6, and if the result is not negative, it pushes a byte from offset -5 of the structure to the stack, calls a function from a pointer at offset 16 of the structure, and loops.
- `iterate_and_call_pointer`: Decrements a 16-bit value at offset -20 of a structure in a5, and while the value is not negative, it increments a 32-bit value at offset -44, fetches a byte from a pointer at offset -44, pushes it to the stack, and calls a function from a pointer at offset 16 of the structure in a loop.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `increment_and_compare_byte`: Increments a value at offset 12 of a structure in a5, compares a byte from offset 12 of a5 with 37, and branches based on the result of these comparisons.
- `negate_conditional_longwords`: Negates the longword in d0 if it is negative, negates the longword in d1 if it is negative, and then calls another routine before negating d1 again.
- `normalize_and_divide_16bit`: Normalizes a 16-bit divisor by shifting it left until its top bit is set, tracking the shift count, then divides a 32-bit dividend by it and corrects the quotient and remainder.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `loop_decrement_memory`: Loads two pointers from the stack and a word from the stack into d0, then enters a loop that decrements d0 and moves bytes from the end of the memory range pointed to by a1 to the end of the range pointed to by a0 until d0 reaches zero.
- `decrement_and_return`: Decrements d0 in a loop, loads a longword from offset 4 of the stack into d0, and returns.
- `copy_byte_conditionally`: Loads a0 and a1 from the stack, tests a byte at a1, and if it is non-zero, copies a byte from a0 to a decremented a1; if the byte was zero, it decrements a1 and returns.
- `load_pointers_and_count`: Loads two pointers from the stack into a0 and a1 and a word count into d0, then branches to another location.
- `check_memory_and_bit`: Compares d7 to a value from a table, then checks if a word at a specific offset of a2 is zero or if bit 2 of a byte at an offset of a2 is set, branching accordingly.
- `set_constant_and_branch`: Checks a value from the stack, and if it is not zero, it stores the constant 5584 into an offset of a structure and returns.
- `set_exec_signal`: Calls a routine at an offset from a pointer in a6, performs a bitwise AND on the returned value with 12288, and stores the result at offset -4 of a5.
- `call_set_exec_signal`: Call stub: calls set_exec_signal, then returns to its own caller.
- `call_system_function_12288`: If a value at offset -32720 of a4 is non-zero, it calls a subroutine, then calls a library function at offset -42 of a6, and if the result is all ones, calls a library function at offset -132 of a6.
- `call_system_function_48`: If a value at offset -32720 of a4 is non-zero, it calls a subroutine, then calls a library function at offset -48 of a6, and if the result is all ones, calls a library function at offset -132 of a6.
- `calculate_branch_address_2`: If a value at offset -32720 of a4 is non-zero, it calls a subroutine, then calls a library function at offset -66 of a6, and if the result is all ones, calls a library function at offset -132 of a6.
- `transfer_d7_to_d0_2`: If a value at offset -32720 of a4 is non-zero, it calls a subroutine, then calls a library function at offset -30 of a6, and if the result is zero, calls a library function at offset -132 of a6.
- `transfer_d7_to_d0`: Moves the value from d7 to d0, restores registers from the stack, unlocks a5, and returns.
- `call_routine_and_increment_2`: If a value at offset -32720 of a4 is non-zero, it calls a subroutine, then calls a library function at offset -36 of a6 using a pointer from a structure.
- `load_d0_from_a5_2`: If a value at offset -32720 of a4 is non-zero, it calls a subroutine, then calls a series of library functions at offsets -84, -90, -72, and -30 of a6, and if a value at offset -4 of a5 is zero, calls a library function at offset -132 of a6.
- `load_d0_from_a5`: Loads a longword from offset minus 4 of the address in a5 into d0, unlocks a5, and returns.
- `execute_library_logic_2`: Checks a value at an offset in a structure in a4, calls another routine, clears a word at an offset in a4, then loads a longword from offset 8 of a structure in a5 into d1 and calls a library routine using a pointer from a6.
- `execute_library_call_2`: Loads a longword from a specific offset in a5 into d1, calls a routine using a pointer from a4, stores the result in a location at offset minus 4 of a5, and if the result is zero, calls another routine using a pointer from a4 and performs several writes to a4 before returning.
- `load_d0_from_a5_alt`: Copies a longword from the address in a5 minus 4 into d0, unlocks a5, and returns.
- `initialize_library_and_clear_byte`: Checks a value at offset 19088 of a4, calls a routine using a pointer from a6, loads a byte from offset -1 of a pointer in a0, pushes that byte and the pointer onto the stack, calls another routine, clears a byte at offset -80 of a5 using a masked value from a0, and then pushes several values onto the stack before calling another routine.
- `clear_d0_and_restore_a6`: Sets d0 to zero, restores a6 from the stack, unlocks a5, and returns.
- `call_library_vector_198_4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_294_3`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_330_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `call_library_vector_336_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `call_library_vector_354`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `call_library_vector_360`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `update_linked_list_node`: Takes a pointer from the stack, copies it to itself, increments the pointer by 4, clears the longword at the new pointer location, and stores the new pointer at an offset of 8 from the original pointer.
- `process_byte_sequence_2`: Links a5, saves d7 and a2 through a3 to the stack, loads a pointer from offset 8 of a5 into a3, compares a word at offset 18644 of a4 with 32, and if it is greater than or equal, branches to another routine; otherwise, it loads a byte from a3 into d1, and if d1 is 32, 9, or 10, it branches to another routine, otherwise if d1 is 10 it increments the value at a3 and branches to another routine.
- `jump_to_address_in_pointer_3`: Performs a jump to the address stored in a pointer located in a data structure.
- `jump_to_check_handler_status`: Jump stub: passes control straight on to check_memory_and_bit.
- `initialize_window_structure_2`: Checks a value from a structure in a5, writes four words to offsets relative to a4, calls a routine using a pointer from a4, and then either calls another routine or returns.
- `manage_window_and_menu`: Compares a 16-bit value from offset 8 of a structure in a5 against 1 and 2, then either calls a routine at offset -72 from a pointer in a6 or calls a library routine at offset -450 from a6 to close windows or clear menus.
- `update_menu_item`: Loads a3 from offset 8 of a5, calls a routine at offset -144 from a6 using a pointer from a3, stores the result at offset -4 of a5, and if the word at offset 14 of a5 is non-zero, performs an OR operation with 257 on the word at offset 12 of the structure pointed to by the value at offset -4 of a5.
- `update_menu_strip`: Clears a bit in a structure at offset 12 of a pointer from a5, then calls two routines using a pointer from a4 to update a menu strip with the contents of a3.
- `update_intuition_item_state`: Calls a routine via a pointer in a table to retrieve an address, then if a specific word value is non-zero, sets bit 4 of a byte at offset 13 of that address and clears a byte at offset 18 of the retrieved structure.
- `execute_library_calls_2`: Calls two routines at offsets -342 and -354 from a6 using a pointer from offset 19092 of a4, calculates four values based on a structure pointed to by a0 (which is loaded from offset 12 of a5), pushes these values and a pointer from offset 8 of a5 onto the stack, and calls another routine.
- `call_subroutine_with_args_2`: Compares a long from offset 12 of a5 with a long at an offset of a4, and if they are equal, pushes several values onto the stack including -8, 15, d1, and the word from offset 8 of a5 before calling a routine at a relative address.
- `load_structure_pointer`: Loads a pointer from offset 8 of a5 into a0, copies words from offsets 8 and 10 of that pointer into d5 and d4, and checks if a longword at offset 19108 of a4 is non-zero to load it into a3.
- `compare_structure_fields`: Loads a pointer from offset 19104 of a4 into a3 and checks if it is zero.
- `scale_and_process_data`: If a word at offset 12 of a5 is non-zero, it performs divisions on d0 and d1, pushes the results to the stack, and calls another routine.
- `scale_and_store_values`: Divides d3 by 2, adds a word from offset -4 of a5 to the result, performs a second division using d5 and d2, performs arithmetic on bytes from offset 55 and 57 of a3 relative to a word at offset 10 of a3, and stores the final result in offset -40 of a5.
- `calculate_scaled_values_2`: Checks a word in a5, and if not less than or equal to zero, performs arithmetic involving bytes from a structure in a3, performs two divisions, and stores a result in offset -40 of a5 before branching to another routine.
- `calculate_scaled_quotients_2`: If d0 is not less than or equal to zero, it subtracts bytes from offset 54 and 56 of a3 from a word at offset 8 of a3, performs two division operations using d1 and d2, and stores the result in offset -40 of a5.
- `calculate_scaled_quotients`: Performs division on values from a5 and d3 using a divisor in d1, then stores the results in a5 and updates values from a4.
- `process_arithmetic_and_branch`: Adds a word from offset 24896 of a4 to d3, performs several comparisons and arithmetic operations on values stored at offsets 34, 36, and 30 of a5, and calls another routine if a comparison between d0 and d2 succeeds.
- `push_and_branch`: Pushes a word from offset c of a5 and a long from offset 8 of a5 onto the stack, calls a routine using a branch and link instruction, and then branches to another location.
- `calculate_scaled_indices`: Calculates two values by dividing the negation of words at offsets 34 and 36 of a5 by 8, stores these in the same offsets, and then updates offsets 30 and 32 of a5 based on a value from a global variable and the calculated values.
- `calculate_and_call_subroutine_2`: Performs arithmetic using values from a4 and a5, stores results in a5, and if a comparison between two values in a5 succeeds, calls another routine before branching to another location.
- `push_and_branch_3`: Pushes a word from offset 12 of a5 and a pointer from offset 8 of a5 onto the stack, calls a subroutine, and then branches to another location.
- `calculate_and_dispatch_values`: Performs several arithmetic operations using bytes and words from a structure in a3, calculates two new values in d6 and d7, pushes these values and others onto the stack, and calls two different routines.
- `process_arithmetic_and_messages`: Performs arithmetic operations using bytes from a structure in a3, calls a library function at a specific offset, and uses several library calls to modify IDCMP settings before performing arithmetic and updating a structure in a5.
- `calculate_arithmetic_results`: Performs arithmetic operations using bytes from a structure in a3 and values in d5 and d6, then writes a result to a structure in a5 and branches.
- `update_arithmetic_values`: Performs arithmetic on bytes from a structure in a3 and compares the result against values derived from a5, then branches based on the status of bytes at specific offsets in a5.
- `process_arithmetic_updates`: Performs several arithmetic operations on d0, d1, d3, d5, and d7, stores a word in a5 at offset -8, and updates values at offsets -4 and -11 of the structure in a5 based on various comparisons and conditional branches.
- `process_and_call_routine`: Performs arithmetic on d0, d1, d2, d3, and d6, updates a word at offset -2 of a5, and if certain conditions are met, sets a byte at offset -12 of a5 and calls a routine by pushing four extended long values and a pointer from offset 50 of a3 onto the stack.
- `set_bit_and_call_library`: Sets bit 0 of a byte at offset 25 of a structure in a3, then calls a routine using a pointer from a6 and branches to another routine.
- `update_window_parameters`: Writes two words from offsets relative to a5 into a structure pointed to by a pointer from a5, calls a routine using a pointer from a structure in a4, and then either calls another routine or calls a third routine after checking a word at offset -38 of a5.
- `increment_global_counter`: Increments a word at an offset relative to a4 and moves the value of a3 into d0 before restoring registers and returning.
- `manage_pointer_and_call`: Copies a pointer from offset 72 of a1 to offset -4 of a5, calls a routine at an offset from a pointer in a6, and then either calls another routine or copies a pointer from offset 19108 of a4 to offset -4 of a5.
- `manage_structure_and_call_2`: Loads a longword from offset 19104 of a4 into a0, stores it at an offset of minus 4 from a5, decrements a word at offset minus 17768 of a4, and performs several conditional branches and calls to routines using pointers from a6 and a1.
- `manage_structure_and_call`: Calls two library functions, compares a value in a0 with a value at a specific offset in a4, and if certain conditions are met, pushes two values to the stack and calls another routine.
- `compare_and_clear_bit`: Compares a longword at offset 19108 of a4 with a0, then calls two different routines, clears bit 0 of a byte at offset 37 of a structure in a0, and returns.
- `transfer_and_modify_byte`: Loads a long from offset 16 of a structure in a0 into offset -12 of a5, then loads another long from offset 18 of the new address into offset -8 of a5, and finally stores a byte from offset 12 of a5 into offset 4 of the address in a0.
- `transfer_pointer_data`: Loads a pointer from offset -12 of a5 into a0, moves a long from offset 26 of the address in a0 to offset -4 of a5, and if that long is non-zero, moves a byte from offset 12 of a5 into the address in a0 and moves a long from offset 16 of a0 to offset -4 of a5.
- `swap_pointer_values`: Loads a pointer from an offset relative to a5 into a0, then moves the long value at the address pointed to by a0 into a location relative to a5, and branches to another location.
- `update_structure_byte_2`: Loads a pointer from offset 8 of a5 into a0, moves a long from offset 24 of the address in a0 to offset -4 of a5, and if that long is non-zero, moves a byte from offset 12 of a5 into the address in a0 and moves a long from offset 16 of a0 to offset -4 of a5.
- `update_structure_byte`: Loads a0 from offset 8 of a5, moves a long from offset 14 of a0 to a location relative to a5, and if that long is non-zero, moves a word from offset c of a5 into d0, then moves that byte into offset 4 of the structure pointed to by the value at offset -8 of a5, and finally moves a long from offset c of that structure back to the location relative to a5.
- `unlock_address_register_five`: Releases the lock on address register five and returns.
- `process_indexed_memory_block`: Checks a global pointer, clears a word in a structure in a5, and if a specific condition is met, calls a library routine and clears a longword at a calculated offset.
- `jump_to_process_loop_with_library_call`: Jump stub: passes control straight on to process_loop_with_library_call.
- `jump_to_address_19`: Performs a long jump to the address contained in the constant value 1520.
- `jump_to_address_20`: Performs an indirect jump to the address stored in a longword.
- `jump_to_library_offset_forty`: Jumps to a library function at offset 40 from a base address loaded from a global variable.
- `jump_to_library_offset_zero`: Jumps to a library function at offset 0 from a base address loaded from a global variable.
- `jump_to_external_address_6`: Performs a long jump to a specific address in memory.
- `jump_to_address_8`: Jumps to an address stored in a longword at a specific location.
- `jump_to_address_40`: Performs an indirect jump to the address stored at the location specified by the jump instruction.
- `process_negative_value`: If a 16-bit value at offset 8 of a5 is negative, it stores 45 at a location calculated from a4 and a local variable, negates the value at offset 8 of a5, calls another routine with a pointer to a local variable and a pointer to a location in a4, then clears a byte at a location calculated from a4 and a local variable before returning; otherwise it returns.
- `divide_and_store_byte_2`: Divides a 16-bit value from offset 12 of the structure in a5 by 10, calls another routine with three arguments if the result is not zero, and then stores a byte calculated from a division of offset 12 by 10 into a table at an index derived from offset 14.
- `process_system_messages`: Checks a byte at an offset of a4, calls a subroutine, checks a word at another offset of a4, and if not zero, uses a pointer from a4 to call a subroutine via a pointer in a6, potentially calling another subroutine via a6 if a value in d0 is not zero.
- `push_and_call_subroutine`: Pushes a 32-bit value from offset minus 4 of a5 onto the stack, calls a subroutine, adjusts the stack pointer, and branches to another location.
- `loop_and_clear_memory`: Enters a loop that checks a word at offset -6 of a5; if the value is less than 5, it calculates an address based on that value, calls another routine, clears a longword at offset 4 of the calculated address, and decrements the value at offset -6 of a5.
- `close_device_and_jump`: Tests a longword at an offset from a4, and if non-zero, calls a routine at an offset from a6, pushes a value from a4 to the stack, and jumps to a routine at a relative offset.
- `process_event_sequence_logic`: Calls copy_and_update_structure and jump_to_external_address, performs arithmetic on d0, and if d0 equals zero, calls update_structure_and_copy three times with different constant values passed on the stack.
- `dispatch_indexed_jump_3`: Calculates an index by masking a value from a global variable, calls another routine, and then performs a jump to an address calculated from a table using a value from a structure in a5.
- `push_registers_and_call_2`: Pushes d2 and several other values onto the stack, sets d0 to 64, sets d1 to 214, and calls another routine before restoring d2 from the stack and returning.
- `update_structure_and_copy`: Performs multiple operations including copying 16 bytes from a table, writing specific bytes and words to a structure, calling a routine with a pointer to a structure, and performing a loop using a dbra instruction to copy data.
- `copy_and_update_structure_2`: Extends a byte from an offset of a4 to a longword, calls another routine, copies 16 bytes from a source at an offset of a4 to a destination at a pointer in d0, writes several values to a structure pointed to by d0, calls another routine, and updates two bytes at an offset of a4.
- `fetch_message_and_store`: Sets up a stack frame, pushes a6 to the stack, loads a pointer from an offset of a4 into a0, loads a pointer into a6, calls another routine, stores the result in a location at an offset of a5, and branches to another routine if the stored value is not zero.
- `free_memory_and_decrement_counter`: Links a5, restores a6 from the stack, sets a0 and a1 to the value stored at an offset of a5, loads 68 into d0, calls a routine at an offset of a6, decrements a word at an offset of a4, restores a6, and returns.
- `jump_to_indirect_address_2`: Performs a long jump to the address stored in a specific memory location.
- `jump_to_external_address`: Performs an unconditional jump to a long address.
- `jump_to_address_6`: Performs a jump to a longword address.
- `jump_to_zero`: Performs a jump to address zero.
- `execute_conditional_logic_5`: Calls a subroutine, stores a word from d0 into a structure at offset -2 of a5, and then checks a word at offset -24780 of a4 to decide whether to call another subroutine or branch.
- `return_constant_14`: Returns the constant an address in d0 to the caller without any other effect.
- `execute_sequential_calls`: Saves a6, calls four different routines with various arguments on the stack, clears a word at an offset from a4, and branches based on the result of a test on d0.
- `dispatch_message_and_call`: It saves registers, calls a routine, calls another routine, clears a word in a structure, loads a pointer from a global table, calls a library function, and if the result is non-zero, calls a second library function before branching.
- `set_structure_fields`: Pushes a word from a global variable into a structure at offset -10, sets three words at offsets -36, -34, and -38 of a5, and branches based on values in a4.
- `validate_structure_values`: Compares a word at offset 8 of a5 against two constants and a word at offset 10 of a5 against two other constants, otherwise it moves d1 to d0 and branches.
- `process_event_callback`: Pushes two words onto the stack, calls a subroutine, stores the result at an offset of -4 in a5, and if a value at a specific offset in a4 is non-zero, it calls another subroutine, performs table lookups using values from a0 and a1, and calls two more subroutines before branching.
- `dispatch_event_callback_and_retry`: Tests a word at offset negative 36 of a structure, and if non-zero, calls a function pointer retrieved from a table and a secondary function pointer based on the result stored at offset negative 14 of the structure, before looping back to the start of the routine.
- `process_event_structure_and_dispatch`: Copies several fields from a structure pointed to by a stack offset into local stack storage, calls a routine via a function pointer, and if a specific longword field equals four, calls another routine, checks a global flag, and performs a stack-based call to another routine before calling two more routines and branching back to a previous instruction.
- `update_counter_conditionally`: Loads a longword from offset -18 of a5 into d1, and if it equals an address, increments a word at offset -38 of a5, compares that word to 2, and if it is greater than 2, sets d0 to 0 and stores it at offset -36 of a5 before branching to another location; otherwise it returns.
- `decrement_and_test`: Decrements d1 in a loop, and if the loop finishes, compares a word at offset -20 of a5 to 232, and if equal, sets d0 to 0 and stores it at offset -34 of a5.
- `update_structure_fields_4`: Compares d1 to 104, and if equal, sets a word at offset -34 of a5 to 2, clears a word at offset -38 of a5, loads four longwords from a5 into d0 through d3, calls a subroutine using a pointer from a4, and then conditionally updates a word at offset -36 of a5.
- `process_conditional_logic_5`: It clears a word at offset -36 of a5, compares a word at offset -34 of a5 to two, and if they are not equal, pushes a word from offset -4 of a5 to the stack and calls a subroutine.
- `process_conditional_logic_4`: Compares a word at offset -34 of a5 to one, calls several routines using values from a5 and a4 on the stack, and performs an addition on a value from d0 before branching.
- `execute_indirect_call_with_offset`: Pushes a word from offset -10 of a structure in a5 onto the stack, calls a routine at a relative offset, and then sets d0 to 10 before branching to another routine.
- `call_relative_subroutine`: It pushes a word from an offset of a structure in a5 onto the stack, calls a routine, and then branches to another location.
- `dispatch_status_value_2`: Pushes a word from a structure in a5 onto the stack, calls a routine, increments the stack pointer, compares a word from a global variable to a value in a4, and conditionally calls another routine.
- `dispatch_status_value`: Compares a word from a global variable against constants, pushes two words from a structure onto the stack, calls a subroutine, and updates a word in a structure.
- `call_and_branch_3`: Calls another routine using a relative offset, clears d0, and branches to another routine.
- `execute_indirect_call_with_stack_value`: Pushes a word from offset -4 of a structure in a5 onto the stack, calls a routine at a relative offset, sets d0 to 10, and branches to another routine.
- `execute_indirect_call`: Pushes a word from offset -4 of a structure in a5 onto the stack, calls a subroutine at a relative offset, increments the stack pointer, and restores registers from the stack before returning.
- `compare_and_branch_7`: Links a5, saves registers, and compares a word from offset 8 of a5 to 80; if it is not less than 80, it sets d0 to zero and branches to another routine.
- `mask_and_test_word`: Performs a bitwise AND on a word from offset a of a structure in a5 with the constant 192, and if the result is non-zero, sets d0 to zero and branches; otherwise it branches to another location.
- `jump_via_offset`: Compares d1 to 0, and if it is between 0 and 10, subtracts 1 from d1 and performs a jump to an address calculated from the program counter plus the value in d1 shifted left by 1.
- `process_conditional_bit_flags`: Tests various bits in a structure at offset 11 of a5 and sets bits in a structure at offset 8 of a5, then performs arithmetic and comparisons involving a structure in a4 and a value in d7.
- `increment_and_branch_2`: Increments d7 by one and branches to another routine.
- `execute_short_sequence`: Pushes a word of 1 onto the stack, calls another routine, restores d7 and a2 from the stack, and returns.
- `calculate_and_store_quotients_2`: It calculates two quotients using division, stores several words at various negative offsets of a structure in a5, and branches to another routine if a word at offset 8 of a5 is non-zero.
- `call_library_and_modify_value`: Calls a library routine using a pointer from a6, and if a word at offset 8 of a5 is non-zero, modifies a value at offset -68 of a5 and reads a word from a calculated address.
- `calculate_and_store_results_2`: It writes a longword and a byte to a structure, calls a subroutine, performs arithmetic on values from a5 to update offsets in a5, calls another subroutine, and branches if d0 is not zero.
- `modify_structure_fields_2`: Pushes a value onto the stack, calls a routine, increments the stack pointer, and then conditionally branches based on a word at an offset in a5.
- `modify_structure_fields`: Sets bit 0 of a byte at an offset in a structure, writes a word to a structure, and calls a subroutine twice using a pointer from a structure if certain conditions are met.
- `transfer_structure_data`: Copies several fields from a structure pointed to by a memory offset in a5 to other offsets in a5, calls a routine using a pointer from a6, and if a specific value in a5 is four, performs several more calls and jumps.
- `process_conditional_logic_3`: Performs several conditional checks on a structure in a5, and if conditions are met, it calls multiple subroutines using pointers from a structure in a4 and updates values in a structure in a5.
- `clear_structure_word`: Clears a 16-bit word at offset -42 of a structure in a5 and branches to another routine.
- `clear_structure_fields`: Clears two 16-bit words at offsets -42 and -32 of a structure in a5, then checks if a longword at offset -50 of a5 is 8; if so, it compares a word at offset -54 of a5 to 69, sets bit 1 of a byte at offset 15 of a5, and branches to another routine.
- `set_structure_byte`: Compares d3 to 104 and, if equal, clears bit 0 of a byte at offset 6 of a5, stores 1 in a word at offset -34 of a5, and branches to another location.
- `modify_structure_bits_2`: Compares d3 to 232; if not equal, it branches to another location, otherwise it clears bit 0 of a byte at offset 6 of a5, moves d0 to offset -40 of a5, and either moves 17 to offset -32 of a5 or branches to another location based on bit 1 of a byte at offset 6 of a5.
- `process_conditional_values`: Compares d2 to 4096 and, if equal, pushes two words from a5 onto the stack, calls another routine, and then performs several comparisons on d0 before potentially clearing a word at offset -40 of a5 and branching to another location.
- `process_conditional_logic_2`: Pushes d0 to the stack, calls a subroutine, compares a word from a global structure in a4 to 1 or 2, and if not matching, checks a word in a global structure; it then calls another subroutine, clears bit 25 of a structure pointed to by a0, and potentially calls a third subroutine based on a word at offset -42 of a5.
- `calculate_split_values`: If a word at offset -54 of a5 is not zero, calls a subroutine, performs division on a word from offset 22632 of a4 by 100 and by 100, stores the quotients in a5, and calculates an absolute difference between a value in a5 and a value at offset -6 of a5.
- `calculate_absolute_difference_7`: Stores d2 in d3, subtracts a word in d0 from d3, and calculates the difference between a word from offset -12 of a5 and a word in d1.
- `calculate_absolute_difference_6`: Subtracts a word in d1 from a longword in d4 and compares the result to d3.
- `move_and_branch_7`: Subtracts d0 from d2, stores the result in d3, and branches to another routine.
- `calculate_absolute_difference_5`: Subtracts d1 from d4, stores the result in d0, and if the result is negative, negates it before branching.
- `process_and_call_subroutines`: Subtracts d1 from d4, stores the result in a structure in a5, compares it to a value at a specific offset in a4, and if it is not less than or equal, calls two different subroutines with specific stack setups before branching to another routine.
- `compare_and_call_conditional`: Tests a word at offset -42 of a5; if non-zero, it pushes 2 onto the stack, calls a routine with a pointer from a5, then compares a word from offset -24898 of a4 with a word from offset -2 of a5, calling another routine with decremented d1 and values from a4 if the comparison is not greater than zero.
- `compare_and_call_twice`: Adds d1 to a word from offset 20324 of a4, and if the result is not less than d2, increments d1 and calls a routine with d1 and a value from offset 24896 of a4, then potentially performs a second call with d1 and a value from offset 24898 of a4.
- `calculate_average_and_call`: Adds a word from a global variable to d1, compares the result to d2, and if the result is not less than d2, increments d1, calls another routine with two words from the stack, and checks a word at an offset of a5.
- `calculate_and_store_averages`: Calls several routines using pointers from a4, performs arithmetic to calculate averages from values in a5, and stores the results back into a5 before calling more routines and setting a byte at offset minus 42 of a5.
- `perform_stack_operations`: Clears a word at offset -42 of a5, pushes two words from a5 and two values from a4 onto the stack, calls two different routines, and then performs arithmetic using words from a5 before storing results in offsets -6 and -8 of a5.
- `call_subroutine_with_stack`: Sets d0 to 1, stores it at offset -38 of a5, pushes a pointer from offset -20 of a5 onto the stack, pushes two words from offset -8 and -6 of a5 onto the stack, calls another routine, cleans the stack, and branches to another location.
- `execute_handler_logic`: Clears the stack, calls a routine, clears a bit in a structure at offset 19104 of a4, calls a library routine if a word at offset -42 of a5 is not zero, calls another routine, and finally stores a calculated word into a structure at offset 10 of a5.
- `check_table_value`: Compares a word at offset 8 of a5 with 65535, and if they are not equal, sets d0 to zero and branches.
- `decrement_and_compare_2`: Decrements a word value stored at an offset in a structure and compares it with another value from a table.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `dispatch_conditional_write`: Loads a pointer from offset 12 of a5, moves a word from offset 38 of that pointer to d0 and offset -2 of a5, and if a longword at offset 8 of a5 is 64, checks if d0 is 7, 4, or another value to either write a byte to a global structure and call another routine, or branch.
- `frag_move_jsr_bra`: Short code fragment that copies 255 to the memory at an offset from a4, then calls another routine, then jumps to another point in the code.
- `dispatch_via_switch`: Checks if a 32-bit value at offset 8 of a structure in a5 is 32, calls two library routines using pointers from a global structure, and then performs a jump to a routine based on a value at offset -2 of the structure if it falls within a specific range.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `load_and_store_values`: Saves registers to the stack, loads a 16-bit word from an offset of 18644 from a4 into d0, stores d0 at offset 20 from a5, and then checks a 16-bit word at offset 18836 from a4 to either branch or move a value into d1.
- `process_event_state_and_update_buffer`: Updates state variables and dispatches an event logic loop, then enters a loop that iterates 6000 times to compare bytes from a table against a value in a structure and writes either a searched value, a direct byte, or a modified byte to a destination buffer.
- `transform_data_byte`: Extends a 16-bit value, uses it as an offset into a table relative to a global variable to read a byte, and if that byte is non-negative, reads another byte from a second table and stores the result incremented by two into a destination pointed to by a2.
- `frag_move_addq_bra`: Short code fragment that copies the memory at a3 to the memory at a2, then adds 1 to d7, then adds 1 to a3, then adds 1 to a2, then jumps to another point in the code.
- `update_state_and_dispatch`: Sets a 16-bit value at offset -18840 of a structure in a4, copies a 16-bit word from offset -18836 of a4 to offset -18 of a structure in a5, updates offset -18836 of a4 to 4, and writes 4 to a table at an offset calculated from a 16-bit value at offset -18862 of a4.
- `frag_move_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls process_conditional_menu_calls, then adds 2 to a7, then jumps to another point in the code.
- `stores_window_state_and_dispatches`: Repeats a loop while a 16-bit global variable equals 9, calling another routine and a jump-table dispatcher and continuing while the dispatcher returns zero.
- `maps_grid_cell_to_event_check`: Checks whether a 16-bit point in d0 and d1 lies inside a rectangle described by a structure, and if so, either jumps through a register when a global flag is zero, or computes a cell index from the offset position and reads a table entry to test it against a global value, then calls two routines.
- `calculate_and_call`: Multiplies a 16-bit value from offset -2 of a structure in a5 by 100, adds a value from offset -4, pushes the result to the stack, calls a routine, and returns.
- `run_message_event_loop`: Initializes the game structures and graphics, then runs a loop that repeatedly fetches messages from a message port, replies to each one, and handles message classes 4, 8, 256, 512 and 1024 by calling event dispatch routines and checking a mouse-style coordinate range against a table.
- `process_message_event_2`: Reads message fields from a structure and stores them in local variables.
- `process_message_data_2`: Reads message fields from a structure and stores them in local variables.
- `calculate_event_probability_index`: Calculates two values by dividing the difference between a structure field and a value from a table by three and four respectively, then uses these to compute a combined index.
- `frag_move_jsr_addq_clr_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls jump_to_lock, then adds 2 to a7, then clears the memory at an offset from a5, then jumps to another point in the code.
- `validate_and_update_structure_field`: Compares a longword at offset 220 of a structure with 256; if not equal, it pushes a word from offset 16 of the structure onto the stack, calls another routine, increments the stack pointer by 2, stores a word from d0 into offset 14 of the structure, tests a global word, and then either branches to another routine, clears offset 32 of the structure, or branches to a different location based on the value in d0.
- `process_message_event`: Checks for and processes incoming messages from a message port, updating internal state based on message type and content, then calls a conditional menu handler and performs cleanup operations.
- `process_conditional_menu_calls`: Compares a word from a global variable with a value at offset 8 of a structure in a5, then performs two conditional calls to a routine at offset -54 of a structure in a6 using data from offsets 19104 and 19108 of a4.
- `dispatch_via_table_6`: Links a5, saves registers, compares a word from offset 8 of a5 to 50, and if it is not less than 50, performs a jump to an address calculated by shifting d0 left by 2 and adding it to a base address.
- `branch_to_offset_3`: Performs a short branch to an offset.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_move_jsr_addq_moveq_bra`: Short code fragment that copies the memory at an offset from a4 to the stack, then calls perform_indirect_jump, then adds 2 to a7, then loads 0 into d0, then jumps to another point in the code.
- `frag_clr_jsr_addq_moveq_bra`: Short code fragment that clears the stack, then calls another routine, then adds 2 to a7, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `push_and_call_event`: Pushes the value 2 onto the stack, calls another routine, clears d0, and then branches to a specific offset.
- `frag_move_jsr_addq_moveq_bra_2`: Short code fragment that copies the memory at an offset from a4 to the stack, then calls jump_to_lock, then adds 2 to a7, then loads 0 into d0, then jumps to another point in the code.
- `call_dispatch_logic`: Pushes the value 1 onto the stack, calls another routine via a branch and link, clears d0, and then branches to a specific offset.
- `push_parameters_and_loop`: Pushes three longwords from a table in a4 onto the stack, calls another routine, and then enters a loop that stores the value of d0 into a 16-bit location at offset -2 of a structure in a5, decrementing d0 until it reaches zero before writing a value to a global variable and branching.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_cmpi_beq_bsr_bra`: Short code fragment that compares the memory at an offset from a4 with 9, then branches if the last result was zero, then calls another routine, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra_2`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra_3`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `frag_cmpi_bgt_eori_bra`: Short code fragment that compares the memory at an offset from a4 with 1, then branches if the comparison was greater, then exclusive-ors 15 into the memory at an offset from a4, then jumps to another point in the code.
- `toggle_bit_then_update_state`: Reads a word from a global variable, uses its low six bits as a shift count to toggle the corresponding bit in a second global word, then calls a helper with the masked bit, copies a structure, updates state from a bitmask and returns 0.
- `push_and_branch_logic`: Pushes the value 2 onto the stack, calls another routine, and then branches to another location.
- `run_init_sequence_dispatch`: Calls several routines in sequence, including a call that passes a value offset from a global base, a jump stub to a helper, and then calls the event dispatcher, and returns 0.
- `frag_movea_move_jsr_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies 65535 to the memory at a0, then calls another routine, then jumps to another point in the code.
- `frag_jsr_moveq_bra_4`: Short code fragment that calls jump_to_subroutine_3, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra_5`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `process_table_entries_3`: Sets two 16-bit values at offsets -10 and -8 of a structure in a5, then enters a loop that iterates based on the value at offset -8.
- `push_pointers_and_call`: Checks if a 16-bit value at offset -10 of a structure in a5 is zero, otherwise it pushes two longwords from a table in a4 onto the stack, clears the stack pointer, calls another routine, and branches.
- `frag_move_jsr_addq_moveq_bra_3`: Short code fragment that copies the memory at an offset from a4 to the stack, then calls perform_indirect_jump, then adds 2 to a7, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra_6`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `check_and_call_subroutine`: Compares a 16-bit value at offset -25152 of a table in a4 to 4, branches if equal, otherwise calls a subroutine, checks if d0 is non-zero, calls another subroutine if it is, clears d0, and branches to another location.
- `dispatch_event_sequence_2`: Copies a 16-bit value from a table in a4 to another location in the same table, calls another routine with 4 on the stack, calls another routine with a pointer from offset -6 of a structure in a5 on the stack, and if the result is non-zero, calls two more routines before branching.
- `frag_move_bsr_addq_bra_2`: Short code fragment that copies the memory at an offset from a4 to the stack, then calls process_conditional_menu_calls, then adds 2 to a7, then jumps to another point in the code.
- `frag_jsr_moveq_bra_7`: Short code fragment that calls jump_to_offset_2424, then loads 0 into d0, then jumps to another point in the code.
- `call_and_branch_conditional`: Calls another routine, checks if d0 is non-zero, and if so, calls another routine before clearing d0 and branching.
- `transfer_and_call_routine`: Copies two words from a table at offset 22656 of a4 to the stack, calls another routine, and then branches to another routine.
- `frag_jsr_moveq_bra_8`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `push_and_call_routine_3_2`: Clears the stack top, pushes the value 2 onto the stack, calls another routine, and then branches to another routine.
- `frag_jsr_bra`: Short code fragment that calls jump_to_offset_2442, then jumps to another point in the code.
- `frag_jsr_tst_beq_moveq_bra`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_bsr_moveq_bra`: Short code fragment that calls execute_sequential_calls, then calls jump_to_offset_36, then loads 0 into d0, then jumps to another point in the code.
- `frag_jsr_moveq_bra_9`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `call_and_branch_conditional_2`: Calls another routine, checks if d0 is non-zero, and if so, calls another routine before clearing d0 and branching.
- `update_rectangle_selection_table`: Fetches and centers rectangle data, searches a table for a value, and updates a 16-bit entry in a global table based on the search result and a comparison of coordinate values.
- `update_coordinate_and_dispatch`: Calculates an offset using a word from offset -8 of a5, clears a word at that offset in a table, moves a word from offset -4 of a5 to a table, calls another routine, writes 1 to a table at offset -18840, pushes two words from a table to the stack, calls another routine, and moves a word from a table into d0 before branching.
- `clear_and_branch_4`: Sets d0 to 0 and branches to another routine.
- `frag_jsr_tst_bne_bsr_moveq_bra`: Short code fragment that calls call_if_match, then tests d0, then branches if the last result was not zero, then calls jump_to_external_routine_7, then loads 0 into d0, then jumps to another point in the code.
- `evaluate_table_conditions_2`: Checks a byte at a calculated address from a table in a4, and if it is one less than two, it performs a series of checks on bytes at other calculated addresses from the table, potentially writing a word to offset 22500 of the table before branching.
- `read_and_compare_bytes`: Adds d0 to a0, extends a byte from the resulting address in a0 to a word in d0, adds d0 to a1, extends a byte from the resulting address in a1 to a word in d0, and if d0 is not 255, branches to another location; otherwise it writes 10 to offset 22499 of a table in a4 and branches to another location.
- `frag_bsr_moveq_bra`: Short code fragment that calls call_if_match, then loads 0 into d0, then jumps to another point in the code.
- `dispatch_and_clamp_event`: Copies a 16-bit value from a table in a4 to another location in the table, calls another routine with 5 on the stack, calls another routine with two values from a table in a4 on the stack, and if the result of a subsequent routine call with a pointer from offset -6 of a structure in a5 is non-zero, calls two more routines before branching.
- `dispatch_and_clamp_routine`: Pushes a word from a table to the stack, calls another routine, writes 1 to a table at offset -18840, pushes two words from a table to the stack, calls another routine, and moves a word from a table into d0 before branching.
- `push_parameters_and_decrement`: Pushes three longwords from a table in a4 onto the stack, calls another routine, and then enters a loop that stores d0 into a 16-bit location at offset -2 of a structure in a5, decrementing d0 until it reaches zero before writing a value to a global variable and branching.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_clr_jsr_addq_moveq_bra_2`: Short code fragment that clears the stack, then calls another routine, then adds 2 to a7, then loads 0 into d0, then jumps to another point in the code.
- `push_one_and_call`: Moves one into d0, pushes it onto the stack, calls a routine at a relative offset, increments the stack pointer by two, clears d0, and branches to another location.
- `decrements_table_entry_calls_routine`: Loads a byte from a table indexed by a word from a global variable and by another global offset, sign-extends it, and subtracts 1 from it.
- `clear_word_and_call`: Pushes a zero word and the value 1 onto the stack, calls a routine, then loads a word from a global variable and calls a second routine, after which it clears d0 and branches to a shared exit point.
- `frag_jsr_moveq_bra_10`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `set_and_clear_values`: Writes negative one to a word at the address pointed to by offset 10 of a structure in a5, calls two routines using values from a table on the stack, and if both calls return zero, clears a byte at a calculated address and returns zero; otherwise it returns.
- `clear_indexed_byte_conditionally`: Reads a word from a global variable and uses it as an index, subtracts one less than a second indexed byte from a third byte when the first indexed byte equals 1 and the second is greater than 1, then clears the byte at the index of the second table and returns the value 1.
- `frag_jsr_moveq_bra_11`: Short code fragment that calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `set_value_and_call`: Loads a pointer from offset 10 of a structure in a5 into a0, writes the value 8 to the location pointed to by a0, and calls another routine.
- `call_if_match`: Compares a word at offset -24656 of a4 to 8, and if they are equal, it pushes a word of 1 onto the stack and calls another routine before returning.
- `process_loop_with_library_call`: Calculates an address based on a word at offset -18500 of a4, performs several byte extractions and additions to update values at negative offsets of a5, calls a library routine using a pointer from a6, and then calls another routine using a pointer from a0 while pushing four extended longwords onto the stack.
- `process_and_call_subroutine`: Extends a word from a5 into a longword, calls a routine using a pointer from a4, extends four words from a5 into longwords, pushes them onto the stack, pushes a longword from a structure in a0 onto the stack, calls another routine, and then modifies several values in a5 and d6 before branching.
- `calculate_offset_values_2`: Compares a word from offset -24896 of a4 to 2; if less than 2, it loads a byte from offset 54 of a structure in a0, extends it, adds 1, and stores it at offset -8 of a5, then performs a calculation involving d1 and d3 to store a second value at offset -4 of a5.
- `calculate_offset_values`: Loads a byte from a structure in a0, performs arithmetic to calculate and store a value at offset minus 8 of a5 and another at offset minus 4 of a5, then checks a value from a4 to decide whether to calculate and store three additional values at offsets minus 6, minus 2, and another location in a5.
- `perform_complex_calculations_and_calls`: Calculates values based on a byte from a0 and stores them in a structure at a5, then performs five library calls using values from that structure and pointers from a0 and a4 before restoring registers and returning.
- `execute_indirect_jump_2`: Performs an indirect jump using the address stored in a longword at a specific location.
- `jump_to_address_27`: Performs an indirect jump to an address stored in a longword.
- `jump_to_lock`: Performs a jump to an address.
- `jump_to_load_index_90`: Jump stub: passes control straight on to load_index_90.
- `jump_to_update_structure_from_table_3`: Jump stub: passes control straight on to update_structure_from_table_3.
- `jump_to_calculate_and_call_handler_3`: Jump stub: passes control straight on to calculate_and_call_handler_3.
- `jump_to_execute_conditional_task_seque`: Jump stub: passes control straight on to execute_conditional_task_sequence.
- `jump_to_process_byte_and_call`: Jump stub: passes control straight on to process_byte_and_call.
- `jump_to_load_d0_with_96`: Jump stub: passes control straight on to load_d0_with_96.
- `jump_to_load_d0_with_64`: Jump stub: passes control straight on to load_d0_with_64.
- `jump_to_evaluate_conditional_parameter`: Jump stub: passes control straight on to evaluate_conditional_parameters.
- `jump_to_validate_and_call_handler`: Jump stub: passes control straight on to validate_and_call_handler.
- `jump_to_load_d0_with_88`: Jump stub: passes control straight on to load_d0_with_88.
- `jump_to_address_3`: Performs a long jump to the address contained in a0.
- `jump_to_address_23`: Performs a long jump to the address stored at offset 2ea of the current instruction.
- `jump_to_conditional_data_update`: Performs a long jump to the process_conditional_data routine.
- `jump_to_offset_2424`: Jumps to the address stored at offset 2424.
- `jump_to_load_d0_with_48`: Jump stub: passes control straight on to load_d0_with_48.
- `jump_to_execute_conditional_logic_3`: Jump stub: passes control straight on to execute_conditional_logic_3.
- `jump_to_set_d0_and_jump_c8`: Jump stub: passes control straight on to set_d0_and_jump_c8.
- `jump_to_calculation_routine`: Performs a jump to another routine that calculates and stores four values by reading bytes from a structure in a4 and writing the results to a structure in a5.
- `jump_to_copy_bytes_loop_2`: Jump stub: passes control straight on to copy_bytes_loop_2.
- `jump_to_offset_23ac`: Jumps to the address stored at offset 23ac.
- `jump_to_null_pointer`: Performs a jump to a null address.
- `jump_to_address_24`: Performs a long jump to the address stored at offset 3e4 of the current instruction.
- `jump_to_address_25`: Performs a long jump to the address stored at offset 3fc of the current instruction.
- `jump_to_offset_238e`: Jumps to the address stored at offset 238e.
- `jump_to_external_routine_6`: Jumps to another routine located at a long address.
- `jump_to_execute_library_sequence_2`: Jump stub: passes control straight on to execute_library_sequence_2.
- `jump_to_set_d0_and_jump_d0`: Jump stub: passes control straight on to set_d0_and_jump_d0.
- `jump_to_address_15`: Performs a long jump to the address stored in the constant value 1054.
- `jump_to_address_16`: Performs a long jump to the address stored in the constant value 1520.

The function list continues in: g2220-recovery-functions-2.md.
