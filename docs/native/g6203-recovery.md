# Game 6203 (evil dawn (19xx)(downunder software)(pd)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/06203). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (922384 top-level bytes in 48 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 15 of 15 units identical (bytes and relocations), 36 raw-word lines |
| Functions named and described | pass, 479 of 479 named (0 author symbols), 479 of 479 described (190 by rule, 206 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1179 of 1179 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 31296 bytes, 116 functions |
| Independent decoder cross-check (Ghidra against capstone) | 10425 of 11579 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 483091 |
| code | 45966 |
| data | 91959 |
| padding | 10552 |
| unused | 290816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Evil Dawn (19xx)(Downunder Software)(PD).adf:run | 2 | 575 | 16 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:PLAYER | 2 | 112 | 15 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:display | 48 | 2613 | 137 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:NOMEM | 2 | 33 | 1 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:copy | 2 | 576 | 37 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:LOADER | 2 | 465 | 43 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:Wait | 2 | 392 | 12 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1381 | 22 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 13 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 14 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1484 | 74 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 2 |
| Evil Dawn (19xx)(Downunder Software)(PD).adf:SPACE (raw code file, load address unknown) | 1 | 3888 | 116 |

## Cases handled

- evil dawn (19xx)(downunder software)(pd)/Evil Dawn (19xx)(Downunder Software)(PD).adf:Trashcan/LOADER: truncated hunk executable (hunk 0 runs past the end of the file), not loadable: data
- runtime segment an address: 302 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address (play-rs-m1500): 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 558 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 5 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- evil dawn (19xx)(downunder software)(pd)/Evil Dawn (19xx)(Downunder Software)(PD).adf:SPACE: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address (play-rs-m1500) and runtime segment an address): both forms recovered; writer: not identified statically (indirect store)
- self-modifying code at an address (9 bytes change between runtime segment an address and runtime segment an address (play-rs-m1500)): both forms recovered; writer: not identified statically (indirect store)
- evil dawn (19xx)(downunder software)(pd)/Evil Dawn (19xx)(Downunder Software)(PD).adf:PALLET5: raw file found loaded verbatim in runtime segment an address at an address; classified through the recovered segment

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Evil Dawn (19xx)(Downunder Software)(PD).adf:run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_entity_structure_fields`: Sets bit D0 modulo 8 in the byte at a1, then populates a structure through repeated allocation calls, storing values at offsets 0, 4, 8, 28 (zeroed), 32, 36, 40, 44 (zeroed), 48, 52, 56, 60, 64, and conditionally fills fields at offsets 68 and 72 from a table indexed by the first field.
- `allocate_fragment_and_copy_data`: Reads a byte from a table indexed by an entry index (multiplied by 4) into offset 20 of the structure in a1, computes a source offset at offset 24, then calls through a function pointer to allocate memory and issues command 88 via another dispatch call.
- `copy_fragment_data_and_initialize_entry`: Computes a destination offset by adding 11 to a value at offset 12 of the structure in a1, stores it at offset 16, then loops from index 0 to (value at offset 20 minus 1), copying one byte from source position (offset 24 plus index) in the buffer pointed to by a0 into the destination buffer at (destination offset times 4 plus loop counter).
- `initialize_fragment_entry`: Writes a type byte of 10 into a fragment table entry, copies two fields from a source slot to a destination slot, clears a field, stores a value at offset 16 of the entry, then calls a routine via a function pointer.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `initialize_object_instance_2`: Stores a field from offset 60 of the object structure in a1 into offset 104, then issues command code 88 through the dispatch function pointer in a5 with parameters including a width constant of 320 and a handle from offset 32.
- `initialize_object_instance`: Stores a pointer into an object table at an index derived from two offsets, issues two resource operations via command 88, then clears and populates fields of another entry in the same table using values from the source structure.
- `dispatch_resource_operations`: Issues a sequence of calls through the function pointer in a5, each time loading command code 88 into d0 and selecting a handler table from offsets in a2, while reading fields at various offsets of the structure in a1.
- `allocate_fragment_resources`: Allocates resources for a fragment by calling multiple allocation routines, stores pointers at offsets 12 and 16 of the structure in a1, then initializes linked list fields and flags based on whether a condition at offset 40 of the table indexed by a0 is zero or nonzero.
- `frag_move_jmp_4`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `frag_clr_moveq_add_lsr_move_bra`: Short code fragment that clears the memory at an offset from a1, then loads 4 into d2, then adds a1 to d2, then shifts d2 right by 2, then copies d2 to the memory at an offset from a1, then jumps to another point in the code.
- `unlink_node_from_linked_list`: Loops through a doubly-linked list by calling an allocator with size 24 and then size 28 to obtain new nodes, splicing each old node out of the list by updating the next-pointer of its predecessor and the previous-pointer of its successor.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:PLAYER

- `initialize_program_entry_point`: Stores the stack pointer and ExecBase into global variables, then calls FindTask with a null argument to obtain the current task structure.
- `frag_tst_beq_jsr_movea_moveq_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `frag_bset_move_rts`: Short code fragment that sets bit 1 of a fixed memory address, then copies 0 to d0, then returns.
- `frag_movea_moveq_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then copies 554 to a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `frag_move_movea_jsr_tst_beq_rts`: Short code fragment that copies an address to d0, then copies 2 to d1, then copies a fixed memory address to a6, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a fixed memory address, then returns.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `frag_bsr_divu_move_rts`: Short code fragment that calls another routine (2 times in a row), then divides d0 by 2 (unsigned), then copies d0 to a fixed memory address, then calls another routine, then returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_close`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `frag_move_rts_2`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then copies 225 to a fixed memory address, then copies 64 to a fixed memory address, then copies 33281 to a fixed memory address, then returns.
- `frag_btst_bne_rts`: Short code fragment that tests bit 6 of a fixed memory address, then branches if the last result was not zero, then returns.
- `fade_audio_volume_down`: Loops ten thousand times decrementing a byte counter starting at 65, writing it to the AUD0VOL hardware register each iteration to ramp volume down.
- `frag_movea_move_divu_clr_dbra_rts_jmp`: Short code fragment that copies a fixed memory address to a1, then copies a fixed memory address to d1, then divides d1 by 2 (unsigned), then clears the memory at a1 (advancing a1), then loops back while counting down d1, then returns, then copies 0 to d0, then jumps to another point in the code.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:display

