# Game 2922 (blood 'n bullets (1989)(palace)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02922). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901120 top-level bytes in 23 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 477 of 477 named (26 author symbols), 477 of 477 described (197 by rule, 199 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 3076 of 3076 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 161950 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12296 of 12297 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 435410 |
| code | 40774 |
| data | 234699 |
| padding | 5405 |
| unused | 184832 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| endcli | 2 | 208 | 3 |
| XIcon | 12 | 618 | 35 |
| execute | 2 | 117 | 2 |
| loadwb | 12 | 535 | 30 |
| Disk-Validator | 1 | 386 | 1 |
| icon.library | 10 | 1421 | 110 |
| Blood 'n Bullets (1989)(Palace).adf:BloodnBullets | 4 | 8958 | 295 |
| Blood 'n Bullets (1989)(Palace).adf:bootblock | 1 | 54 | 1 |
| BloodnBullets.ALL (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- blood 'n bullets (1989)(palace)/Blood 'n Bullets (1989)(Palace).adf:edit_files/BloodnBullets.ALL: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- 1 never-loaded region(s), 161950 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### endcli

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `allocate_and_initialize_resources`: Sets bits in a word at the base of a global structure pointed to by a2, then calls a function pointer through a5 multiple times with various command codes and parameters loaded from offsets in that structure.

### XIcon

- `parse_cli_and_open_icon`: Saves the startup stack pointer, argument count, and argument vector into global variables, then finds the current task via exec.FindTask.
- `close_library_and_reply_message`: Loads the exec library base from a global variable and calls CloseLibrary if a stored library pointer is non-null.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_dup_lock`: Library stub: loads its arguments and the dos library base, calls DupLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_delay`: Library stub: loads its arguments and the dos library base, calls Delay and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `call_execute`: Library stub: loads its arguments and the dos library base, calls Execute and returns its result to the caller.
- `process_icon_and_display_windows`: Opens an icon file by resolving its path, then reads window properties from the icon structure including position fields at offsets 54 and beyond.
- `resolve_path_and_open_file`: Takes a pointer to a structure whose first field is a path string and second field is another string, resolves the full display path into a 128-byte local buffer, then attempts to open the file using that resolved path with mode 1005.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `resolve_path_to_display_string`: Allocates a 260-byte buffer, then walks a linked list of file entries by calling helper routines to get the first entry and advance to the next.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_addq_tst_bne_move_jsr_rts`: Short code fragment that adds 1 to a0, then tests the memory at a0, then branches if the last result was not zero, then copies d0 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_wait`: Library stub: loads its arguments and the exec library base, calls Wait and returns its result to the caller.
- `call_close_library`: Library stub: loads its arguments and the exec library base, calls CloseLibrary and returns its result to the caller.
- `call_open_library`: Library stub: loads its arguments and the exec library base, calls OpenLibrary and returns its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `format_string_and_checksum_buffer`: Calls RawDoFmt from the exec library to format a string into a 140-byte stack buffer using a parameter list and a callback routine.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### execute

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a table at offset 356 of the structure in a2, tracking the maximum value found in a field at offset 4 of each node.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### loadwb

- `load_workbench_startup`: Allocates a 412-byte memory block for startup data, opens dos.library, and parses command-line arguments by stripping trailing whitespace and handling quoted strings with escape sequences.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `start_tool_from_resident_tag`: Decodes the global string by XOR with a fixed key, allocates a 160-byte block, and calls a series of library functions to load and run a tool named by that string.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `build_linked_list_from_table`: Walks a table of pairs, allocating a 16-byte node for each entry, storing a looked-up value in the node and linking consecutive nodes through their first longword, and returns the head of the list or a partial list if an allocation or lookup fails.
- `call_library_vector_96_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_library_vector_132`: Library stub: loads a library base from a global variable and calls the library function at offset minus 132 of that base, returning its result to the caller.
- `call_library_vector_138`: Library stub: loads a library base from a global variable and calls the library function at offset minus 138 of that base, returning its result to the caller.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_294`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `call_library_vector_366`: Library stub: loads a library base from a global variable and calls the library function at offset minus 366 of that base, returning its result to the caller.
- `call_library_vector_372`: Library stub: loads a library base from a global variable and calls the library function at offset minus 372 of that base, returning its result to the caller.
- `call_library_vector_384`: Library stub: loads a library base from a global variable and calls the library function at offset minus 384 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_420`: Library stub: loads a library base from a global variable and calls the library function at offset minus 420 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_624`: Library stub: loads a library base from a global variable and calls the library function at offset minus 624 of that base, returning its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_function_with_stack_slot`: Saves registers d2 and d3, retrieves two long-word arguments from offsets 12 and 16 on the stack, then pushes a pointer to offset 20 of the original stack frame, followed by both argument values, onto the stack.
- `format_buffer_and_checksum_result`: Saves registers a2 through a4 and a6, retrieves three arguments from the stack, allocates a 140-byte buffer on the stack, and calls exec.RawDoFmt to format into that buffer using a callback routine.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compare_buffer_against_table_entry`: Checks whether the pointer in a2 is minus one and branches if so, otherwise saves registers a0 and a1, copies a2 to a0, and tests byte 20 of that structure for value 50.
- `frag_move_bra_3`: Short code fragment that copies 46 to the memory at an offset from a2, then copies 32 to the memory at an offset from a2 (4 times in a row), then jumps to another point in the code.
- `frag_movea_lea_tst_beq_cmpm_bne_bra`: Short code fragment that copies a2 to a0, then loads the address of a location in the code into a1, then tests the memory at a1, then branches if the last result was zero, then compares the memory at a1 (advancing a1) with the memory at a0 (advancing a0), then branches if the last result was not zero, then jumps to another point in the code.
- `frag_lea_movem_move_rts`: Short code fragment that loads the address of a location in the code into a2, then restores saved registers from the stack, then copies a location in the code to the stack, then returns.

### Disk-Validator

- `initialize_level_data`: Initializes level data by writing a character digit into a display buffer, resets several global counters and flags at offsets 668 through 776 of a global structure, then iterates over a table to set up bitmask values (shift amounts, masks, and word indices) for each entry based on a range defined by two global offset variables.

### icon.library

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `close_icon_and_free_memory`: If the word at offset 32 of the structure in a6 is zero, unlinks the node pointed to by offset 0 from its doubly-linked list via offsets 0 and 4, then computes a pointer from the size fields at offsets 16 and 18 of the structure, saves the structure pointer on the stack, switches a6 to the system library base stored at offset 34, calls the library's close-library entry point, restores a6 and returns the saved value.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `store_icon_fields_check_result`: Stores the pointer from a0 at offset 42 and the current library base from a6 at offset 34 of the structure in d0, then calls the function at offset -408 of the library base with a string referencing dos.library as argument and stores the result at offset 38.
- `copy_two_pointers_from_table`: Library code that copies two 32-bit values from an address derived from a register into two global variables.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_2`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_3`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_move_jsr_lea_rts_4`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `push_args_and_call_init`: Pushes a0 and a6 onto the stack, calls a library initialization routine, removes the two pushed longwords, and returns.
- `icon_library_call_vector_at_7fc`: Pushes a0 and a6 on the stack, calls the library vector at offset 2044, then discards both saved registers and returns to the caller.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `allocate_and_load_icon_data`: Library code that allocates memory via another routine using the size from its first argument, then if allocation succeeds calls a third routine to populate fields at offset 140 of the allocated block from the second argument.
- `copy_stack_fields_to_structure`: Copies 10 longwords from the stack frame at offset -76 from a6 into the structure in a2 starting at offset 96 using a counted loop, then stores individual byte and longword fields from further stack offsets into specific fields of the structure.
- `frag_moveq_movem_unlk_rts`: Short code fragment that loads 0 into d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `copy_icon_data_to_stack`: This library routine copies ten longwords from an offset within a structure pointed to by the third argument into a local array on the stack, then copies several additional fields from the same structure into other stack slots and finally calls another routine with the first two arguments and a pointer to a stack-resident header.
- `load_icon_from_disk_file`: Validates an icon tag item by checking for magic value -7312 and version 1, then opens the icon file via a DOS dispatch call and loads its bitmap and mask resources into a newly allocated block of size 65538 bytes.
- `load_icon_bitmap_and_mask_resources`: Library routine that validates a tag item with magic value -7312 and version 1, then allocates a bitmap block of size 65538 via another routine and initializes it.
- `load_icon_resource_data`: Calls a routine twice to load two resource handles from offsets 18 and 22 of the structure in a4, storing each result and exiting on failure.
- `read_data_blocks_via_callback`: Loops up to four times, each iteration calling a callback through a3 to check readability, then calling another routine to read a data block into a pointer stored at a4, and calling the callback again to confirm.
- `frag_moveq_bra`: Short code fragment that loads 0 into d4, then jumps to another point in the code.
- `frag_move_movem_unlk_rts`: Short code fragment that copies d4 to d0, then copies several registers to or from memory, then removes the stack frame held in a6, then returns.
- `allocate_icon_project_buffer`: Allocates 260 bytes of memory via a stub, and if allocation fails pushes tag 103 with the first argument on the stack and calls an error handler, then returns zero; otherwise branches to a continuation that saves the icon project data into the structure pointed to by the third argument.
- `load_icon_project_data`: Opens an icon project file by resolving its path, reads window properties from the icon structure including position fields at offsets 54 and 10, then conditionally loads additional resource data via a callback function pointer in a4 based on flags at offset 17 of the structure in a2.
- `free_icon_resource_data`: Calls a routine twice to release resources stored at offsets 22 and 26 of the structure in a2.
- `advance_pointer_and_call_callback`: Advances the pointer in a3 by 4 and decrements a counter at offset -4 from a6, looping back while the pointed-to longword is nonzero.
- `iterate_icon_table_entries`: Library code that walks a null-terminated table of pointers, calling a routine for each entry, updating a counter, and invoking a callback while potentially processing a secondary entry.
- `frag_move_movea_lea_bra`: Short code fragment that copies a2 to the stack, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a0 into a2, then jumps to another point in the code.
- `iterate_linked_list_nodes`: The routine traverses a linked list structure by following pointers stored at an offset from the current node.
- `increment_param_and_recurse`: Library code that calls another routine with the same first argument and the second argument increased by a constant, then returns.
- `allocate_and_initialize_icon_structure`: Allocates 65536 bytes of memory via a memory allocation stub, then stores the value 10 at offset 14 of the allocated block.
- `decrement_counter_and_return_structure`: Library routine that pushes 168, the pointer in a2, and the address at offset 140 of a2 on the stack, then calls another routine.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `decrement_counter_store_pair`: Decrements a 16-bit counter through the pointer in a2.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, then uses the counter value as an index into a table pointed to by a global variable.
- `allocate_and_initialize_icon`: Allocates 65536 bytes of memory with tag attributes, then initializes the icon structure at offset 78 within the block.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `call_library_routine_and_return_zero`: Library code that calls another routine and then returns zero.
- `perform_incremental_recursion`: Library code that performs a recursive call with an incremented parameter until the callee stops the recursion.
- `frag_movem_movea_move_jsr_addq_beq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a2, then copies the memory at an offset from a7 to d2, then copies d2 to the stack, then calls another routine, then copies d0 to d3, then copies a2 to d4, then adds 4 to a7, then branches if the last result was zero, then jumps to another point in the code.
- `compare_strings_with_delimiter_scan`: Saves registers d3, d2, and a3 on the stack, then calls a string comparison routine.
- `frag_movea_move_bne_moveq_movem_rts`: Short code fragment that copies the memory at a2 (advancing a2) to a3, then copies a3 to d0, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_movem_move_jsr_addq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies d3 to the stack, then calls another routine, then copies d0 to d5, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_move_jsr_addq_beq_sub_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then copies d2 to the stack, then calls another routine, then copies d0 to d4, then adds 8 to a7, then branches if the last result was zero, then copies d4 to d0, then subtracts d2 from d0, then jumps to another point in the code.
- `match_string_against_table_entry`: Calls a routine with the value in d2 to look up an entry, then compares the result against d5.
- `frag_tst_beq_move_addq_bra`: Short code fragment that tests d4, then branches if the last result was zero, then copies d4 to d2, then adds 1 to d2, then jumps to another point in the code.
- `frag_moveq_tst_bne_movem_rts`: Short code fragment that loads 0 into d2, then tests d2, then branches if the last result was not zero, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `parse_icon_data_from_string`: Parses a source string by first matching a 5-byte prefix against a table entry, then extracting decimal numbers and copying remaining fields into a destination structure.
- `parse_decimal_field_from_string`: Library routine that advances past 5 bytes in the string pointer a4, then pushes three values and calls a comparison routine.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d3, then jumps to another point in the code.
- `parse_decimal_number_from_string`: Loops reading bytes from the pointer in a4, converting each ASCII digit to its numeric value via a helper routine, and accumulating the result as a decimal number by multiplying the running total by 10 and adding each digit.
- `convert_ascii_digit_to_value`: Reads a byte from offset 4 on the stack into d1, then checks whether it falls between ASCII 48 and 57 inclusive.
- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_198_2`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `propagate_icon_change`: The library routine forwards a set of four parameters to another routine, checks the returned value, and if non-zero calls the same routine again with a modified argument list.
- `allocates_icon_struct_copies`: Allocates 65536 bytes of memory, and on success stores the value 10 at offset 14 of the allocated block and at the address pointed to by the second argument, then calls another routine passing the output pointer (second argument plus one word) and the allocated block as arguments.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `write_via_dos_dispatch`: Reads three longwords from the stack frame at offsets 8, 12 and 16, pushes them as arguments in reverse order onto the stack, and calls through a jump-table entry at absolute address 48.
- `tiny_move_rts_3`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `invoke_dos_input_handler`: Reads three longword arguments from the stack at offsets 8, 12, and 16, pushes them onto the machine stack in reverse order, then calls a library stub via an absolute indirect jump through a vector at address 76.
- `tiny_move_rts_4`: Small routine of 2 instructions that copies d1 to d0, then returns.
- `divide_packed_halves_by_divisor`: Library routine that divides the upper and lower 16-bit halves of a 32-bit value in d1 each by the unsigned 16-bit divisor in d2 using divu, then repacks the two remainders into d0 and the two quotients into d1 with the high half zeroed.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts_5`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `frag_movea_move_beq_cmp_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then returns.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_movem_move_bne_rts`: Short code fragment that copies several registers to or from memory, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_tst_bne_subq_bra`: Short code fragment that copies several registers to or from memory, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then jumps to another point in the code.
- `compare_two_byte_strings`: Loads two pointers from the stack into a0 and a1 and a count from offset 12 on the stack into d0.
- `frag_moveq_bgt_rts`: Short code fragment that loads 1 into d0, then branches if the comparison was greater, then loads 255 into d0, then returns.
- `frag_movem_move_tst_beq_subq_bgt_bra`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d0, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_subq_bsr_rts`: Short code fragment that subtracts 1 from a0, then calls another routine, then returns.
- `frag_subq_blt_move_bne_ble_clr_bra`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from d0, then branches if the comparison was less or equal, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `process_icon_request`: Library code that validates a parameter, calls another routine to check a return value, and if successful, performs further calls using a value from a pointer.
- `frag_movem_move_movea_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to a2, then jumps to another point in the code.
- `traverse_linked_node_list`: Library routine that walks a linked list of nodes pointed to by a2.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_icon_bitmap_memory`: Allocates two memory blocks of size 65536 bytes via a dispatch routine, then computes a pixel data size from the width and height fields at offsets 4 and 6 of the structure in a0 by adding 15, shifting right by 3, and masking to clear the low bit.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_move_moveq_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then copies the memory at an offset from a7 to d4, then loads 0 into d6, then jumps to another point in the code.
- `allocate_and_initialize_icon_data_block`: Pushes 65536, a size of 16, d3, and d2 on the stack and calls another routine to perform an allocation or initialization.
- `allocate_icon_mask_memory`: Stores a longword from the stack into offset 12 of the structure in a2, then allocates a memory block of size 16 bytes.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### Blood 'n Bullets (1989)(Palace).adf:BloodnBullets

- `initialize_task_and_load_icon_2`: Saves registers and stack pointer into a global context, calls FindTask for the current process, reads the task's memory requirements to compute available chip memory, then allocates a memory entry via AllocEntry.
- `initialize_task_and_load_icon`: Saves registers and stack pointer into a global context, calls FindTask for the current process, reads the task's memory requirements to compute a stack limit, extracts an icon image from the task's library node by walking pointers at offsets 128 and 12, stores it in a global variable, then calls three library dispatch routines through negative offsets from the graphics library base before returning zero.
- `cleanup_resources_and_exit`: Optionally calls a function pointer at offset 78 of the context structure in a4, then frees several resources via the library at offset 98: three items at offsets 10748, 10752, and 10756, plus one at offset 134.
- `frag_lea_moveq_jsr_move_beq_rts_bra`: Short code fragment that loads the address of the memory at an offset from a4 into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns, then loads 100 into d0, then jumps to another point in the code.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then calls another routine, then loads the address of the memory at an offset from a3 into a0, then calls another routine, then returns.
- `parse_command_line_tokens`: Parses a null-terminated text string pointed to by the second argument, splitting it into up to 32 whitespace-delimited tokens.
- `initialize_game_session_state_2`: Allocates multiple memory buffers via a function pointer stored at offset 968 in the game structure, copying initial data from template tables, then sets color register 0 to black and color register 6 to grey (values 6,6,6) via two SetRGB4 calls using a viewport pointer at offset 52 of the structure.
- `allocate_level_memory_buffers`: Allocates multiple memory buffers via a function pointer stored at offset 968 in the game structure, copying initial data from template tables at offsets 626 and 562 into the first two buffers using byte-copy loops.
- `copy_words_between_buffers`: Copies a count of 16-bit words from a source pointer at offset 8 of the frame to a destination pointer at offset 12, advancing the source by a stride stored at offset 18 and the destination by 4 bytes each iteration; decrements the counter at offset 22 and loops until it reaches zero.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `submit_disk_io_request`: Checks whether an IORequest pointed to by offset 8 of the frame is already active via CheckIO; if not, sets command 11, flag 1, copies a data pointer from offset 74 to offset 34, sets offset 38 to 1, submits it with BeginIO, then waits for completion with WaitIO and clears the request fields at offsets 68 and 72.
- `close_devices_libraries_and_free_memory`: Checks that the stack pointer is above a limit stored at offset 38 of the structure in a4.
- `open_libraries_and_allocate_resources`: Opens two libraries by name from offsets 1500 and 1518 of the base structure via OpenLibrary, storing handles at offsets 964 and 968; tests bit 1 of a word at offset 206 of the first library to set a mode word at offset 152 to either 16896 or 16898; then calls a method at negative offset 72 on the first library with a pointer from offset 1086, storing the result at offset 1070.
- `invoke_library_method_zero`: Clears a long at offset 56 of the structure pointed to by offset 8 of the frame, then loads a pointer from offset 48 of that same structure into a1 and calls a library method at negative offset 234 through the library handle stored at global offset 964 with d0 set to zero.
- `allocate_sprite_graphic_resources`: Allocates a graphics resource structure using an Exec library function, then loops through a count to build an array of pointers into the base memory.
- `builds_message_block_and_calls`: Checks stack space against a global limit and branches to another routine if insufficient, otherwise builds a 46-byte message block on the local frame by copying four 16-bit values from the caller's arguments at offsets 14 through 26, zeroing several fields, storing a constant value 71936 into one field, copying a pointer from offset 8, and setting a final word to 15.
- `close_multiple_library_resources`: Calls three cleanup methods on the library handle at global offset 968: first method at negative offset 72 on the pointer at offset 44 of the frame structure if nonzero, then method at negative offset 66 on the pointer at offset 40 if nonzero, and finally method at negative offset 66 on a global pointer at offset 1042 if that is also nonzero.
- `compute_scaled_offset_and_call_handler`: Checks available stack space against a limit stored at offset 38 of the structure in a4.
- `open_device_send_command`: Checks stack space, creates an AmigaOS message port and standard IO request, opens the device at offset 1536 in the game's base structure, sends a command (command code 11) with two 16-bit parameters from the caller via DoIO, then closes the device and cleans up the port and IO request before returning.
- `initialize_level_entities`: Iterates over a table of 57 entity slots at offset 11854, assigning each a pointer from a bump-allocated memory pool (stride 158 bytes), setting an index field at offset 12, and clamping minimum values for animation frame count, speed, and other properties.
- `validate_object_placement`: Initializes two local flags to zero, then calls another routine with a buffer at offset 1550 of the structure in a4 and parameters from the frame.
- `initialize_object_pools`: Initializes two pools of 14-byte objects by assigning pointers from a base address, zeroing specific fields, setting an offset to 10000, and computing a value via a multiplication routine.
- `set_palette_and_draw_screen`: Sets color register 0 to black and color register 6 to grey (values 6,6,6) via two SetRGB4 calls using a viewport pointer at offset 52 of the parameter structure, then calls a graphics library routine through offset -234, followed by three drawing sub-calls that pass format parameters and source buffers from global data areas into display surfaces.
- `frag_link_cmpa_bcs_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `poll_joystick_button_release_press`: Loops up to 1000 times calling a routine with argument zero, resetting the counter when it returns nonzero and incrementing on zero; then repeats the same loop but increments on nonzero return and resets on zero.
- `allocate_frame_and_dispatch`: Checks stack bounds against a limit stored at offset 38 of the base register, then pushes a seven-element parameter block onto the stack including a pointer from offset 1656 of the base and a value from offset 1058, calls a dispatch routine to process it, cleans up 32 bytes of stack, and calls another routine before returning.
- `poll_joystick_button_press_release`: Loops up to 1000 times calling a routine with argument zero, and only when that returns zero does it call the routine again with argument one; if both return zero the counter increments, otherwise the counter resets to zero.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `wait_joystick_button_clear_set`: Loops calling a routine with a pointer from offset 8 of the frame until it returns zero, then calls another routine with argument one and checks bit 4 of the result; if bit 4 is clear it exits, otherwise it loops back.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `check_flag_and_return_boolean`: Calls another routine and if it returns nonzero, tests a parameter: when zero it reads a byte from a pointer at offset 200 of the base structure and tests bit 6, returning 0 if set or 1 otherwise; when one it reads a word from a pointer at offset 204 and tests bit 10, returning 0 if set or 1 otherwise.
- `dispatch_gfx_library_calls`: Checks stack bounds, then makes five sequential calls through a library dispatch table at offset 964 of a4 using parameters from offsets 24, 19, 23, 28/32 and 36 of the frame.
- `open_device_slots`: Loops up to four times, creating an IORequest for each slot via CreatePort using a device name from the data table, then calls OpenDevice on it; returns one on success or two if port creation fails.
- `poll_joystick_button_hold_count`: Loops up to 1000 times calling a routine with a pointer from offset 8 of the frame and testing bit 4 of the result; increments the counter when bit 4 is set and resets it to zero when bit 4 is clear.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `poll_joystick_until_match`: Loops up to 1000 times, calling another routine with a pointer from offset 8 of the frame and testing bit 4 of the returned value.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `compute_level_bounds`: Scans a pointer table at offset 25116 in the base structure to find the first entry with a zero field, then computes cumulative width, total height plus 15, remaining space from a global value, and a countdown from 30 minus the index, storing results at offsets 334 through 346.
- `compute_remaining_counts_from_table`: Pushes a pointer to offset 22616 of the base structure on the stack and calls another routine that scans for the first entry whose word at offset 8 equals -1, then subtracts the returned index from the value at offset 11466 and stores the result as a word at offset 11514.
- `check_bit_flag_state`: Compares the stack pointer against a global threshold and branches to another routine if insufficient.
- `format_text_and_render_sprite`: Computes an address from a global index multiplied by four added to a table at offset 10440, passes it with other parameters through a string-formatting routine into a local buffer, then calls a drawing sub-routine with the formatted buffer and display parameters, followed by a final call to another rendering routine.
- `query_and_set_pair_values`: Creates a stack frame, calls another routine with the argument at offset 8 of the frame and mode 2 to obtain a value stored locally.
- `frag_link_pea_move_jsr_addq_tst_bne_mov`: Short code fragment that creates a stack frame in a5, then pushes the address of the memory at an offset from a4 onto the stack, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a5, then tests d0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_bsr_addq_jsr_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to the stack, then copies d0 to the memory at an offset from a5, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `query_object_data_at_offset_1716`: Calls another routine with a pointer to offset 1716 of the structure in a4 and a parameter from the frame, storing the result in a local variable.
- `process_object_and_finalize`: Pushes the return address, then three arguments (the constant 1, the value at offset 16 of the frame, and the value at offset 12) onto the stack and calls another routine to validate and process an object.
- `query_object_data_at_offset_1720`: Calls another routine with a pointer to offset 1720 of the structure in a4 and a parameter from the frame, storing the result in a local variable.
- `query_value_process_and_finalize`: Calls another routine with the pointer at offset -4 of the frame to obtain a value stored locally.
- `initialize_game_session_state`: Resets multiple global state variables including counters, pointers, and flags, then allocates a graphics structure via library calls at offsets -198 and -390, stores its pointer into the parameter structure at offset 48 and into globals at offsets 25436 and 25440.
- `configure_entity_by_type`: Based on a type parameter, configures an entity at offset 106 of a global pointer by setting its state flags (offset 104 to 260 or 516), copying position from offsets 98 and 100, assigning a type ID, calling a helper routine with the entity index, clearing velocity fields, and storing an entity pointer from a table at offset 22356.
- `render_text_with_layout_dispatch`: Sets up four sequential pointers into a text layout structure by advancing from a base address at offset 25440 of the base structure using a width from offset 64 of the parameter.
- `select_level_and_reset_state`: Reads a mode byte from the selected entry in a pointer table at offset 25016; if mode equals 1, clears all entries in a second pointer table at offset 22356 (zeroing type-4 entries' fields or nulling pointers) and calls initialize_game_state_buffers with zero.
- `test_two_global_values`: Initializes a local word at offset -2 of the frame to zero, then loads a pointer from global offset 1766 and compares its value against 158.
- `render_single_text_with_flag_guard`: Sets up four sequential pointers into a text layout structure using a base address from offset 25440 and a width from offset 64 of the parameter.
- `poll_joystick_for_repeated_match`: Loops up to 1000 times, calling another routine with a pointer from offset 8 of the frame each iteration.
- `frag_clr_bra_4`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_tst_beq_bra`: Short code fragment that creates a stack frame in a5, then copies 50 to the memory at an offset from a4, then tests the memory at an offset from a4, then branches if the last result was zero, then jumps to another point in the code.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `find_maximum_entry_value`: Loops up to 600 times over an array of pointers passed on the stack, reading a 16-bit value at offset 8 of each entry.
- `find_first_valid_index`: Scans up to 600 entries of an array passed on the stack, checking whether the first word at each entry's pointer equals -1.
- `read_joystick_direction_bits`: Selects either CIAA joystick port 0 or port 1 hardware registers based on bit 0 of the argument.
- `frag_movea_btst_bne_moveq_rts_move_lea`: Short code fragment that copies a fixed memory address to a6, then tests bit 1 of the memory at an offset from a6, then branches if the last result was not zero, then loads 0 into d0, then returns, then copies a5 to the stack, then loads the address of a fixed memory address into a5, then calls another routine, then copies the top of the stack to a5, then returns.
- `tiny_rte`: Small routine of 1 instruction that returns from the exception.
- `frag_move_movea_btst_bne_rts_lea_jsr`: Short code fragment that copies the memory at an offset from a7 to d0, then copies a fixed memory address to a6, then tests bit 1 of the memory at an offset from a6, then branches if the last result was not zero, then returns, then copies a5 to the stack, then loads the address of a fixed memory address into a5, then calls another routine, then copies the top of the stack to a5, then returns.
- `tiny_rte_2`: Small routine of 1 instruction that returns from the exception.
- `initialize_amiga_display_hardware`: Saves INTENAR and DMACONR from the custom chips, then configures display registers: sets BPLCON1 to 0, DDFSTRT to 56, DDFSTOP to 208, BPL1MOD and BPL2MOD to 0, writes a saved value to BPLCON0, and sets DIWSTRT to 11425 and DIWSTOP to 60577.
- `frag_lea_mulu_adda_subq_move_dbra_rts`: Short code fragment that loads the address of a fixed memory address into a1, then multiplies d1 by 2 (unsigned), then adds d1 to a1, then subtracts 1 from d0, then copies the memory at a0 (advancing a0) to the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `handle_timer_interrupt_events`: An interrupt handler that saves all registers, then loops three times over a table of structures.
- `frag_movea_move_clr_rts`: Short code fragment that copies the memory at an offset from a0 to a2, then copies 1 to the memory at an offset from a2, then copies the memory at an offset from a0 to the memory at an offset from a6 (2 times in a row), then copies 2 to the memory at an offset from a0, then clears the memory at an offset from a0, then clears the memory at an offset from a2 (3 times in a row), then returns.
- `handle_vblank_interrupt_timing`: An interrupt handler that checks bit 5 of INTREQR for a vertical blank event.
- `disable_then_enable_dma_interrupts`: Saves all registers, disables DMA and interrupts by writing 32767 to INTENA and 15 to DMACON at custom offsets 154 and 150.
- `update_blitter_scroll_display`: Reads a global flag and returns if nonzero, otherwise sets BLTCON0 to 2544, accumulates a scroll offset into several global counters clamped at 224, configures blitter modulo and mask registers, then loops twice performing two blit transfers each (waiting on DMACONR bit 6 between them) with computed source paths and sizes before setting a final full-screen blit and incrementing a frame counter.
- `frag_move_rts`: Short code fragment that copies 16384 to the memory at an offset from a6, then copies a fixed memory address to d0, then copies a fixed memory address to a fixed memory address, then copies d0 to a fixed memory address, then copies 3 to a fixed memory address, then copies 49152 to the memory at an offset from a6, then returns.
- `clear_audio_dma_buffer`: Saves registers, disables audio DMA by writing 256 to DMACON at custom offset 150.
- `initialize_game_state_buffers`: If the parameter is nonzero, clears a large buffer of 6047 longwords pointed to by a global pointer, zeroes several global counters, sets one counter to 5 and another to 8, then runs a nested loop of 7 iterations calling an initialization routine 8 times per iteration.
- `copy_sprite_tile_block`: When a global counter equals 8, computes a source address from a pattern index byte and a destination address from a slot counter, then copies a two-row by thirty-one-column grid of longwords (stride 32 bytes per row) from the source to the destination.
- `scan_columns_for_empty_space`: Loops over a count of entries spaced 180 bytes apart, scanning backward from offset 92 within each entry across three 64-byte blocks (ORing them together) to find how many consecutive positions have their upper byte clear.
- `spawn_entities_from_template_list`: Iterates through a linked list of pointer entries starting from a global cursor, reading each entry's spawn position from the first word.
- `sort_pointer_table_by_key`: Repeatedly bubble-sorts pairs of pointers in a table by comparing 16-bit keys at offset 0 of each pointed-to structure, swapping them when out of order.
- `find_entity_by_type_match`: Scans up to a bounded number of entries in a pointer table, checking each non-null entry's 16-bit field at offset 104 against the value in d0.
- `process_entity_spawn_request`: Checks a parameter to decide which of two type-matching lookups to perform, then validates conditions on the found entity: field at offset 106 must be nonzero, field at offset 76 must be zero, and a counter at offset 114 must be less than a limit at offset 112.
- `allocate_entity_from_free_slot`: Searches a table of up to 78 entries for the first null pointer, then computes an address into a data pool using that index times 158.
- `copy_entity_data_to_buffer`: Stores the stack pointer into a global variable, then reads two parameters from the saved stack frame: an index multiplied by 4 to address a pointer table entry and the same index multiplied by 158 to compute a destination address in a data buffer.
- `update_active_entity`: Processes the active entity pointed to by a global pointer, decrementing timers at offsets 140 and 118, cycling through a projectile table using an index at offset 130, and applying directional movement flags from offset 16 to coordinates at offsets 2 and 4.
- `update_sprite_animation_frame`: Advances the animation frame counter at offset 62 of the sprite structure, reloading it from offset 18 when exhausted, and selects the current graphic word from a table at offset 24 using a direction-dependent index that toggles via offset 22 for animated sprites.
- `initialize_entity_from_spawn_data`: Looks up an entity pointer from a table indexed by a word at offset 86 of the template in a3, stores coordinates from d1 and d2 into offsets 2 and 4, copies fields from offsets 88 and 78 of the template, sets offset 104 to 2, then branches on twice the value in d3 to select a data source pointer from one of several tables or an offset into a global table.
- `check_sprite_pair_proximity`: Iterates a table of sprite pointers starting at a global address, comparing each candidate against the sprite in a3 by checking that their Y positions differ by at most 12 and X positions by at most 20, both having zero at offset 140, and a combined type byte (OR of offsets 104 masked to low byte) equal to 5, 6, or 9.
- `swap_paired_sprite_attributes`: Sets a 16-bit field at offset 122 of both structures pointed to by a3 and a4 to a constant value, then conditionally swaps the words at offsets 88 and 110 between the two structures depending on whether the field at offset 104 of the first structure equals one.
- `advance_entity_state_machine`: Reads the low byte of the state word at offset 104 of the entity in a3 and dispatches on values 1, 8, 2, or 4.
- `initialize_entity_from_template`: Looks up a pointer from a table indexed by a word at offset 84 of the structure in a3, clears seven word fields at offsets 22, 60, 62, 70, 114, 76, and 122 in that entity, copies two words from offsets 2 and 4 of the source into the entity, then copies 78 words from the entity back into the structure at a3.
- `frag_lea_cmpi_beq_addq_clr_move_add_rts`: Short code fragment that loads the address of a fixed memory address into a0, then compares the memory at an offset from a3 with 1, then branches if the last result was zero, then adds 6 to a0, then clears d0, then copies the memory at an offset from a3 to d0, then adds d0 to the memory at an offset from a0, then returns.
- `start_audio_channel_playback`: Looks up an entry from a table indexed by d0 times 4, checks that its field at offset 2 is nonzero, then iterates up to three channel slots to find one whose flag at offset 12 is zero and whose mask at offset 4 does not overlap the current DMACON register.
- `blit_sprite_planes_to_bitmap`: Reads a shift amount from a lookup table indexed by d0; if zero, returns immediately.
- `read_record_and_sum_fields`: Looks up a record by key from offset 4240 of the global structure in a4, then reads four-byte and twenty-byte fields from it via repeated calls to another routine.
- `frag_move_jsr_addq_moveq_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_jsr_addq_moveq_bra_2`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then loads 0 into d0, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `read_record_with_computed_index`: Looks up a record by key from offset 4262 of the global structure in a4, reads several fields via repeated calls to another routine, and computes a combined value from longwords at offsets negative 32 and negative 28.
- `frag_move_jsr_addq_pea_bra`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_jsr_addq_pea_bra_2`: Short code fragment that copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then copies the memory at an offset from a5 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_clr_jsr_addq_nop_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the stack, then clears the stack, then calls another routine, then adds 8 to a7, then pauses for one no-operation step, then removes the stack frame held in a5, then returns.
- `read_file_with_retry_loop`: Checks bit 4 of a longword at offset 24 of the structure in a0 and exits if set; otherwise pushes arguments onto the stack, calls another routine to perform a file operation, then calls a second routine with the result buffer and the original parameter; if that call returns zero it sets d0 to one before returning.
- `invoke_file_operation_via_stack`: Pushes the value at offset 12 of the frame in a5, a small constant, and another constant onto the stack, then calls a routine through an absolute address.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `seek_file_to_end`: Seeks a file handle from the structure at offset 8 to mode 1 (end of file), then seeks back to mode 0 (current position) to obtain the resulting file size.
- `open_file_and_read_size`: Checks available stack space against a global limit and jumps to an error handler if insufficient.
- `initialize_read_buffer_structure`: Copies fields from a source structure at offset 8 into a destination structure at offset 12, computing an end-of-data position as the value at offset 12 plus the difference between offsets 24 and 32.
- `update_buffer_consumed_count`: Reads a pointer from offset 8 of the parameter structure, then reads the value at offset 12 of that pointed-to object.
- `skip_bytes_in_file_handle`: Calls _Seek with mode 0 (current position) to advance past a number of bytes specified at offset 12 of the parameter structure, using the file handle stored at offset 8 of the object pointed to by offset 8.
- `parse_iff_chunk_header_dispatch`: Reads an 8-byte header from a file handle via _Read, validates the four-character tag at offset 20 of the structure against known IFF types CAT, LIST, and FORM, stores error codes for invalid reads or unrecognized tags, advances the file position by eight bytes, and dispatches through a jump table indexed by the remaining chunk size.
- `update_data_pointer_in_structure`: Computes an address at offset 28 from the structure in a5, passes it along with a count of 4 and the structure pointer to another routine that reads bytes into a buffer.
- `read_bytes_from_file_handle`: Validates the requested byte count at offset 16 against remaining space (offset 24 minus offset 32 of the structure at offset 8), then calls _Read with the file handle, a buffer pointer from offset 12, and the byte count.
- `frag_link_cmpa_bcc_jmp`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `function_epilogue_14`: Function exit sequence shared or jumped to by a routine: removes the stack frame with unlk, then returns to the caller.
- `read_picture_and_dispatch_chunk`: Checks stack space, updates a buffer consumed count from the parameter structure, then reads an IFF chunk header.
- `frag_link_cmpa_bcc_jmp_2`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_move_pea_bsr_addq_tst_beq_unlk_rts`: Short code fragment that copies 1 to the memory at an offset from a6, then pushes the address of the memory at an offset from a6 onto the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to the memory at an offset from a6, then tests d0, then branches if the last result was zero, then removes the stack frame held in a6, then returns.
- `frag_movea_cmpi_bne_clr_bra`: Short code fragment that copies the memory at an offset from a6 to a0, then compares the memory at an offset from a0 with an address, then branches if the last result was not zero, then clears the memory at an offset from a6, then jumps to another point in the code.
- `read_chunk_and_jump_table`: Reads an IFF chunk header from the file handle in the parameter structure, stores the tag in d7, then uses a computed offset into a local jump table to branch to one of several handlers based on the tag value.
- `process_file_operation_request_2`: Tests a word at offset -42 from a6 and returns immediately if it is zero.
- `frag_moveq_move_bra`: Short code fragment that loads 247 into d0, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_movea_pea_jsr_addq_move_bra`: Short code fragment that copies the memory at an offset from a6 to a1, then copies the memory at an offset from a1 to a0, then pushes the address of the memory at an offset from a6 onto the stack, then calls the routine whose address is in a0, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `frag_pea_jsr_addq_move_bra`: Short code fragment that pushes the address of the memory at an offset from a6 onto the stack, then calls the routine whose address is in a0, then adds 4 to a7, then copies d0 to the memory at an offset from a6, then jumps to another point in the code.
- `process_file_operation_request`: Checks whether a four-byte tag at offset -16 from a6 equals a specific constant; if not, it clears a word at offset -42.
- `function_epilogue_15`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_cmpa_bcc_jmp_3`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_clr_move_bsr_addq_unlk_rts`: Short code fragment that clears the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `check_prop_chunk_tag`: Checks stack space, reads an IFF chunk header from the file handle at offset 8 of the parameter structure, and compares the returned tag against the four-character constant for PROP. If it matches, stores negative nine at offset 20 of that structure and returns negative nine; otherwise it falls through to a continuation path.
- `frag_link_movem_cmpa_bcc_jmp`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `read_chunk_dispatch_by_tag`: Reads an IFF chunk header from the file handle pointed to by offset 8 of a6, stores the result in d7, then scans a table of eight four-character tags using a decrementing counter starting at 24.
- `frag_addq_move_bra`: Short code fragment that adds 4 to a7, then copies d0 to d7, then jumps to another point in the code.
- `frag_move_jsr_addq_bra`: Short code fragment that copies the memory at an offset from a6 to the stack, then calls the routine whose address is in a0, then adds 4 to a7, then copies d0 to d7, then jumps to another point in the code.
- `store_d7_to_structure`: Stores the value of d7 into a field at offset 20 of a structure pointed to by a6.
- `frag_link_movem_cmpa_bcc_jmp_2`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `read_chunk_and_branch_table`: Reads an IFF chunk header from the file handle at offset 8 of a6, stores the tag in d7, then iterates over eight entries using a counter starting at 24 decremented by 8 each step.
- `function_epilogue_16`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `decode_hex_nibbles_to_words`: Reads three bytes from a file handle into a local buffer, then converts each byte by shifting right four bits and combining three such nibbles into a single 16-bit word stored at the output pointer in param_2; advances the output pointer by two and decrements the count each iteration.
- `decompress_chunk_to_buffer`: Validates a chunk header (matching size field, available space, and channel count of at most 1), builds a table of up to 17 destination pointers from a descriptor structure, then loops over the number of rows specified in the header.
- `decompress_rle_data_block`: Decodes a run-length-encoded byte stream from a source pointer at offset 8 into a destination buffer at offset 12, limited by counts from offsets 18 and 22.
- `allocate_graphics_bitmap_memory`: Calls a library function at offset negative 30 from the graphics library base in a4 with size 1006 to allocate a bitmap.
- `allocate_graphics_buffer_with_retries`: Computes a total size by multiplying two 16-bit values from the object at offset 12 of a5, then loops incrementing a counter while it is below a byte limit at offset 5 of that object.
- `free_graphics_display_resources`: Computes a size as two raised to the bit value at offset 5 of the object pointed to by offset 12, then calls two library dispatch routines through the system base at offset 10748 of a4: first an allocation-free routine (offset -48) with the computed size and a pointer from offset 16, then another routine (offset -36) with the same parameters.
- `load_picture_and_build_dialog`: Allocates a picture handle via a library call at offset negative 30 of the graphics library pointer in a4, reads a picture resource through another routine using a callback and a filename from offset 25524 of the global structure, then frees the handle via the library call at offset negative 36.
- `_GetFoILBM`: Checks the tag at offset 28 of a parameter structure for the ILBM identifier, copies 50 bytes of header data from offset 4 into a local buffer, calls two sub-routines to process it, then enters a loop reading chunk tags and dispatching through a jump table based on each tag value.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `decode_ilbm_picture_data`: Dispatches on a mode byte: if set to one it calls a chunk parser, if set to thirty-two it calls another decoder.
- `check_ilbm_buffer_consumed`: Stores -7 into a local variable at offset -4 of the frame, tests it for non-negative, and branches away if so.
- `_ReadPicture`: Populates a callback structure passed as the third argument by storing four function pointers (at offsets 0, 4, 8, and 12) and clearing two bytes at offsets 16 and 17, stores parameters into global variables at offsets 4824, 4828, and 4832 of the base register, then calls a picture-reading routine with the file handle and callback structure.
- `allocate_sized_memory_block`: Allocates memory of the size at offset 8 plus four bytes via _AllocMem using the flags from offset 12.
- `frag_link_cmpa_bcc_jmp_move_bsr_addq_un`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code, then copies 65539 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_cmpa_bcc_jmp_4`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_moveq_move_bsr_addq_unlk_rts`: Short code fragment that loads 3 into d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_cmpa_bcc_jmp_5`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_move_bsr_addq_unlk_rts`: Short code fragment that copies 65537 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `frag_link_cmpa_bcc_jmp_6`: Short code fragment that creates a stack frame in a6, then compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `frag_moveq_move_bsr_addq_unlk_rts_2`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 8 to a7, then removes the stack frame held in a6, then returns.
- `free_sized_memory_block`: If the pointer at offset 8 is nonzero, subtracts four from it to recover the original allocation base, reads the stored size from that base address, clears the pointer field at offset 8, and calls _FreeMem with the base and size.
- `call_global_library_function`: Calls one library function through a library base read from a global variable at a fixed offset, passing no arguments, and returns.
- `lookup_entry_in_global_table`: Validates an index from offset 8 against a count stored at offset 10744 of a4 and checks that the corresponding eight-byte slot in a table based at offset 26160 is nonzero.
- `validate_and_release_object_entry`: Calls another routine to look up an entry from its argument, returning negative one if the result is null.
- `open_library_and_initialize_subsystem`: Checks a long at offset 968 from a4; if zero, it opens a library using exec.OpenLibrary with a name string at offset 9676 from a4 and stores the resulting base there.
- `traverse_list_and_process_entries`: Walks a linked list starting from a global pointer at offset 10604 from a4, checking each node's flag byte at offset 27 for bit 2 clear and bit 1 set.
- `validate_and_process_object`: Checks a bit flag in an object structure, validates and clears the object when the flag is set, updates counters and flags based on conditions, and returns a status code indicating success or failure.
- `append_zeroed_node_to_linked_list`: Walks a linked list from a global pointer at offset 10604 in a4, following next-pointers until it finds the last node whose longword at offset 24 is nonzero.
- `process_input_command_byte`: Reads command bytes from a parameter buffer, branching on characters 'w', 'r', and 'a' to call a slot-allocation routine with different flag combinations (including bit 15, bit 14, bits 8-9), then stores the allocated slot index and computed flags into fields at offsets 24, 28 of the output structure.
- `read_bytes_from_buffer_with_counter`: Reads bytes from a data structure at offset 20, decrementing a counter at offset 8 of that structure; when the counter goes negative it calls another routine to refill, otherwise it reads the next byte via a pointer at offset 4.
- `frag_link_movea_btst_beq_move_pea_jsr_a`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to a0, then tests bit 1 of the memory at an offset from a0, then branches if the last result was zero, then copies a0 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_cmpi_bne_btst_beq_add_bra`: Short code fragment that copies the memory at an offset from a5 to d1, then compares d1 with 1, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then adds d0 to the memory at an offset from a5, then jumps to another point in the code.
- `release_linked_record_entry`: Subtracts a size value from offset 8 of an argument structure from a counter at offset 12 of the frame, copies a pointer from offset 16 to offset 4 of a record, clears fields at offsets 8 and 12, tests bit 7 of byte 27 to conditionally mask flags at offset 24, then calls a lookup routine with three arguments and returns minus one on failure or zero on success.
- `frag_movea_andi_moveq_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to a0, then masks the memory at an offset from a0 with an address, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `frag_link_movem_movea_btst_beq_tst_bne`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies the memory at an offset from a5 to a0, then tests bit 1 of the memory at an offset from a0, then branches if the last result was zero, then tests the memory at an offset from a0, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `compute_adjusted_offset_from_record`: Calls another routine with negative one as an argument, then looks up a record using the longword at offset 28 of the structure pointed to by a5 plus 8.
- `frag_btst_beq_move_add_bra`: Short code fragment that tests bit 7 of the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to d0, then copies the memory at an offset from a5 to d1, then copies d1 to d2, then adds d0 to d2, then copies d2 to d0, then jumps to another point in the code.
- `frag_move_sub_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to d0, then subtracts the memory at an offset from a0 from d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `copy_bytes_via_buffer_with_counter`: Reads bytes from an input buffer at parameter 1, decrements a counter at offset 12 of the structure at parameter 4, and when that counter is non-negative writes each byte through a pointer at offset 4 of the structure before reading it back.
- `frag_andi_move_jsr_addq_bne_bra`: Short code fragment that masks d0 with 255, then copies a0 to the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to d1, then adds 1 to d1, then branches if the last result was not zero, then copies d5 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to d4, then jumps to another point in the code.
- `frag_addq_bra_2`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `function_epilogue_17`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a5, then returns.
- `allocate_or_split_memory_block`: Takes a requested size, aligns it to a four-byte boundary with a minimum of eight bytes, then walks a linked list of free memory blocks at a global head pointer looking for one that fits.
- `check_range_0x30_to_0x39`: Tests whether the input integer lies between 48 and 57 inclusive and returns a non-zero value for that range, otherwise it returns zero.
- `lookup_record_and_forward_args`: Looks up a record by the index at offset 8 of the parameter structure using a table-lookup routine.
- `allocate_and_link_node`: Allocates memory of size equal to parameter 1 plus 12 bytes using exec.AllocMem, stores that size at offset 8 of the new block, then calls another routine to insert it into a linked list headed by a global variable.
- `negate_zero_return`: Calls another routine with an argument and returns that value, or returns negative one if the result was zero.
- `reset_memory_and_allocate_buffer`: Calls a sub-routine, then zeroes eight global variables at offsets 42 through 50 and offsets 10720 through 10736 relative to a4.
- `frag_move_jsr_addq_moveq_movem_unlk_rts`: Short code fragment that copies d7 to the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `free_linked_list_nodes`: Walks a linked list starting from a global variable, freeing each node's associated memory via exec.FreeMem using the size stored at offset 8 of each node.
- `update_linked_list_node`: Copies a value from a source pointer into a destination structure, clears the destination's head word, links the destination after the source's tail, and points the source's tail at the destination.
- `open_file_slot_with_flags`: Finds a free slot in a global table starting at index 3, returning negative one and setting an error code if none is available.
- `modify_and_call_routine`: Modifies certain bits of a parameter and calls another routine with the modified value.
- `frag_move_jsr_addq_andi_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then copies 3677 to d1, then calls another routine, then adds 3 to d0, then masks d0 with an address, then copies d0 to the memory at an offset from a4, then returns.
- `frag_link_move_unlk_rts`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the memory at an offset from a4, then removes the stack frame held in a5, then returns.
- `lookup_record_and_allocate_memory`: Looks up a record by the index at offset 8 of the parameter structure using a shared lookup routine.
- `frag_link_move_bsr_addq_unlk_rts_2`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to d0, then copies d0 to the stack, then copies the memory at an offset from a5 to the stack, then copies d0 to the memory at an offset from a5, then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `insert_collision_node_into_list`: Inserts a new collision node into a sorted linked list by comparing its address against existing nodes, aligning the size parameter to a 4-byte boundary with a minimum of 8.
- `frag_link_addq_move_movea_unlk_rts`: Short code fragment that creates a stack frame in a5, then adds 1 to the memory at an offset from a4, then copies the memory at an offset from a5 to d0, then copies the memory at an offset from a4 to a0, then copies d0 to the memory at a0, then adds 1 to the memory at an offset from a4, then removes the stack frame held in a5, then returns.
- `format_string_via_callback`: Clears a global long variable, stores the first argument into a global pointer, pushes a local buffer address and the second argument along with a callback routine address onto the stack, calls a formatting routine, then null-terminates the byte at the stored pointer and returns the global counter value.
- `copy_bytes_until_null_or_limit`: Copies bytes from a source buffer at parameter 2 to a destination buffer at parameter 1 in a loop bounded by size minus 1.
- `parse_signed_decimal_2`: The routine parses a signed decimal number from a character buffer pointed to by the first argument.
- `convert_integer_to_decimal_string`: Converts a signed 32-bit integer at parameter 2 into its decimal string representation in the buffer at parameter 1.
- `convert_nibble_value_to_hex_string`: Converts a 32-bit value by extracting its low nibbles from least significant to most significant, mapping each nibble through a lookup table at offset 9704 in the data section into a stack buffer.
- `frag_link_move_bsr_addq_unlk_rts_3`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `convert_decimal_digits`: Converts a 32-bit value into a decimal string representation, storing the result in a buffer at offset -12 from a5 and returns the length of the string.
- `frag_link_move_bsr_addq_unlk_rts_4`: Short code fragment that creates a stack frame in a5, then copies the memory at an offset from a5 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then removes the stack frame held in a5, then returns.
- `convert_decimal_to_string`: Converts a 32-bit value into a decimal string representation using base-10 division, stores the result in a buffer at offset -12 from a5, and returns the length of the string.
- `copy_character_and_advance`: Copies a character from one pointer to another, advances both pointers, and continues until a null terminator is encountered in the source string.
- `build_path_string_from_components`: Builds a file path string by concatenating components: copies the first component and appends a colon if missing, copies the second component and inserts a separator character from a global variable if its last character is not already a backslash, forward slash, or colon, then appends an optional third component and finally a dot followed by a fourth component if present.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `transform_string_in_place`: Iterates through each byte of a null-terminated string pointed to by parameter 1, calling another routine to transform each character value.
- `function_epilogue_18`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_cmpi_blt_bgt_subi_rts`: Short code fragment that copies the memory at an offset from a7 to d0, then compares d0 with 97, then branches if the comparison was less, then compares d0 with 122, then branches if the comparison was greater, then subtracts 32 from d0, then returns.
- `lookup_record_and_allocate`: Calls a validation routine on the first argument and returns minus one if it fails; otherwise tests bit 3 of byte 3 in the found record, conditionally calls a sub-routine with zero and two, then calls another routine passing the record's pointer at offset 4 together with the remaining arguments, returning minus one if an error flag at offset 58 of the base register is set.
- `dispatch_byte_command_table`: Reads bytes sequentially from a buffer pointed to by offset eight in the frame.
- `frag_ori_bra`: Short code fragment that merges 24576 into the memory just below a4 (moving a4 down), then merges 120 into an indexed entry from a0, then merges 112 into the memory at a4 (advancing a4), then jumps to another point in the code.
- `frag_ori_movea_move_addq_bra`: Short code fragment that merges 24576 into an indexed entry from a3, then copies the memory at an offset from a5 to a0, then copies the memory at a0 to the memory at an offset from a5, then adds 4 to the memory at an offset from a5, then jumps to another point in the code.
- `unpack_nibbles_into_buffer`: Reads a 32-bit word from a pointer at offset -14 from a5, then unpacks it by extracting the low nibble of each byte and writing it as a single byte into a local buffer starting at offset -20 from a5, shifting the source right by 4 bits after each extraction.
- `frag_clr_bra_5`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `format_integer_and_send_string`: Reads a 32-bit integer from a pointer stored at offset -14 of the frame, advances that pointer by 4, and calls another routine to convert the integer into a decimal string stored in a local buffer at offset -27.
- `decrement_counter_and_append_byte`: Increments a long at offset negative 6 from a5, then decrements a global counter at offset 10138 from a4.
- `frag_moveq_move_pea_jsr_addq_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d0, then pushes the address of the memory at an offset from a4 onto the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to d1, then jumps to another point in the code.
- `read_next_byte_from_buffer`: Decrements a counter at offset negative six from a5, decrements and reads a global index at offset 10522 from a4, branches if the value is negative, then copies one byte from the buffer pointed to by a5 into a table indexed by the global counter at offset 10514 in a4, loads that byte into d1, and branches to another routine.
- `frag_moveq_move_pea_jsr_addq_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a5 to d0, then pushes the address of the memory at an offset from a4 onto the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to d1, then jumps to another point in the code.
- `frag_pea_jsr_addq_move_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies the memory at an offset from a5 to d0, then removes the stack frame held in a5, then returns.
- `send_string_to_output_queue`: Measures the length of a null-terminated string from a pointer parameter, then iterates over each character.
- `frag_andi_pea_move_jsr_addq_bra`: Short code fragment that masks d0 with 255, then pushes the address of the memory at an offset from a4 onto the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to d1, then jumps to another point in the code.
- `frag_pea_jsr_addq_move_movem_unlk_rts`: Short code fragment that pushes the address of the memory at an offset from a4 onto the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies the memory at an offset from a5 to d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `update_object_state`: Processes an object's internal state by checking status flags and updating counters, modifies structure fields based on conditional logic, and returns a value derived from nested operations.
- `process_object_command_byte`: Reads flags and counters from an object structure at offsets 12, 20, 24, and 27, then based on a command byte parameter either stores bytes through a pointer at offset 4 while advancing the pointer, copies data into a buffer between pointers at offsets 4 and 16 via sub-routines, or sets error flags.
- `allocate_object_resource_slot`: Checks whether the longword at offset 20 of the structure in a0 is zero and whether bit 3 of the byte at offset 27 is clear; if either condition holds it returns zero.
- `parse_printf_format_specifier`: Initializes local format fields with defaults: space padding character, zero width, negative one precision, and an empty five-byte type buffer.
- `frag_ori_bra_2`: Short code fragment that merges 0 into the memory just below a3 (moving a3 down), then merges 32 into the memory at an offset from a4, then merges 43 into the memory at a6 (advancing a6), then jumps to another point in the code.
- `frag_ori_move_bra`: Short code fragment that merges 0 into the memory at an offset from a5, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `parse_printf_format_specifier_2`: Parses printf-style format specifiers from a string pointed to by offset 8 of the frame.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `set_blitter_control_registers`: ORs a 16-bit immediate value into the word pointed to by a0, writes the low byte of d0 to offset 120 from a2 via a peripheral move, then branches unconditionally to another address.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `frag_tst_beq_movea_addq_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to a1, then copies the memory at a1 to a0, then adds 4 to the memory at a1, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_movea_addq_move_bra`: Short code fragment that copies the memory at an offset from a5 to a1, then copies the memory at a1 to a0, then adds 4 to the memory at a1, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_beq_movea_addq_move_bra_2`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to a1, then copies the memory at a1 to a0, then adds 4 to the memory at a1, then copies the memory at a0 to d0, then jumps to another point in the code.
- `format_and_emit_text_line_2`: Reads a 32-bit value from a pointer at offset 12 of the frame, stores it locally, and if a flag at offset -4 is set, writes a character code 48 into a buffer at offset -52 and calls a formatting routine to convert the value into that buffer.
- `frag_tst_beq_movea_addq_move_bra_3`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at an offset from a5 to a1, then copies the memory at a1 to a0, then adds 4 to the memory at a1, then copies the memory at a0 to d0, then jumps to another point in the code.
- `format_and_emit_padded_text_field`: Reads a 32-bit value from the argument list at frame offset 12, optionally prepends the two characters '0' and 'x' (hex values 48 and 78) when a flag byte is set, formats the value via a helper routine into a local buffer, and if a type byte equals 'X' calls another routine to process it.
- `execute_callback_with_byte_arguments`: Sets a counter at offset -28 from a5 to 1, reads a pointer from the pointer stored at offset 12 of the frame, loads a longword through it and advances that pointer by 4, stores the low byte at offset -48 and clears the byte at offset -47.
- `format_string_with_callback`: Iterates through a format string pointed to by the third argument, reading bytes one at a time.
- `divide_signed_pair_with_sign_fixup`: Tests the signs of d0 and d1, negating either or both as needed so that a shared unsigned division routine receives positive operands.
- `normalize_divisor_and_divide`: Performs a 32-bit unsigned division where the divisor in d1 is first normalized by left-shifting it until its most significant bit is set, tracking the shift count.
- `frag_movea_jsr_move`: Short code fragment that copies a fixed memory address to a7, then calls another routine, then copies 20 to the stack, then calls another routine.
- `multiply_32bit_words`: Multiplies two 32-bit values taken from the data registers using 16-bit partial products, adding the two cross terms to the low-word product.
- `copy_memory_block`: Copies a block of bytes from source to destination.
- `frag_movea_move_cmp_bne_tst_moveq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to a1, then copies the memory at a0 (advancing a0) to d1, then compares d1 with the memory at a1 (advancing a1), then branches if the last result was not zero, then tests d1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `frag_bgt_moveq_rts`: Short code fragment that branches if the comparison was greater, then loads 255 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `iterate_active_object_entries`: Iterates over a table of 8-byte entries starting at offset 26160 from a4, up to a count stored at offset 10744 from a4.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `poll_break_signal_bits`: Calls SetSignal with mask 12288 and masks the returned signal bits to bits 12 and 13.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `allocate_graphics_memory`: Calls a library function at offset -42 with three arguments from the stack frame to allocate memory, returning the handle in d0.
- `allocate_graphics_memory_variant`: Calls a library function at offset -48 with three arguments from the stack frame to allocate memory, returning the handle in d0.
- `allocate_memory_with_size_adjustment`: Calls a library function at offset -66 with three arguments (the third being the second argument minus 1) to allocate memory.
- `open_file_for_reading`: Calls a library function at offset -30 with two arguments from the stack frame to open a file.
- `frag_link_tst_beq_jsr_move_movea_moveq`: Short code fragment that creates a stack frame in a5, then tests the memory at an offset from a4, then branches if the last result was zero, then calls another routine, then copies the memory at an offset from a5 to d1, then copies the memory at an offset from a4 to a6, then calls another routine, then loads 0 into d0, then removes the stack frame held in a5, then returns.
- `open_file_with_cleanup_retry`: Calls a library function at offset -84 with two arguments (the second being -2) to check for an existing resource.
- `open_file_with_simple_cleanup`: Calls a library function at offset -84 with two arguments (the second being -2) to check for an existing resource.
- `_BeginIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `_NewList`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `_CreatePort`: Obtains a slot index from an unnamed routine and, when valid, allocates a 34-byte block through a library call with flags 65537.
- `_DeletePort`: If the long field at offset 10 of the record in a2 is nonzero, calls an external routine to remove it, then marks the byte at offset 8 as 255 and sets the long at offset 20 to minus one.
- `_CreateStdIO`: Short code fragment that copies the memory at an offset from a7 to d0, then pushes the address of a fixed memory address onto the stack, then copies d0 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `_DeleteStdIO`: Short code fragment that copies the memory at an offset from a7 to d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `_CreateExtIO`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d3, then tests d2, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `_L5`: Short code fragment that copies 65537 to the stack, then copies d3 to the stack, then calls another routine, then copies d0 to a0, then copies a0 to d4, then adds 8 to a7, then branches if the last result was not zero, then jumps to another point in the code.
- `_L4`: Short code fragment that copies 5 to the memory at an offset from a0, then copies d3 to the memory at an offset from a0, then copies d2 to the memory at an offset from a0, then copies a0 to d0, then restores saved registers from the stack, then returns.
- `_DeleteExtIO`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then branches if the last result was not zero, then jumps to another point in the code.
- `_L12`: Sets a byte at an offset and sets two long-word fields to minus one, then calls another routine.
- `_Read`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `_Seek`: Library stub: loads a library base from a global variable and calls the library function at offset minus 66 of that base, returning its result to the caller.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_FindTask`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `_AllocSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `_FreeSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `_AddPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `_RemPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_BltBitMap`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `_SetRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 288 of that base, returning its result to the caller.
- `_InitBitMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `_SetPointer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### Blood 'n Bullets (1989)(Palace).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.