- `parse_startup_command_line`: Saves the stack pointer, argument length, and argument string pointer into global variables, then stores the ExecBase address.
- `close_library_and_reply_message`: Switches to an alternate stack pointer from a global variable, then if a stored library pointer is nonzero calls CloseLibrary on it.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_open_2`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_2`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read_2`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `initialize_display_resources`: Initializes display and input resources by opening graphics and intuition libraries, creating a screen and window objects, allocating chip memory for a bitmap, and setting up a timer signal via a cycling task.
- `initialize_graphics_data_from_buffer`: Clears two global words, stores pointers and counts read from byte fields at offsets 17 and 108 of the input structure.
- `process_display_update_cycle_2`: Iterates over a table of entries, accumulating values from a parallel array into each entry's accumulator; when an accumulator exceeds 16384 it subtracts 16384, sets a dirty flag, and shifts word entries in a separate word array left or right depending on a direction bit.
- `frag_moveq_move_asl_movea_adda_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then shifts d0 left by 1, then copies d0 to a0, then adds 314 to a0, then copies the memory at an offset from a6 to the memory at a0, then jumps to another point in the code.
- `shift_word_array_entries`: Reads a start index from offset -14 of the frame, saves the word at that index in a table (indexed by word) into a local slot, then shifts subsequent entries downward by one position in a loop.
- `frag_moveq_move_asl_movea_adda_addq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a6 to d0, then shifts d0 left by 1, then copies d0 to a0, then adds 314 to a0, then copies the memory at an offset from a6 to the memory at a0, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `process_display_update_cycle`: Checks a flag at offset -18 of the stack frame; if set, calls another routine with three parameters from global variables.
- `frag_clr_bra`: Short code fragment that clears a fixed memory address, then jumps to another point in the code.
- `process_input_events`: Loops, retrieving input event data from a global pointer and extracting event type, class, and coordinate fields into globals.
- `initialize_display_interface`: Checks two global flags to decide whether to open a file via another routine and store the result in a global word.
- `check_and_init_display`: Checks whether the first byte of its parameter is nonzero, then conditionally opens a file and allocates memory if a global flag is set.
- `cleanup_allocated_resources`: Clears a word variable and sets another to one, then conditionally frees multiple global memory pointers by calling deallocation routines on each.
- `calculate_string_length`: Calculates the length of a null-terminated string by incrementing a counter for each character until it reaches the null terminator.
- `read_display_structure_fields_into`: Reads four 16-bit fields at offsets 18, 20, 34, and 36 from a task structure pointed to by offset 8 of the frame pointer, clamps a byte at offset 26 to a maximum of 6, and stores these values into global variables.
- `frag_movea_move_cmpi_bgt_clr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then compares d0 with 320, then branches if the comparison was greater, then clears a fixed memory address, then jumps to another point in the code.
- `allocate_display_bitmaps`: Sets a global flags word to 32768, or to 32772 if a 16-bit field at offset 36 of the task structure pointed to by offset 8 of a6 exceeds 256.
- `allocate_and_initialize_display`: Computes a pointer at offset 44 into a global structure, reads a byte from offset 17 of the task structure pointed to by offset 8 of a6 and passes it along with that pointer to another routine, then conditionally calls a sub-routine if bit 3 of the flags at offset 106 is set.
- `check_cached_dimensions_match`: Calls a routine passing a global pointer, then compares two pairs of 16-bit fields at offsets minus 14 and minus 18, and minus 16 and minus 20 from the frame pointer in a6.
- `build_sprite_pointer_table`: Calls another routine with two 16-bit values from local variables and a pointer, then computes a byte count from two 16-bit fields at offsets 18 and 20 of a structure pointed to by offset 8 in a6 (adding 15, shifting right by 4, doubling) and calls a routine with that count and the height field.
- `frag_move_bra_2`: Short code fragment that copies 28 to the memory at an offset from a6, then jumps to another point in the code.
- `reset_global_pointers`: Clears two global pointer variables and calls library functions to perform cleanup operations on them before returning zero.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `copy_tile_data_to_screen`: Copies tile bytes from a source table to a destination buffer using nested loops over rows and columns, computing offsets via multiplication through another routine.
- `modify_task_flags`: Modifies flags in task structures by either setting or clearing specific bits based on a parameter value, then performs several library calls related to task management.
- `open_file_and_allocate_memory`: Opens a file using a library call, stores the result in global variables, allocates memory, and copies data from the opened file to allocated memory locations.
- `close_file_and_reset_pointers`: Closes an open file handle if one exists, resets several global pointers to negative one, allocates memory, and clears specific memory locations before returning.
- `store_signed_decimal`: Reads a signed decimal number from the string pointed to by its argument and stores the resulting value into the long at offset 8 of the structure in a6, then returns.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers using multiple 16-bit multiplication and addition steps to produce a 32-bit result in d0.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_add_head`: Library stub: loads its arguments and the exec library base, calls AddHead and returns its result to the caller.
- `call_add_task`: Library stub: loads its arguments and the exec library base, calls AddTask and returns its result to the caller.
- `call_rem_task`: Library stub: loads its arguments and the exec library base, calls RemTask and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_signal`: Library stub: loads its arguments and the exec library base, calls Signal and returns its result to the caller.
- `call_alloc_signal`: Library stub: loads its arguments and the exec library base, calls AllocSignal and returns its result to the caller.
- `call_free_signal`: Library stub: loads its arguments and the exec library base, calls FreeSignal and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_reply_msg`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `initialize_structure_fields`: Sets a byte field in a structure to one, then calls another function with parameters including an offset from the structure address.
- `update_counter_and_call_function`: Updates a counter field in a structure, performs a conditional call to another function if the counter is less than eight, and increments the counter after the call.
- `load_sprite_data_entry`: Checks whether a byte counter at offset 108 of a structure is below 8, then reads 14 bytes from a source into local variables.
- `frag_link_movea_cmpi_beq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was zero, then loads 0 into d0, then removes the stack frame held in a6, then returns.
- `copy_bytes_and_dispatch_chunk`: Copies 173 bytes from a pointer found at offset 4 of its parameter structure into a local stack buffer using a byte-copy loop with dbra.
- `dispatch_chunk_handler`: Calls a chunk-header reader routine with a local stack variable as argument and stores the returned value.
- `frag_lea_move_bra`: Short code fragment that loads the address of the memory at an offset from a7 into a7, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_bne_moveq_move_bra`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not zero, then loads 249 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `initialize_display_layer_buffer`: Calls another routine to obtain a handle, stores the result at offset -218 from a6, then passes it along with a 512-byte size and a local buffer at offset -196 to a second routine.
- `frag_moveq_move_bra`: Short code fragment that loads 250 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_tst_bpl_move_cmpi_beq_unlk_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was not negative, then copies the memory at an offset from a6 to d0, then compares d0 with an address, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_pea_jsr_addq_move_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `populate_structure_fields`: Initializes fields in a structure pointed to by the second argument by storing four function pointers at offsets 0, 4, 8, and 12, then clears byte fields at offsets 16, 17, 102, and 108.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_init_code`: Library stub: loads its arguments and the exec library base, calls InitCode and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_alloc_abs`: Library stub: loads its arguments and the exec library base, calls AllocAbs and returns its result to the caller.
- `call_enqueue`: Library stub: loads its arguments and the exec library base, calls Enqueue and returns its result to the caller.
- `call_add_task_2`: Library stub: loads its arguments and the exec library base, calls AddTask and returns its result to the caller.
- `call_find_task_2`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_reply_msg_2`: Library stub: loads its arguments and the exec library base, calls ReplyMsg and returns its result to the caller.
- `call_find_port`: Library stub: loads its arguments and the exec library base, calls FindPort and returns its result to the caller.
- `process_data_and_call_library`: Copies a block of 28 bytes from a global variable to a local stack array, calls another routine, and if the result is non-zero, performs several writes to a structure pointed to by a value derived from the result, calls another routine twice, and calls another routine once.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d2, then returns.
- `call_library_vector_192`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `call_library_vector_270`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `call_library_vector_390`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `call_library_vector_402`: Library stub: loads a library base from a global variable and calls the library function at offset minus 402 of that base, returning its result to the caller.
- `execute_with_status_check`: Calls a routine via a global pointer and returns either a byte from a stack-allocated buffer or a negative error code if the call fails or returns a non-success status.
- `handle_game_event`: The routine is 21 instructions long but ends with an immediate return, performing no observable work on data or registers.
- `advance_pointer_past_flagged`: Advances the pointer by one byte while the byte at offset 16 of the pointed-to value has bit 3 set, and returns the pointer once that condition is no longer true.
- `parse_signed_decimal_number`: Parses an optional plus or minus sign followed by decimal digits from a string, storing the signed value through a pointer.
- `seek_and_check`: It stores a sentinel value, then, when given a positive file handle, seeks to the end and back to the start, returning the resulting position or a negative value when the seek fails.
- `initialize_file_struct`: Zeroes multiple fields of a structure pointed to by the second argument, stores the file handle from the first argument at offset 8, and calls a seek-and-check routine.
- `open_rgroup`: Copies several longword fields from one structure into a second structure, computes a new field from the difference of two source fields plus another field, clears the remaining fields, and returns a negative error code if that value exceeds a limit or is odd.
- `close_rgroup`: If the first longword of the structure passed in is nonzero, adds the difference between a field at offset 12 of the structure and the value at offset 12 of the referenced structure to the field at offset 32, copies the new value to offset 12, and returns zero.
- `skip_fwd`: When the requested byte count is positive, seeks the file handle at offset 8 of the structure by that count, and on failure returns a negative error code; on success it adds the count to the field at offset 12 and returns zero.
- `process_chunk_header`: Calculates a byte count from fields in a structure, calls a skip routine, then reads eight bytes into the structure via a library read call.
- `frag_link_movem_moveq_tst_bpl_bra`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then loads 0 into d7, then tests the memory at an offset from a6, then branches if the last result was not negative, then loads 250 into d7, then jumps to another point in the code.
- `frag_movea_move_sub_cmp_ble_moveq_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a0 from d0, then copies the memory at an offset from a6 to d1, then compares d1 with d0, then branches if the comparison was less or equal, then loads 248 into d7, then jumps to another point in the code.
- `read_data_from_file`: Checks whether a longword at offset 16 of the structure in a6 is positive, then calls a library read routine using the file handle from offset 8 of a nested pointer and a buffer address from offset 12.
- `frag_moveq_bra`: Short code fragment that loads 247 into d7, then jumps to another point in the code.
- `frag_move_movea_add_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies the memory at an offset from a6 to a0, then adds d0 to the memory at an offset from a0 (2 times in a row), then copies d7 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `empty_c_function`: Compiled C function with no body: sets up a stack frame with link, removes it with unlk and returns without doing any work.
- `read_iff`: Opens a RIFF stream, reads the chunk header, and if it equals one of three constants calls the handler whose pointer is stored at offset 0, 8 or 12 of the structure passed in.
- `open_riff_group_stream`: Sets a word field at offset -42 from a6 to one, then calls another routine with a pointer to a local stack variable and the value from offset 8 of a6.
- `frag_movea_cmpi_bne_clr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was not zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `dispatch_chunk_by_identifier_2`: Stores a longword from offset 12 of the frame in a6, pushes the address at offset minus 24 as an argument, and calls a routine to process a chunk header.
- `dispatch_chunk_by_identifier`: Compares a longword at offset minus 16 from a6 against the four-character constant 'PROP'; if not equal it clears a word at offset minus 42.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_clr_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `get_fchunk_hdr`: Calls the chunk-header reader on its argument and, when the returned longword equals the constant a fixed address, stores the value negative 9 into offset 20 of the structure and returns that value.
- `read_chunk_and_jump_table_dispatch`: Creates a stack frame, saves d7 and a5, calls a chunk-header processing routine to read eight bytes into a structure, then uses the returned identifier to search a jump table of five entries by comparing against known constants.
- `store_d7_to_structure`: Stores the value of d7 into a field at offset 20 of a structure pointed to by a6.
- `dispatch_chunk_type_table`: Calls a routine with the long at offset 8 of the frame pointer to obtain a type identifier, then iterates downward from 32 in steps of 8, comparing the identifier against entries in a global comparison table.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `read_hex_nibbles_into_words`: Reads a byte count from a structure field and clamps it against a value from another pointer argument, then calls a routine to read that many groups of three bytes from the source.
- `convert_hex_nibbles_to_words`: Reads three bytes from local stack variables at offsets minus 11, minus 10, and minus 9, shifts each right by 4 to extract high nibbles, combines them into a single word with the first byte's nibble as the most significant, stores the word through a pointer at offset 12 of a6, advances that pointer by 2, decrements d7, and branches back to a loop entry point.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_scroll_layer_parameters`: Reads a 16-bit value at offset 0 of a structure, adds 15, shifts right by 4 then left by 1 to compute a tile width in pixels, and stores it along with a rounded-up variant on the stack.
- `update_scroll_and_render_tiles_2`: Updates a scroll offset by clamping it against a 16-bit value from a structure at offset 12 of the frame, copies up to 17 longword tile pointers into a local buffer (zero-filling unused slots), then iterates over each slot calling two sub-routines to render tiles across the visible area, advancing scroll positions and handling early exits on boundary conditions.
- `update_scroll_and_render_tiles`: Updates a scroll offset by clamping it against a 16-bit value from a structure at offset 12 of the frame, copies up to 17 longword tile pointers from that structure into a local array zeroing unused slots, then iterates over rows and columns rendering tiles via two sub-calls while advancing horizontal and vertical scroll positions.
- `frag_cmpi_bge_move_asl_clr_addq_bra`: Short code fragment that compares d6 with 17, then branches if the comparison was greater or equal, then copies d6 to d0, then copies d6 to d1, then shifts d1 left by 2, then clears an indexed entry from a6, then adds 1 to d6, then jumps to another point in the code.
- `store_bitmap_row_offset`: Reads a byte at offset 9 of the structure pointed to by offset 20 of a6 and decrements it.
- `render_bitmap_rows_with_clipping`: Iterates over rows of a bitmap region, advancing source and destination pointers by a signed row offset stored at frame offset minus 8.
- `render_bitmap_region_with_clipping`: Iterates over rows of a bitmap region defined by parameters on the stack, clipping each row against the destination boundaries.
- `copy_block_advance_pointers`: Reads a 16-bit width from offset -8 of the frame in a6, sign-extends it, and pushes three arguments onto the stack: the width, a source pointer loaded through a pointer at offset -48 of the frame, and a destination pointer at offset -36.
- `decode_run_length_line_data_2`: Extends two 16-bit values at offsets -32 and -8 of the stack frame to long integers, pushes them along with a pointer from offset -48 and a local buffer address onto the stack, then calls the run-length line decoder routine.
- `frag_addq_bra`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `frag_subq_bra`: Short code fragment that subtracts 1 from d5, then jumps to another point in the code.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `divide_unsigned_integers`: Performs 32-bit unsigned integer division of the value in d0 by the value in d1 using a bit-by-bit long-division algorithm.
- `frag_clr_movem_rts`: Short code fragment that clears d1, then clears d0, then restores saved registers from the stack, then returns.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `copy_block_backward`: Copies a block of memory backwards byte by byte from a source pointer to a destination pointer, using three 32-bit values loaded from the stack frame: a source address, a destination address, and a byte count.
- `frag_move_subq_bne_rts`: Short code fragment that copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `decode_run_length_line_data`: Decodes run-length-encoded line data from a source buffer into a destination buffer, processing one byte at a time: a non-negative count byte causes that many literal bytes to be copied, while a negative count byte causes the next single byte to be repeated that many times.
- `copy_bytes_with_run_lengths`: Reads a run-length byte from the source buffer in a5, decrements a remaining-lines counter at offset -20 of the structure in a6 and a line-count register d5, then copies that many bytes from a5 to a4 in a loop.
- `frag_clr_movea_move_movem_unlk_rts`: Short code fragment that clears the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then copies a5 to the memory at a0, then copies the memory at an offset from a6 to a0, then copies a4 to the memory at a0, then copies the memory at an offset from a6 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:NOMEM

- `idle_wait_and_reply`: Finds the current task, waits on its message port if the flag at offset 2 of its structure is zero, takes a message, then repeatedly queries free memory and allocates blocks of that size until allocation fails.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:copy

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found at a field offset within each node.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_moveq_move_bra_2`: Short code fragment that loads 1 into d1, then copies d1 to the memory at an offset from a1, then copies the memory at an offset from a4 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_move_add_lsl_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a4 to d1, then adds the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then jumps to the address in a6.
- `check_counter_and_store_index`: Increments a long at offset 4 of the structure in a1, compares it with the value at offset 8, and branches forward if greater or equal.
- `toggle_bit_and_set_sentinel`: Toggles bit 3 of a byte at offset 8224 from a2, decrements a pointer in a0 and reads the long there into d0.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a4, then copies the memory at an offset from a4 to d1, then shifts d1 left by 2, then adds the memory at an offset from a4 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a4, then jumps to the address in a6.
- `toggle_bit_and_dispatch_handler`: Toggles bit 3 of a byte at offset 25976 from a6, loads constants into d2 and d1, then compares the value at offset -176 from a4 with 39.
- `toggle_bit_and_dispatch_command`: Toggles bit 3 of a byte at offset 105 from a0 using bchg with d3 as the bit index, then branches conditionally.
- `frag_moveq_move_bra_3`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a4, then copies the memory at a1 to d1, then jumps to another point in the code.
- `frag_moveq_lea_jsr_move_bra`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to another point in the code.
- `call_handler_and_conditionally_reset`: Reads a long from the address in a1 into d1, adjusts a4 by adding 148, calls through a5 with d0 set to 20, then restores d1 back to the address in a1.
- `dispatch_command_code_values`: Reads a 32-bit command code from offset 4 of the structure in a1 and compares it against constants -1, 35, 40, 41, and 124, branching to different handler paths for each match.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `process_resource_copy_operations`: Clears the long at offset 4 of the structure in a1, calls through the function pointer in a5 with command code 20 and a4 adjusted by -148, then stores the returned value at offset 8.
- `store_byte_scaled_index_call_handler`: Reads a long from offset -364 of the structure in a4, shifts it left by 2, adds the value at the address pointed to by a1, then reads a byte from offset -356 of the same structure into d2 and stores that byte at the computed indexed address.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a4 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `indirect_jump_stub_2`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `loop_swap_bytes_via_index_table`: Loops by computing an index from a global value at offset -504 from a4 shifted left by 2 plus the pointer in a1.
- `frag_nop_bchg_bgt_move_tst_bne_bra`: Short code fragment that pauses for one no-operation step, then flips bit d3 of the memory at an offset from a2, then branches if the comparison was greater, then copies the memory just below a0 (moving a0 down) to d0, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to another point in the code.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `read_bytes_until_zero_then_jump`: Loops by computing an index as a global long at offset -560 from a4 shifted left by 2 plus the value stored at the pointer in a1, reads a zero-extended byte from a0 plus that index into d2, and stores it back as a longword at a1; repeats while the byte is nonzero.
- `allocate_or_prepend_list_entry`: Calls an allocator with size 16 to create a new entry and stores the result at offset 4 of the structure in a1.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `insert_entry_and_check_key`: Calls an allocator with size 20, stores the returned pointer into a table indexed by the value at offset 4 of the structure in a1, then checks whether that table slot was previously zero to set a flag at offset 8 of the structure (all-ones if it was zero, otherwise zero).
- `allocate_object_sub_structures_3`: Allocates three sub-structures of 24 bytes each via an allocator function pointer, storing returned pointers at offsets 12, 16, and 20 of the object in a1, then clears fields at offsets 24, 28, 440, 444, 452, and 456, stores a computed longword at offset 32, and sets offset 448 to negative one.
- `allocate_object_sub_structures_2_2`: Allocates three sub-structures of 472 bytes each via an allocator function pointer in a5, using source data from offsets in a1 and base pointers from a global table at a2.
- `allocate_object_sub_structures_2`: Allocates three sub-structures of 472 bytes each via an allocator function pointer in a5, using source data from offsets in a1 and base pointers derived from a2.
- `allocate_object_sub_structures`: Allocates three sub-structures of 472 bytes each via an allocator function pointer in a5, using source data from offsets in a1 and base pointers from a2.
- `frag_moveq_move_movea_jsr_tst_beq_bra`: Short code fragment that loads 1 into d1, then copies 472 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was zero, then loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `allocate_object_substructures`: Reads a count from offset 32 of the structure in a1, multiplies it by 4, and allocates that many bytes via the allocator at offset 172 of the table in a2, storing the resulting pointer at offset 28.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `initialize_object_from_templates`: Calls multiple allocator routines with size 472 (decimal 1d8) and various source values from offsets 12, 24, 8, 16, and 20 of the structure in a1 to populate sub-object pointers.
- `frag_lea_move_lsr_movea_jsr_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a3, then copies a3 to d1, then shifts d1 right by 2, then copies d1 to d2, then copies the memory at an offset from a1 to d1, then copies 472 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `update_collision_mask_flags`: If the long at offset 440 of the structure in a1 is nonzero, calls an allocator with size 472 (decimal 1d8) using an address derived from offset 832 of a4.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:LOADER

- `load_and_launch_game`: Saves the stack pointer and ExecBase, finds the current task, and if it has no memory entry waits on its message port and retrieves a message.
- `frag_tst_beq_jsr_movea_moveq_rts_2`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls another routine, then copies a fixed memory address to a1, then calls another routine, then loads 0 into d0, then copies a fixed memory address to a7, then returns.
- `combines_bitplane_rows_into_buffer`: Loops over a block of 16-bit words starting at a fixed source address, ORs five source rows together and inverts the result into one destination row, and copies the source rows to five further destination rows at fixed offsets.
- `call_super_state`: Wrapper that calls the exec library function SuperState and returns its result to the caller.
- `call_user_state`: Wrapper that calls the exec library function UserState and returns its result to the caller.
- `frag_movea_lea_moveq_jsr_move_beq_rts`: Short code fragment that copies a fixed memory address to a6, then loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `lock_device_and_examine_directory`: Calls another routine with a string pointer in d0, then loads the DOS base from a global variable.
- `lists_directory_entries_until_done`: Repeatedly calls the DOS directory-scan call on a directory handle, and for each entry found calls two other routines; when the scan returns zero it reads the DOS error code, then closes the handle.
- `call_close_library_2`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `frag_move_movea_jsr_tst_rts`: Short code fragment that copies a1 to d1, then copies d0 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `writes_null_terminated_string`: Counts the bytes of the null-terminated string at the address in d0 by scanning forward one byte at a time, then passes the string and that count to the DOS write call on the standard output handle.
- `frag_move_bsr`: Short code fragment that copies 10 to d0, then calls another routine, then copies 13 to d0.
- `frag_movem_move_lea_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies d0 to the memory at a1, then copies a1 to d2, then copies 1 to d3, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_move_movea_jsr_tst_rts_2`: Short code fragment that copies a fixed memory address to d1, then copies 500 to d2, then copies a fixed memory address to a6, then calls another routine, then tests d0, then returns.
- `read_line_into_buffer_loop`: Saves all registers, clears a long at a global buffer address loaded into a2, then loops reading bytes via two subroutine calls.
- `frag_clr_suba_move_movem_rts`: Short code fragment that clears the memory at a2 (advancing a2), then subtracts 1036 from a2, then copies a2 to a fixed memory address, then restores saved registers from the stack, then returns.
- `clear_byte_decrement_pointer`: Compares the pointer in a2 against 1036; if equal, skips ahead.
- `frag_move_lea_movea_jsr_clr_rts`: Short code fragment that copies 1 to d3, then copies a fixed memory address to d1, then loads the address of a fixed memory address into a1, then copies a1 to d2, then copies a fixed memory address to a6, then calls another routine, then clears d0, then copies a fixed memory address to d0, then returns.
- `frag_move_bsr_beq_rts`: Short code fragment that copies 1006 to d2, then calls another routine, then branches if the last result was zero, then copies an address to d2, then copies an address to d3, then calls another routine (2 times in a row), then returns.
- `load_resource_blocks_sequentially`: Sequentially loads twenty resource blocks by passing each block's destination memory address and size to a loading helper, then closing the file via another helper after each load.
- `call_open_3`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_4`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_5`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_6`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_7`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_8`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_9`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_10`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_11`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_12`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_13`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_14`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_15`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_16`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_17`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_18`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_19`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_20`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_21`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_open_22`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close_3`: Wrapper that calls the dos library function Close and returns its result to the caller.
- `call_write_2`: Wrapper that calls the dos library function Write and returns its result to the caller.
- `call_read_3`: Wrapper that calls the dos library function Read and returns its result to the caller.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:Wait

- `find_max_and_prepare_buffer_3`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found via field at offset 4 of each node.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `parse_time_string_fragment`: Parses a time string from a table entry indexed by a fragment index stored in the structure passed via a1, converting digit characters into numeric fields at offsets 216 through 232 of that structure.
- `parse_digit_string_loop`: Reads a byte from a table indexed by a value stored at offset 220 of the structure in a1, stores it at offset 224, then loops incrementing an index at offset 228 while it does not exceed that limit.
- `frag_move_lsl_tst_beq_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was zero, then copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `compute_scroll_timing_values`: Reads a 32-bit value from offset 216 of the structure in a1, shifts it right by one bit, and passes it with constant 30 to a routine via function pointer at offset 18 of a5.
- `parse_time_fragment_display`: Reads a row pointer from a table indexed by a fragment index, clears two fields at offsets 224 and 228 of the structure in a1, then calls a display routine with command 244.
- `validate_digit_pair_advance_cursor`: Reads two consecutive bytes from a display buffer indexed by a row counter and column offset stored in a structure, checks whether both are ASCII digits (between 48 and 57), and if so calls a subroutine via a function pointer with argument 3 and advances the column offset by one; otherwise it falls through to further processing that parses additional digit pairs from the buffer into fields of the structure.
- `compute_fragment_scroll_position`: Reads ASCII digit bytes from a table indexed by a fragment index in the structure at a1, subtracting 48 to convert them to numeric values, and stores the resulting horizontal and vertical positions at offsets 224 and 228; if either position exceeds its threshold (24 or 60), it issues a resource operation via the function pointer in a5.
- `render_character_cells_loop`: Stores 60 at offset 228 and 1 at offset 232 of the structure in a1, then loops while the counter at offset 232 does not exceed 60.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `indirect_jump_stub_3`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `initialize_game_state`: Sets up the stack pointer, clears chip memory regions starting at 61440 and a fixed address, configures interrupt handling by writing to the custom chip's interrupt enable register, installs an interrupt handler vector, and initializes various game state variables including timers and configuration flags before entering the main processing loop.
- `handle_interrupt_and_copy_chip_memory`: Increments a global frame counter, then checks bit 4 of the interrupt-request register; when set it decrements three separate countdown timers in sequence, writing values 1, 2, and 4 to DMACON as each reaches zero.
- `initialize_scene_and_load_tiles`: Clears numerous global state variables, copies four words between two adjacent tables, selects one of four tile-data source addresses based on a scene index stored in a global variable, then calls a sequence of subroutines to load tile graphics, compute a tile offset by shifting the scene index left by 4 bits and adding two coordinate globals, update sprites, check collisions, and render.
- `copy_tile_data_planes`: Copies word-sized tile data from a fixed source address to a destination starting at chip RAM address c124, using nested loops: an outer loop of 3 iterations advances the destination by 2 bytes each time, and an inner loop of 10 iterations copies five words per iteration at offsets 0, 2560, 5120, 7680, and 10240 from the source, advancing the destination by 80 bytes.
- `loop_call_copy_routine`: Saves all registers, loads two fixed source addresses into a5 and a6, reads a global variable into d7, then sets up a loop of 8 iterations.
- `frag_move_lea_dbra_rts`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `frag_move_lea_dbra_rts_2`: Short code fragment that copies 7 to d0, then copies the memory at an offset from a0 to the memory at an offset from a1 (4 times in a row), then copies the memory at a0 (advancing a0) to the memory at a1, then loads the address of the memory at an offset from a0 into a0, then loads the address of the memory at an offset from a1 into a1, then loops back while counting down d0, then returns.
- `check_collision`: Processes tile data entries to determine collision conditions between game objects and coordinates, updating object states and calling handlers based on comparison results.
- `dispatch_scene_state_machine`: Computes a tile source address by shifting a global word left by 4, adding two other globals, and stores it along with a second derived value into two consecutive global words before calling two subroutines.
- `search_table_and_update_counter`: Iterates through a word table starting at a fixed address, comparing each entry against a global value at a fixed address until it finds a match or hits a -1 sentinel.
- `validate_entry_against_global`: Iterates through a word table starting at address a fixed address, comparing each entry against the global value at a fixed address until it finds a match or encounters a -1 sentinel.
- `check_flag_and_increment_counter`: Reads a global flag at a fixed address and exits early if it is nonzero or has bits in the upper byte set.
- `check_flag_and_decrement_counter`: Reads a global flag at a fixed address and exits early if it is nonzero or has bits in the upper byte set.
- `check_fragment_screen_bounds`: Scans up to 128 entries of 64-byte records starting at address a fixed address, skipping entries whose first word or word at offset 14 equals -1.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_movea_move_cmpi_beq_lea_dbra_rts`: Short code fragment that copies an address to a0, then copies 15 to d7, then compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `update_sprite_animation_frames_3`: Iterates through an array of 128 sprite structures starting at memory address a fixed address, decrementing a delay counter at offset 12 for each active entry.
- `advance_sprite_animation_frames`: Increments a 16-bit frame counter at offset 10 of the sprite structure in a0, then branches on an animation type value to select different frame-count thresholds (4, 9, 7, etc.), calling initialize_tile_entry_slots when the count reaches the limit and resetting the counter.
- `initialize_tile_entry_slots`: Sets the word at offset 0 of the structure in a0 to -1, then loops up to 5 times over sub-entries starting 16 bytes into a0.
- `find_free_slot_and_init`: Calls another routine and returns immediately if the result masked with three is nonzero; otherwise reads a global index, computes an offset into a table of twelve 32-byte entries, and scans for the first entry whose first word equals minus one.
- `spawn_object_in_free_slot`: Checks if a global counter at a fixed address is nonzero; if zero it returns immediately.
- `dispatches_scene_state_update`: Calls a routine that saves all registers, loads two fixed source addresses into a5 and a6, reads a global variable into d7, and sets up an 8-iteration loop.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_counter_advance_sprite`: Loops over a sprite or object structure pointed to by a0: ORs a control byte through another pointer with 252, writes a long-word value into the start of the structure, reads and masks a 16-bit word at offset 6 storing it back masked to 2 bits, then stores that masked value plus 144 as a 16-bit word at offset 8.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_cycle_state`: Updates a sprite structure in a0 by setting a word at offset 10 to 2, incrementing a counter at offset 6 modulo 4, storing the result plus 144 into offset 6, and decrementing a countdown at offset 22.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `decrement_counter_advance_sprite`: Loops over a sprite or object structure pointed to by a0: ORs a control byte through another pointer with 252, writes a long-word value into the start of the structure, reads and masks a 16-bit word at offset 6 storing it back masked to 2 bits, then stores that masked value plus 144 as a 16-bit word at offset 8.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `update_sprite_animation_frames_2`: Increments a counter at offset 12 of the sprite structure in a0 modulo 4, stores it at offset 6 plus 144, decrements a countdown at offset 22, and when that reaches zero calls two sub-routines to reload animation parameters.
- `frag_move_and_asl_add_movea_rts`: Short code fragment that copies d0 to the stack, then masks d0 with 15, then shifts d0 left by 2, then adds an address to d0, then copies d0 to a2, then adds the memory at a2 (advancing a2) to d2, then adds the memory at a2 to d3, then copies the top of the stack to d0, then returns.
- `initialize_render_buffer_tiles`: Clears 16 bytes of memory at chip address an address, then calls a sub-routine to advance an index.
- `decrement_digit_string_counter`: Saves all registers, then repeatedly decrements a digit string at a fixed address starting from the least significant byte.
- `frag_dbra_jsr_movem_rts`: Short code fragment that loops back while counting down d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_jsr_cmpa_bne_rts`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copy_tile_data_to_planes`: Reads a byte from a0, computes a source offset by shifting right 2 and multiplying by 160, then adjusts it based on bits 1 and 0 of the input byte.
- `copy_bytes_replacing_spaces_with`: Stores 2 into a global variable, calls another routine, writes 1 to DMACON, then calls yet another routine.
- `compare_and_sort_seven_byte_records`: Copies seven bytes from a source table into a destination buffer, replacing space characters with semicolons.
- `copy_bytes_and_rewind_pointers`: Loads two absolute addresses into a2 and a3, then compares a2 with the pointer in a1; if equal it branches out of the routine.
- `initialize_and_animate_sprite`: Copies 8 bytes from a source table into a sprite buffer at offset 12, fills 8 bytes with a blank character, calls a helper routine, then enters a loop that increments a frame counter and toggles the first byte between two values based on bit flags in a global word.
- `frag_btst_beq_move_cmp_bne_bra`: Short code fragment that tests bit 2 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 64, then branches if the last result was not zero, then copies 59 to the memory at a6, then jumps to another point in the code.
- `frag_sub_move_bra`: Short code fragment that subtracts 1 from d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_btst_beq_move_cmp_bne_bra_2`: Short code fragment that tests bit 3 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 59, then branches if the last result was not zero, then copies 64 to the memory at a6, then jumps to another point in the code.
- `frag_add_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_movea_move_dbra_jsr_rts`: Short code fragment that copies an address to a6, then copies 7 to d0, then copies the memory at a6 (advancing a6) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine (4 times in a row), then returns.
- `initialize_tile_data`: Clears a global variable, checks if it's zero, and if not, calls another routine with specific parameters before entering a loop that processes data elements.
- `iterate_tile_data_until_terminator`: Clears d2, saves registers, masks d0 to 8 bits, multiplies d1 by 640, adds the result to d0 plus an address to form a destination address in a3, then calls a sub-routine to copy tile data.
- `copy_tile_data_wide_planes`: Reads a byte from a0, masks it with 63, shifts right 2, multiplies by 160 to compute a source offset, then adjusts based on bits 1 and 0.
- `frag_move_dbra_rts_3`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `compare_value_update_pointer`: Reads a word from a global variable, shifts it right by 4 bits, adds another global word to form an expected value.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to a1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `copy_tile_data`: Copies tile data from a source table to a destination buffer using multiple indexed offsets and performs a loop of 16 iterations for each of two rows.
- `copy_bitplane_data_to_display_list_2`: Calls another routine, then loads a data-table pointer into a0 and a base address into a1, clears counter d7, and checks whether the word at offset 0 of the table equals 6553; if not equal it branches forward.
- `copy_bitplane_data_to_display_list`: Reads a pointer from offset 24 of the structure in a0 and stores it at offset 28, then sets up five address registers spaced 16384 bytes apart.
- `iterate_bitplane_entries_with_terminator`: Loads a pointer to a data table in a0 and a base address in a1, clears a counter d7, checks if the word at offset 0 of the table equals 65535 as a terminator, and if not advances both pointers by 32 and 704 bytes respectively, incrementing the counter and looping until it reaches 16.
- `blend_bitplane_data_with_mask`: Reads a pointer from offset 24 of the structure in a0 and sets up five destination address registers spaced 16384 bytes apart.
- `iterate_bitplane_entries_skip_terminated`: Loads a pointer to a data table in a0 and a base address in a1, clears a counter d7, checks if the word at offset 0 of the table equals 65535 as a terminator, and if not advances both pointers by 32 and 704 bytes respectively, incrementing the counter and looping until it reaches 16.
- `write_bitplane_data_to_display_list`: Checks if the word at offset 28 of a0 equals 65535 and skips if so; otherwise checks if the word at offset 0 equals 255, sets it to 65535, then reads the pointer at offset 28 and sets up five destination addresses spaced 16384 bytes apart.
- `check_sentinel_and_advance_pointers`: Loads two base addresses into a0 and a1, clears d7 as a loop counter, then compares the word at offset 0 of the structure in a0 against 65535; if not equal it branches out to another routine.
- `frag_move_bra_5`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies 255 to the memory at a0, then jumps to another point in the code.
- `compute_position_and_copy_tile_planes`: Computes a screen position by combining two global scroll variables shifted left by 4 with coordinate fields at offsets 2 and 4 of the structure in a0, bounds-checks the result, then stores the computed address at offset 24.
- `calculate_direction_and_index`: Compares d1 against a threshold in d3 and d0 against a threshold in d2, setting direction bits 2 and 1 in d4 accordingly while computing absolute differences.
- `frag_movem_clr_cmp_ble_or_sub_bra`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `calculate_direction_with_mask_index`: Computes an absolute difference from d2 minus d0, multiplies d4 by 10 to index into a table at a fixed address.
- `adjust_index_via_shifted_comparisons`: Compares d1 shifted right by 1 against d0, incrementing d4 by 2 when less; then compares d1 shifted left by 1 against d0, adding another 2 if still less; finally compares d0 shifted right by 1 against d1, adding a last 2 if greater.
- `iterate_and_reset_flags`: Loops up to 64 times through a table at an absolute address, advancing the pointer by 16 bytes each iteration.
- `compute_scroll_and_scan_entity_table`: Reads a word from one global variable, shifts it left by 4 bits, adds a second global value, then shifts the sum right by 4 and stores the result into a third global variable.
- `validate_scroll_offset_and_terminate`: Reads a word from offset 2 of the structure in a0, shifts it right by 4 bits, subtracts a global scroll value, and if the result is negative branches away; otherwise it stores -1 at offset 0 of the structure.
- `render_sprite_strip`: Computes a destination address in chip memory from a global scroll offset and a coordinate, then copies sixteen 16-bit words from a source table into the render buffer in a loop of eight iterations with stride 80 bytes.
- `frag_move_jmp`: Short code fragment that copies 16 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_tile_data_to_render_buffer`: Computes a destination address in the render buffer at an address using a global variable shifted right by 4 and a coordinate from offset 4 of a0 multiplied by 80.
- `compute_and_scan_table`: Computes a value by shifting a global variable left by 4 bits, adding another global variable, then shifting right by 4 and storing the result.
- `frag_clr_move_lsr_add_sub_bpl_jmp`: Short code fragment that clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 right by 4, then adds 2 to d0, then subtracts a fixed memory address from d0, then branches if the last result was not negative, then copies 65535 to the memory at an offset from a0, then jumps to another point in the code.
- `validate_and_scan_sprite_table`: Validates a sprite structure at a0 by checking its type, position bounds against a global variable, and a flag at offset 6.
- `merge_sprite_attributes_and_copy_tiles`: Stores coordinate values from two structures into a destination structure, summing fields at offsets 2 and 4.
- `process_tile_data`: Processes tile data by performing bitwise AND operations between source and destination data, then OR operations to combine results, storing the final values back to the destination structure.
- `copy_sprite_attributes`: Copies sprite attribute data from a calculated memory location to specific global variables based on input parameters.
- `initialize_memory_blocks`: Initializes multiple memory blocks with a fixed address values, first clearing 64 blocks of 4 words each, then 128 words starting at address a fixed address, and finally 16 blocks of 8 words each.
- `copy_structure_to_buffer`: Uses d0 as an index into a pointer table, dereferences twice to get a source structure.
- `frag_subq_ori`: Short code fragment that subtracts 2 from the memory at a4 (advancing a4), then merges 130 into d7, then merges 90 into d7, then merges 60 into d7.
- `update_tile_coordinates`: Clears a global flag, computes tile offsets from global coordinates by shifting and adding, then calls a coordinate-processing routine three times with different source-destination pointer pairs.
- `shift_and_combine_coordinates`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `copy_tile_rows_to_buffers`: Computes two source addresses by multiplying d0 by 192 and adding fixed base offsets.
- `adjust_coordinate_value`: Reads a global variable, adds 2 to it, masks with 4094 (clearing the low bit), and stores back.
- `update_sprite_positions`: Saves registers, reads two coordinate offsets from the input structure, then loops up to 6 times processing sprite entries.
- `update_object_data`: Updates object data by copying values from a source buffer to an object structure, handling termination conditions and maintaining proper indexing through a loop.
- `copy_pattern_data`: Copies pattern data from a source location to multiple destination locations using nested loops with specific offsets and counters.
- `frag_cmp_ori`: Short code fragment that compares d0 with d0, then merges 0 into d7 (3 times in a row).
- `copy_tile_data_to_buffer`: Masks d0 to 4 bits, scales it by 4, and uses it to index into a table of pointers at a fixed address to load a source pointer.
- `copy_chip_tile_block_grid`: Copies tile data from a source table at chip memory offset an address into a destination buffer at chip memory offset an address, iterating over 40 columns and 12 rows.
- `frag_move_add_and_cmp_beq_rts`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then returns.
- `advance_frame_counter_and_scroll`: Increments a global word counter at offset 9212 and compares it against 20; when equal, adds 20 to a second global counter at offset 9214 and checks if it reaches 160.
- `draw_two_adjacent_map_columns`: Reads two global word values as coordinates, adds twenty to each to form the first argument pair and calls another routine, then decrements the first coordinate by one and adjusts the second by nineteen to form a second argument pair and calls the same routine again.
- `load_sprite_data`: Uses nested loops (outer up to 11 iterations, inner up to 15) to copy tile data.
- `advance_animation_frame_index`: If a global flag is set, calls the joystick input routine and then advances a frame counter by one modulo 32, reads a word from a table indexed by half that counter (rounded down to even), and stores it into another global variable.
- `read_joystick_input`: Reads joystick input from hardware registers, processes button states using bitwise operations, and stores the result in a global variable.
- `update_coplist_display_pointers`: Reads a global scroll or offset variable, computes five chip memory addresses spaced 4096 bytes apart by adding the masked value to base addresses starting at 128K, and stores them as high and low words into a display structure.
- `frag_move_rts`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `frag_move_dbra_rts_4`: Short code fragment that copies 2 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 8960 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant`: Returns the constant -1 in d0 to the caller without any other effect.
- `frag_move_ori_eori`: Short code fragment that copies d0 to d2, then merges 0 into d0, then exclusive-ors 0 into d0, then merges 0 into d0.

### Evil Dawn (19xx)(Downunder Software)(PD).adf:SPACE (raw code file, load address unknown)

- `initialize_hardware`: Sets up system registers including DMA and interrupt control via DMACON and INTENA, clears multiple memory regions (chip RAM at 61440, fast RAM at a fixed address through a fixed address, and additional chip RAM areas), copies a small table of values, and performs a series of hardware initialization operations by calling several subroutines before continuing with further setup.
- `frag_movea_move_cmp_beq_lea_cmpi_bne_rt`: Short code fragment that copies an address to a0, then copies a fixed memory address to d0, then compares d0 with the memory at a0, then branches if the last result was zero, then loads the address of the memory at an offset from a0 into a0, then compares the memory at a0 with 65535, then branches if the last result was not zero, then copies 255 to d0, then returns.
- `frag_move_addi_and_rts`: Short code fragment that copies 0 to a fixed memory address, then copies 4 to a fixed memory address, then copies 0 to d0, then adds 4 to a fixed memory address, then copies a fixed memory address to d0, then masks d0 with 4080, then copies d0 to a fixed memory address, then returns.
- `search_table_for_value`: Loads a base address into a0, reads a 16-bit value from a global variable into d0, then loops through a table comparing each word entry against that value.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `frag_move_cmp_beq_and_bne_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was zero, then masks d0 with 4080, then branches if the last result was not zero, then returns.
- `frag_move_cmp_ble_jsr_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 208, then branches if the comparison was less or equal, then calls another routine, then returns.
- `frag_add_move_rts`: Short code fragment that adds 1 to d0, then copies d0 to a fixed memory address, then returns.
- `frag_move_cmp_beq_and_bne_rts_2`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the last result was zero, then masks d0 with 4080, then branches if the last result was not zero, then returns.
- `frag_move_cmp_ble_sub_rts`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 64, then branches if the comparison was less or equal, then subtracts 1 from d0, then copies d0 to a fixed memory address, then returns.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `scan_table_for_sentinel_pair`: Loads address 86016 into a0, clears d7, then loops comparing the word at offset 0 of the structure pointed to by a0 against -1; if it matches, it checks the word at offset 14 for -1 as well.
- `check_object_type_dispatch`: Compares the 16-bit word at offset 8 of the structure pointed to by a0 against values 1, 4, 6, and 2 in sequence, branching to different handlers for each match.
- `check_object_screen_bounds`: Checks that a 16-bit object type at offset 10 of the structure pointed to by a0 is between 2 and 6 inclusive, then verifies the object's coordinates at offsets 2 and 4 (minus 8) are within screen bounds stored in two global variables.
- `frag_cmpi_beq_move_lea_dbra_rts`: Short code fragment that compares the memory at a0 with 65535, then branches if the last result was zero, then copies 255 to the memory at a0, then loads the address of the memory at an offset from a0 into a0, then loops back while counting down d7, then returns.
- `frag_movea_clr_cmpi_bne_lea_add_cmp_rts`: Short code fragment that copies 86016 to a0, then clears d7, then compares the memory at a0 with 65535, then branches if the last result was not zero, then loads the address of the memory at an offset from a0 into a0, then adds 1 to d7, then compares d7 with 128, then branches if the last result was not zero, then returns.
- `process_sprite_animation_type`: Checks whether the word at offset 14 of the sprite structure in a0 equals -1, returning if so; otherwise decrements the delay counter at offset 12 and returns while it remains non-negative.
- `advance_sprite_animation_frame_counter`: Checks if the word at offset 10 of the structure in a0 is zero, calls another routine if so, masks the result to 3 bits and branches if nonzero, otherwise increments the counter at offset 10 and resets it to zero when it reaches 19.
- `advance_object_animation_frame`: Reads a 16-bit animation frame index at offset 10 of the object structure in a0, multiplies it by 8 to form a byte offset into a table at absolute address a fixed address, and calls a routine at a fixed address with that computed pointer.
- `advance_sprite_animation_frame`: Sets the animation frame counter at offset 12 of the sprite structure in a0 to 4, increments the word at offset 10 (the animation phase), and if that phase reaches 4 resets it to zero, saves all registers, calls another routine, then computes an index from the phase value multiplied by 8 into a table at a fixed address and calls a lookup routine with the resulting pointer in a1 before jumping to a final handler.
- `advance_animation_frame_counter`: Increments a 16-bit frame counter at offset 10 of the structure pointed to by a0, sets a sub-frame value at offset 12 to 4, and when the counter reaches 6 calls another routine.
- `update_sprite_animation_frames`: Updates sprite animation state by iterating through a table of 128 entries, each 32 bytes apart, decrementing a countdown word at offset 46 in each entry and selecting a new animation sequence when the counter reaches zero.
- `frag_move_clr_asl_movea_adda_jsr_jmp`: Short code fragment that copies 10 to the memory at an offset from a0, then clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 3, then copies an address to a1, then adds d0 to a1, then calls another routine, then jumps to another point in the code.
- `process_sprite_animation_frame`: Checks if the animation frame counter at offset 10 of the structure in a0 is less than 3, then calls a random number generator routine to select a new frame index stored at offset 12 and increments the counter.
- `frag_cmpi_beq_move_addi_bne_jsr_bra`: Short code fragment that compares the memory at an offset from a0 with 3, then branches if the last result was zero, then copies 4 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 9, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_addi_cmpi_bne_jsr_jmp`: Short code fragment that adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 7, then branches if the last result was not zero, then calls another routine, then jumps to another point in the code.
- `frag_move_clr_asl_movea_adda_jsr_jmp_2`: Short code fragment that copies 3 to the memory at an offset from a0, then clears d0, then copies the memory at an offset from a0 to d0, then shifts d0 left by 3, then copies an address to a1, then adds d0 to a1, then calls another routine, then jumps to another point in the code.
- `initialize_tile_entry`: Sets the word at a0 to -1, then loops up to 5 times over entries spaced 8 bytes apart starting at offset 16 of a0.
- `frag_jsr_and_beq_rts`: Short code fragment that calls another routine, then masks d0 with 3, then branches if the last result was zero, then returns.
- `scan_entity_table_for_free_slot`: Clears a global word at offset a fixed address, then computes a pointer into an entity table by reading another global, shifting left by 5 bits, and adding a base address.
- `copy_and_initialize_entity`: Copies words from offsets 2 and 4 of the source structure in a0 into the destination in a1, sets offset 6 to 152 and clears offset 10.
- `frag_tst_bne_rts`: Short code fragment that tests a fixed memory address, then branches if the last result was not zero, then returns.
- `compute_value_and_scan_table`: Calls another routine to get a value, masks it with 31, adds 16, and stores the result in a global word.
- `initialize_entity_from_globals`: Computes a position by reading two global variables, multiplying one by 16, adding the other plus 304, and stores the result at offset 2 of the structure in a0.
- `scan_table_entries_for_value`: Loops up to 256 times starting at a fixed global table address, reading a count from a global word variable minus one as the iteration limit.
- `check_object_screen_bounds_2`: Reads two global coordinate values into d0 and d1, then compares them against the object's position at offsets 2 and 4 of the structure in a0 (expanded by -8/+0 for one corner and +16/+40 for the other) to test whether the object is within screen bounds.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_move_jmp_3`: Short code fragment that copies 2 to the memory at a0, then copies 148 to the memory at an offset from a0, then jumps to another point in the code.
- `frag_cmpi_beq_bra`: Short code fragment that compares the memory at a0 with 1, then branches if the last result was zero, then compares the memory at a0 with 2, then branches if the last result was zero, then compares the memory at a0 with 3, then branches if the last result was zero, then jumps to another point in the code.
- `frag_subi_bpl_move_addi_cmpi_bne_bra`: Short code fragment that subtracts 1 from the memory at an offset from a0, then branches if the last result was not negative, then copies 4 to the memory at an offset from a0, then adds 1 to the memory at an offset from a0, then compares the memory at an offset from a0 with 152, then branches if the last result was not zero, then copies 255 to the memory at a0, then jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `decrement_tick_and_advance_frame`: Decrements a 16-bit tick counter at offset 12 of the structure in a0; when it reaches zero, saves two coordinate words from offsets 2 and 4, calls another routine with the value at offset 10 as argument, restores those coordinates, resets the tick counter to zero, then increments a frame index at offset 6.
- `frag_move_bra_9`: Short code fragment that copies 152 to the memory at an offset from a0, then jumps to another point in the code.
- `update_entity_timers_and_position`: Decrements a word timer at offset 20 of the structure in a0, and when it expires resets it to 2, cycles a direction index at offset 12 modulo 4 into offset 6, re-randomizes a counter at offset 22 via a random-number call, fetches a new speed from a global variable through a helper, and moves the entity by calling a position-update routine with offsets 2 and 4.
- `decrement_digit_string_in_place`: Starts at a global address and repeatedly reads a byte, replacing spaces with '0', then increments the byte in place.
- `frag_dbra_jsr_movem_rts_2`: Short code fragment that loops back while counting down d0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_movea_jsr_cmpa_bne_rts_2`: Short code fragment that copies an address to a0, then copies 49617 to a3, then calls another routine, then compares a0 with an address, then branches if the last result was not zero, then returns.
- `copy_tile_data_to_bitplane`: Reads a byte from the address in a0 and uses it (substituting 58 if the value is 32) to compute a source offset by shifting right 2 bits, multiplying by 160, then conditionally adding 1 or 16 based on bits 1 and 0 of the same byte.
- `initialize_and_compare_rows`: Writes 34 to a global variable, calls another routine, sets bit 0 of the DMA control register at offset 150 in chip memory, and calls a second routine.
- `compare_and_sort_character_rows`: Compares 7 rows of 6 characters each between two buffers at offsets 12 and 0 respectively, using semicolon as a wildcard that matches any character, then copies matching source bytes into the destination row.
- `copy_bytes_between_buffers`: Loads two absolute addresses into a2 and a3, then compares a2 against a1.
- `render_character_from_tiles`: Copies 8 bytes from a0 into the destination at offset 12 of a1, then fills 8 bytes at the start of a1 with '@'. It calls an external routine, writes 'A' followed by seven '@' characters to a global buffer, resets a global counter to 0, and enters a loop that calls two more routines to copy tile data.
- `frag_btst_beq_move_cmp_bne_bra_3`: Short code fragment that tests bit 2 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 64, then branches if the last result was not zero, then copies 59 to the memory at a6, then jumps to another point in the code.
- `frag_sub_move_bra_2`: Short code fragment that subtracts 1 from d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_btst_beq_move_cmp_bne_bra_4`: Short code fragment that tests bit 3 of d7, then branches if the last result was zero, then copies the memory at a6 to d0, then compares d0 with 59, then branches if the last result was not zero, then copies 64 to the memory at a6, then jumps to another point in the code.
- `frag_add_move_bra_2`: Short code fragment that adds 1 to d0, then copies d0 to the memory at a6, then jumps to another point in the code.
- `frag_movea_move_dbra_jsr_rts_2`: Short code fragment that copies an address to a6, then copies 7 to d0, then copies the memory at a6 (advancing a6) to the memory at a1 (advancing a1), then loops back while counting down d0, then calls another routine (4 times in a row), then returns.
- `initialize_tile_data_2`: Clears a global variable, checks if it's zero, and if not, calls another routine with specific parameters before entering a loop that processes data elements.
- `iterate_tile_data`: Reads bytes from a buffer pointed to by a0, computing a destination address from d0 and d1 scaled by 640 plus an offset of an address, then calls another routine with that address.
- `copy_render_data_v2`: Computes a source offset from a byte in a0 by masking bits 6-2, shifting right by 2, multiplying by 160, and conditionally adding 1 or 16 based on bits 1 and 0.
- `frag_move_dbra_rts_5`: Short code fragment that copies 65535 to d0, then loops back while counting down d0, then returns.
- `frag_move_sub_bne_rts_2`: Short code fragment that copies an address to d0, then subtracts 1 from d0, then branches if the last result was not zero, then returns.
- `check_and_update_global_pointer`: Reads two global variables, combines them with a shift and add to form an index in d0.
- `frag_lea_bra_2`: Short code fragment that loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_movea_bra_2`: Short code fragment that copies the memory at a0 (advancing a0) to d1, then copies the memory at a0 (advancing a0) to a1, then copies d1 to the memory at a1, then jumps to another point in the code.
- `copy_tile_data_two_rows`: Copies tile data from a source table at chip memory offset an address into a destination buffer at chip memory offset 48640, iterating over 20 columns and 2 rows.
- `validate_and_copy_bitplane_entries`: Calls another routine via an absolute jump-table address, then loads a fixed source address into a0 and a destination base into a1 and clears d7 as a counter.
- `copy_bitplane_rows_to_work_buffer`: Saves a1 on the stack, reads a base address from offset 24 of the structure in a0 and stores it at offset 28.
- `iterate_and_check_bitplane_pointers`: Loads a fixed source address into a0 and a destination base into a1, clears d7 as an index, then loops up to 16 times checking whether the word at (a0) equals negative one; if it does not, it branches away.
- `apply_mask_to_bitplane_data`: Saves a1 on the stack, reads a base address from offset 24 of the structure in a0 and creates five bitplane pointers spaced 16384 apart.
- `check_bitplane_buffer_sentinel`: Loads a structure pointer into a0 and checks whether its first word equals negative one; if not, branches elsewhere.
- `restore_bitplane_data_from_buffer`: Checks if offset 28 of the structure in a0 equals negative one and exits early if so.
- `iterate_entity_table_entries`: Loads an entity table base address into a0 and a work buffer address into a1, then clears a counter.
- `frag_move_bra_7`: Short code fragment that copies 65535 to the memory at a0, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies 255 to the memory at a0, then jumps to another point in the code.
- `compute_scroll_and_shift_display`: Computes a horizontal scroll offset from two global variables and the structure in a0, bounds-checks it against 16 and 320, then derives a vertical offset using another global and the word at offset 4 of a0 scaled by 80.
- `frag_movem_clr_cmp_ble_or_sub_bra_2`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra_2`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_table_index_from_bounds`: Subtracts d0 from d2 to get a difference, stores it in d2 and copies it to d0 as the upper bound.
- `frag_movem_clr_cmp_ble_or_sub_bra_3`: Short code fragment that saves registers on the stack, then clears d4, then compares d1 with d3, then branches if the comparison was less or equal, then merges 2 into d4, then subtracts d3 from d1, then jumps to another point in the code.
- `frag_sub_move_cmp_ble_or_bra_3`: Short code fragment that subtracts d1 from d3, then copies d3 to d1, then compares d0 with d2, then branches if the comparison was less or equal, then merges 1 into d4, then subtracts d2 from d0, then jumps to another point in the code.
- `compute_tile_offset_with_masking`: Subtracts d0 from d2 to get a difference value, indexes into a table at absolute address an address using the difference multiplied by 10.
- `select_table_word_by_shifts`: Compares d1 shifted right by one against d0, adding two to d4 when d0 is greater; then compares d1 shifted left by one against d0, adding another two if still less; finally compares d0 shifted right by one against the doubled d1 value, adding a last two if d0 is greater.
- `increment_and_reset_counters`: Starts at a global table address and loops up to 64 times over entries spaced 16 bytes apart.
- `iterate_sprite_tile_entries`: Computes a scroll-adjusted tile value by reading a global word, shifting it left by 4, adding another global word, then shifting right by 4 and storing the result into a global variable.
- `compute_sprite_tile_chip_address`: Reads the word at offset 2 of the structure in a0, shifts it right by 4, subtracts a global scroll value, and branches away if the result is non-negative.
- `render_sprite_tile_block`: For an entity whose type field at offset 10 equals 2, computes a chip-RAM destination address from a global scroll value and the entity's position fields, then copies 80-byte rows of tile data from a source buffer indexed by a global base into that destination using a loop of 16 iterations.
- `frag_move_jmp_2`: Short code fragment that copies 16 to the memory at an offset from a0, then jumps to another point in the code.
- `copy_sprite_tiles_to_chip_memory`: Computes a destination address in chip RAM from a global variable and a parameter, then computes a source address from another global.
- `compute_scroll_offset_and_scan_entities`: Reads a global word, shifts it left by 4, adds another global word, then shifts the result right by 4 and stores it into a third global variable as a computed scroll offset.
- `check_scroll_and_clear_entity`: Reads the word at offset 2 of the structure in a0, shifts it right by 4, adds decimal 2, then subtracts a global scroll value stored at a fixed address.
- `search_entity_table_for_match`: Checks that d0 is less than 28, zeroes the word at offset 14 of the structure in a0, then reads the type field at (a1) from offset 16 of a0 and exits if it equals negative one.
- `copy_and_transform_block`: Copies fields from a source structure pointed to by a1 into a destination structure at a2, computing offset positions by adding values from both structures.
- `process_tile_data_2`: Processes tile data by performing bitwise AND operations between source and destination data, then OR operations to combine results, storing the final values back to the destination structure.
- `copy_sprite_attributes_2`: Copies sprite attribute data from a calculated memory location to specific global variables based on input parameters.
- `initialize_memory_blocks_2`: Initializes multiple memory blocks with a fixed address values, first clearing 64 blocks of 4 words each, then 128 words starting at address a fixed address, and finally 16 blocks of 8 words each.
- `shift_and_combine_coordinates_2`: Shifts the value in d0 right by one bit, combines it with values from d1 through bit operations, and returns a 32-bit result in d2.
- `copy_tile_rows_to_buffers_2`: Multiplies d0 by 192 and adds base offsets to form two source addresses (at an address and an address).
- `adjust_coordinate_value_2`: Reads a global variable at address an address, adds 2 to its low word, masks the result with 65534 (clearing bit 0), and stores it back.
- `update_sprite_positions_from_offsets`: Loops up to 6 times over entries in a table pointed to by a0, reading x and y offsets from a1 and adding them to the coordinates stored at offsets 2 and 4 of each 16-byte entry in a global array.
- `update_object_data_2`: Updates object data by copying values from a source buffer to an object structure, handling termination conditions and maintaining proper indexing through a loop.
- `copy_pattern_data_2`: Copies pattern data from a source location to multiple destination locations using nested loops with specific offsets and counters.
- `copy_chip_tile_block_grid_alt`: Copies tile data from a source table at chip memory offset an address into a destination buffer at chip memory offset an address, iterating over 40 columns and 12 rows.
- `frag_move_add_and_cmp_beq_rts_2`: Short code fragment that copies a fixed memory address to d0, then adds 1 to d0, then copies d0 to a fixed memory address, then masks d0 with 15, then compares d0 with 0, then branches if the last result was zero, then returns.
- `advance_scroll_counter_and_wrap`: Increments a global word counter at one address and checks if it reaches 20.
- `draw_two_adjacent_map_columns_2`: Reads two global word values as coordinates, adds twenty to each to form the first argument pair and calls another routine, then decrements the first coordinate by one and adjusts the second by nineteen to form a second argument pair and calls the same routine again.
- `load_sprite_data_from_source_table`: Takes two parameters in d0 and d1 as indices, computes source and destination addresses by doubling each index and adding base addresses.
- `frag_tst_beq_jsr_clr_jmp`: Short code fragment that tests a fixed memory address, then branches if the last result was zero, then calls advance_wrapped_counter_and_load, then tests a fixed memory address, then branches if the last result was zero, then clears a fixed memory address, then jumps to another point in the code.
- `advance_wrapped_counter_and_load`: Increments a global word counter, masks it with 31 to keep only the low 5 bits, stores it back, clears bit 0 of the masked value by shifting right then left, adds the result as a byte offset to a base address, reads a 16-bit word from that location, and stores it into another global variable.
- `read_joystick_input_2`: Reads joystick input from hardware registers, processes button states using bitwise operations, and stores the result in a global variable.
- `update_color_palette`: Calculates color values based on input data, writes these values to multiple color registers, and updates a palette table with 32 color entries.
- `initialize_display_registers`: Waits for a specific interrupt signal, configures display timing and DMA control registers, clears memory areas, and sets up copper list pointers for video rendering.
- `frag_move_rts_3`: Short code fragment that copies 2 to a fixed memory address, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 600 to a fixed memory address, then copies 33282 to a fixed memory address, then returns.
- `start_audio_channel_one_playback`: Disables DMA by writing 2 to DMACON, then busy-waits for 4096 iterations.
- `frag_move_dbra_rts`: Short code fragment that copies 1 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 10240 to a fixed memory address, then copies 64 to a fixed memory address, then copies 400 to a fixed memory address, then copies 33281 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
- `frag_move_dbra_rts_2`: Short code fragment that copies 4 to a fixed memory address, then copies 4096 to d0, then loops back while counting down d0, then copies an address to a fixed memory address, then copies 22400 to a fixed memory address, then copies 64 to a fixed memory address, then copies 500 to a fixed memory address, then copies 33284 to a fixed memory address, then copies 32 to a fixed memory address, then returns.
