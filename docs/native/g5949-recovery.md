# Game 5949 (amiga karate v1.0 (1987)(lucky-soft)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05949). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901200 top-level bytes in 56 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 9 of 9 units identical (bytes and relocations), 76 raw-word lines |
| Functions named and described | pass, 472 of 472 named (42 author symbols), 472 of 472 described (189 by rule, 202 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1689 of 1689 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 12091 of 12091 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 535569 |
| code | 41464 |
| data | 307412 |
| padding | 12659 |
| unused | 4096 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| endcli | 2 | 117 | 2 |
| echo | 2 | 117 | 2 |
| loadwb | 11 | 362 | 22 |
| icon.library | 15 | 1460 | 109 |
| diskfont.library | 13 | 830 | 67 |
| Amiga Karate v1.0 (1987)(Lucky-Soft).adf:  AMIGA KARATE | 94 | 9107 | 267 |
| Amiga Karate v1.0 (1987)(Lucky-Soft).adf:spdata | 1 | 71 | 1 |
| Amiga Karate v1.0 (1987)(Lucky-Soft).adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |

## Cases handled

- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:ata: high-entropy data file (7.84 bits/byte), classified as packed data
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:de1: SQ Data (xfd)-packed, unpacked with ancient (4641 -> 5984 bytes)
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:de3: SQ Data (xfd)-packed, unpacked with ancient (6321 -> 8048 bytes)
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:sr2: SQ Data (xfd)-packed, unpacked with ancient (32811 -> 48320 bytes)
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:sr4: SQ Data (xfd)-packed, unpacked with ancient (36920 -> 60006 bytes)
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:sr5: SQ Data (xfd)-packed, unpacked with ancient (30506 -> 60006 bytes)
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:sr6: SQ Data (xfd)-packed, unpacked with ancient (15461 -> 18432 bytes)
- amiga karate v1.0 (1987)(lucky-soft)/Amiga Karate v1.0 (1987)(Lucky-Soft).adf:part0: SQ Data (xfd)-packed, unpacked with ancient (16619 -> 21238 bytes)
- runtime segment an address: 9 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### endcli

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### echo

- `find_max_and_prepare_buffer_2`: Walks a linked list of entries starting from a global pointer at offset 356 of the structure in a2, tracking the maximum value found (initialized to 149) via each entry's count field and indexed data.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.

### loadwb

- `load_workbench_program`: Serves as the entry point for loading a program from a Workbench tool.
- `close_library_and_reply_message`: Switches to a saved stack pointer from a global variable, then calls exec.CloseLibrary on the library handle stored in a global if it is non-null.
- `frag_lea_jsr_rts`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `call_write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `call_input`: Library stub: loads its arguments and the dos library base, calls Input and returns its result to the caller.
- `call_output`: Library stub: loads its arguments and the dos library base, calls Output and returns its result to the caller.
- `call_dup_lock`: Library stub: loads its arguments and the dos library base, calls DupLock and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_create_proc`: Library stub: loads its arguments and the dos library base, calls CreateProc and returns its result to the caller.
- `start_resident_tool_process`: Finds a tool's resident tag and creates a process for it, honouring a debug switch, exchanging port messages with the workbench task, and writing an error message when the tag cannot be found or the tool cannot start.
- `compare_null_terminated_strings`: It compares two null-terminated strings character by character and returns zero when they are equal, or a positive or negative value depending on which string is larger.
- `allocate_linked_entry_chain`: It walks a singly linked list of nodes, allocating a cleared memory block for each entry and linking the blocks together by storing the next block address.
- `call_find_resident`: Library stub: loads its arguments and the exec library base, calls FindResident and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_find_task`: Library stub: loads its arguments and the exec library base, calls FindTask and returns its result to the caller.
- `call_put_msg`: Library stub: loads its arguments and the exec library base, calls PutMsg and returns its result to the caller.
- `call_get_msg`: Library stub: loads its arguments and the exec library base, calls GetMsg and returns its result to the caller.
- `call_wait_port`: Library stub: loads its arguments and the exec library base, calls WaitPort and returns its result to the caller.
- `frag_move_pea_jsr_lea_rts`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to d2, then pushes the address of the memory at an offset from a7 onto the stack, then copies d2 to the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the top of the stack to d2, then returns.
- `format_buffer_and_checksum_write`: Calls exec.RawDoFmt with a format string from a0, argument vector from a1, and a callback routine, writing formatted output into a 140-byte stack buffer.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.

### icon.library

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `increment_counter_clear_bit`: Library code that increments a 16-bit value at a specific offset from a base pointer and clears a single bit in a byte at another offset from the same pointer.
- `decrement_library_refcount`: The library code decrements a reference counter in a global structure.
- `remove_node_from_list`: Library code that checks a word at offset 32 of the structure in a6; if zero, it computes an address by subtracting a width from offset 16 and adding a height from offset 18, then calls a function through a vector at offset 34 of the structure.
- `frag_bset_moveq_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_icon_structure_fields`: Library code that stores a pointer from a0 into offset 42 and the library base from a6 into offset 34 of the structure pointed to by d0.
- `copy_two_pointers_from_table`: Library code that copies two 32-bit values from an address derived from a register into two global variables.
- `frag_move_jsr_addq_rts`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_move_jsr_lea_rts`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_2`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_movem_move_jsr_lea_rts_3`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies a0 to the stack, then copies a6 to the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies a6 to the stack, then calls another routine, then adds 4 to a7, then returns.
- `frag_movem_move_jsr_lea_rts_4`: Short code fragment that saves registers on the stack, then copies a6 to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then returns.
- `icon_library_call_782_with_a0_a6`: Pushes a0 and a6 onto the stack, calls the library routine at offset 782, then discards both saved registers and returns.
- `icon_lib_push_a0_a6_call_second_helper`: Pushes a0 and a6 onto the stack, calls a different library helper, adds eight to the stack pointer to drop them and returns.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_2`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `frag_movem_jsr_addq_rts_3`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `update_data_field`: Library code that calls another routine via a function pointer table using a passed parameter, then stores a second parameter into a memory location at an offset from the returned pointer.
- `allocate_and_initialize_icon_node_2`: Allocates a sixty-five thousand five hundred thirty-six byte block via an allocation routine, then checks if the result is null and branches to cleanup if so.
- `copy_fields_into_icon_structure`: Library code that copies 44 bytes from a source area at offset minus 74 of a6 into the structure in a2 starting at offset 96 using a byte loop.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `copy_icon_data_to_stack`: The routine copies a fixed number of bytes from a structure pointed to by the third argument into a local stack buffer, then copies several fields from the same structure into local stack slots and calls another routine with the first two arguments and a pointer to a two-word stack header.
- `open_icon_from_tag_list`: Validates an icon tag list by checking for the magic value 58128 and version 1, then allocates a 438-byte internal icon structure via a two-step setup routine.
- `open_icon_with_optional_bitmap`: Validates that the icon tag list has magic value 58128 and version 1, then allocates an internal icon structure of 438 bytes via a size-computing routine and copies it into the node at offset 66.
- `allocate_icon_node_and_bitmap_handles`: Library code that allocates two icon nodes via a node-allocation routine, storing results at offsets 18 and 22 of the structure in a3.
- `process_four_element_pointer_list`: Library code that loops up to four times, calling a function through a4 and another through d4 each iteration, storing results into successive longwords via the pointer in a3.
- `frag_moveq_bra`: Short code fragment that loads 0 into d6, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_serialize_icon_node`: Allocates a memory block of 260 bytes via tag item 104, and on success serializes icon node fields from the structure in a2 into it using tag items 78, 1262, 38, and 4, including iterating a null-terminated pointer list at offset 54 of the node.
- `serialize_icon_node_fields_2`: Serializes fields of an icon node structure in a2 by computing sizes of image data pointers at offsets 22 and 26, then conditionally serializing a pointer at offset 66 and iterating through a null-terminated list of pointers at offset 54 to write each entry's size plus one into a stack buffer.
- `serialize_icon_node_fields`: Serializes fields of an icon structure in a2 by calling a size-computation routine on the pointers at offsets 22 and 26, then conditionally processes a single string pointer at offset 50 (computing its length plus one) and a null-terminated pointer list at offset 54 (counting entries as four bytes each), invoking a callback through a3 for each allocation.
- `count_entries_and_finalize_list`: Advances a pointer in a4 by 4 through a null-terminated list while incrementing a counter stored at negative offset 8 from a6, then calls a routine through a3 with the accumulated count; on success it reloads a pointer from offset 54 of the structure in a2 and branches to continue processing.
- `process_pointer_list_and_finalize`: Library code that iterates through a null-terminated list of pointers starting at a4, calling a size-computation routine on each entry and then two callback invocations through a3.
- `iterate_linked_list_nodes`: Loops through a linked list by calling another routine with the pointer at offset 2 of each node, then calls a third routine on each non-null result.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `call_icon_cleanup_with_offset`: Saves d2, loads the second stack argument into d2 and the third into a0, then calls the routine at offset 140 of that structure with d2 pushed, restores the stack and d2, and returns.
- `allocate_and_initialize_icon_node`: Allocates a block of sixty-five thousand five hundred thirty-six bytes using a fixed tag and size, then initializes fields at offsets one hundred forty and one hundred forty-two within the allocated node.
- `decrement_and_reallocate_entry`: Pushes a constant of one hundred sixty-eight and the address in a2 onto the stack, then calls another routine with the value at offset one hundred forty of a2.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `decrement_counter_allocate_slot`: Decrements a 16-bit counter at the address in a2; if it reaches zero or below, calls another routine to reallocate, returning zero on failure; otherwise computes an offset from the decremented counter and stores two 32-bit values into a table base loaded from offset 5 of the pointer.
- `decrement_counter_and_store_pair`: The routine decrements a short counter through a pointer, computes an address from a table base and the counter, and stores two 32-bit values from registers and the stack into consecutive slots of that table.
- `allocate_validate_and_register_icon`: Allocates a sixty-five thousand five hundred thirty-six byte block using a fixed tag of ninety-four, then initializes a linked-list pointer at offset two within the structure.
- `frag_move_bra_3`: Short code fragment that copies d6 to d0, then jumps to another point in the code.
- `call_hook_and_return_zero`: Pushes a small constant and d6 onto the stack, calls a library hook through a jump table, then returns zero in d0 after restoring d2-d6 and a2.
- `icon_call_with_offset_4e`: Saves d2-d4, loads two arguments from the stack, adds 78 to the second argument, pushes both and calls a library routine, then restores registers and returns.
- `find_equals_sign_in_string_list`: Computes a checksum of a string via another routine, then iterates through a null-terminated list of strings pointed to by a2, calling a comparison routine on each; when a match is found it advances past the string length and checks for an equals-sign character (decimal 61), returning a pointer just past it or zero if none is found.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `compare_string_checksums_in_table`: Computes a checksum of the string at stack offset twenty-eight via another routine and stores the result in d5, then if the pointer at stack offset twenty-four is nonzero it calls a find routine with size one hundred twenty-four to locate an entry.
- `compare_string_against_target`: Calls another routine to compute a checksum of the string in d2, compares the result against a value in d5, and if equal calls a second routine to compare two byte strings; returns 1 on match or falls through to failure handling via a shared fragment.
- `frag_tst_beq_move_addq_bra`: Short code fragment that tests d4, then branches if the last result was zero, then copies d4 to d0, then adds 1 to d0, then copies d0 to d2, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d2, then jumps to another point in the code.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `parse_icon_definition_string`: Parses a string to extract a numeric value and copy text into a structure at offset thirty.
- `parse_decimal_from_string_offset`: Advances the pointer in a2 by five bytes, pushes three and an absolute address onto the stack along with a2, then calls another routine.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d5, then jumps to another point in the code.
- `parse_decimal_number_from_string`: Accumulates a decimal integer by repeatedly reading bytes from the string in a2, converting each via another routine, multiplying the running total by 10 and adding the digit; once all digits are consumed it compares against a global string of length 4, then calls two more routines to format or store the result.
- `validate_character_is_digit`: Checks whether the value in d1 is between 48 and 57 inclusive (ASCII digits).
- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_228`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `call_library_vector_246`: Library stub: loads a library base from a global variable and calls the library function at offset minus 246 of that base, returning its result to the caller.
- `call_library_vector_264`: Library stub: loads a library base from a global variable and calls the library function at offset minus 264 of that base, returning its result to the caller.
- `call_library_vector_30`: Library stub: loads a library base from a global variable and calls the library function at offset minus 30 of that base, returning its result to the caller.
- `call_library_vector_36`: Library stub: loads a library base from a global variable and calls the library function at offset minus 36 of that base, returning its result to the caller.
- `call_library_vector_42`: Library stub: loads a library base from a global variable and calls the library function at offset minus 42 of that base, returning its result to the caller.
- `call_library_vector_48`: Library stub: loads a library base from a global variable and calls the library function at offset minus 48 of that base, returning its result to the caller.
- `run_two_step_setup`: In the Icon.Library shared library, runs a first routine on the last two arguments and, when it returns a value, runs a second routine with that value.
- `allocate_and_initialize_node`: Library code that calls another routine to allocate a block of size 65536 bytes at offset 96.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `validate_icon_result_against_expected`: Calls another routine with three arguments taken from offsets 16, 20 and 24 of the stack frame, then compares the returned value against the argument at offset 36.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `validate_result_against_expected`: Calls another routine with three arguments taken from stack offsets 16, 20 and 24, then compares the returned value against the expected result stored at stack offset 36; if they match it branches to a success path, otherwise it returns zero.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `divide_packed_32_bit_pair`: If the divisor in d2 is not greater than 65535, it splits the 32-bit value in d1 into two 16-bit halves and divides each by the lower word of d2 using unsigned division, packing the quotients back into d0.
- `rotate_32bit_value`: The library code rotates a 32-bit value left by one bit per iteration for sixteen iterations, using a carry flag to move bits between the high and low halves.
- `multiply_32_bit_integers`: The library code computes the 32-bit product of two 32-bit registers using 16-bit partial products.
- `frag_move_bsr_rts`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies the top of the stack to d2, then returns.
- `frag_move_bsr_rts_2`: Short code fragment that copies d2 to the stack, then copies d1 to d2, then copies d0 to d1, then calls another routine, then copies d1 to d0, then copies the top of the stack to d2, then returns.
- `negate_result_on_flag`: Calls a helper for a value and negates that value when the flag the helper leaves in an address register is nonzero.
- `call_and_negate_on_flag`: Calls a helper, then returns its first result, or the negation of that result when the second result left in an address register is nonzero.
- `frag_movem_movea_lea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a3, then copies the memory at an offset from a7 to a0, then loads the address of the memory at an offset from a7 into a1, then loads the address of a location in the code into a2, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `tiny_move_rts_2`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `compute_string_checksum`: The library code iterates through a null-terminated byte string, updating a 32-bit accumulator with a decrementing 1s-complement-style pattern for each character.
- `frag_movea_move_beq_cmp_bne_subq_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 (advancing a0) to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then subtracts 1 from a0, then copies a0 to d0, then returns.
- `frag_moveq_bra_4`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_movem_move_bne_rts`: Short code fragment that copies several registers to or from memory, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_movem_tst_bne_subq_bra`: Short code fragment that copies several registers to or from memory, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then jumps to another point in the code.
- `compare_byte_strings_length`: Compares two null-terminated byte strings pointed to by the addresses loaded from stack offsets.
- `frag_moveq_bgt_rts`: Short code fragment that loads 1 into d0, then branches if the comparison was greater, then loads 255 into d0, then returns.
- `frag_movem_move_tst_beq_subq_bgt_bra`: Short code fragment that copies several registers to or from memory, then copies the memory at an offset from a7 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then subtracts 1 from d0, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_subq_bsr_rts`: Short code fragment that subtracts 1 from a0, then calls another routine, then returns.
- `frag_subq_blt_move_bne_ble_clr_bra`: Short code fragment that subtracts 1 from d0, then branches if the comparison was less, then copies the memory at a1 (advancing a1) to the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from d0, then branches if the comparison was less or equal, then clears the memory at a0 (advancing a0), then jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_addq_clr_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `conditional_library_branching`: The library code checks a parameter and, if non-zero, calls another routine and potentially calls a third routine using a value from a pointer offset.
- `walk_linked_node_list_validating`: Iterates through a linked list of nodes via the pointer at offset 12, calling another routine with each node and then with the child pointer at offset 8 multiplied by four times the byte value at offset 7; returns success when the list pointer is null or failure if any call fails.
- `frag_moveq_bra_5`: Short code fragment that loads 1 into d0, then jumps to another point in the code.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_and_size_icon_structure`: Allocates a block of 65536 bytes via another routine, then computes a row stride from the word at offset 4 of the input structure by adding 15, shifting right by 3, and masking to even; multiplies that stride by the words at offsets 6 and 8 using a multiplication routine, stores the product at offset 10 of the allocated block, and calls another routine with the result.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `allocate_icon_node_chain`: Loops to allocate icon nodes: each iteration allocates a 16-byte node via a two-step setup call with size a fixed address, links it through offset 12 of the previous node, reads a byte at offset 7 of the new node multiplied by 4 as a data size, then allocates that many bytes and copies data into it.
- `allocate_child_node_in_loop`: Stores a pointer from the stack into offset 12 of the structure in a2, then repeatedly allocates child blocks sized by four times the byte at offset 7 of each node via another routine, storing results at offset 8; continues until the next-pointer read from offset 12 is null.
- `frag_move_bra_4`: Short code fragment that copies a3 to d0, then jumps to another point in the code.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### diskfont.library

- `frag_bra`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `open_library_and_init_node`: Saves the incoming library base from d0 into global variables, then calls OpenLibrary twice through the saved base using two PC-relative name strings.
- `close_library_free_memory`: Calls CloseLibrary through the system library base stored at a global pointer, then computes an adjusted address by subtracting the word at offset 16 and adding the word at offset 18 of the current library base in a6, and calls FreeMem with that address; returns zero.
- `unload_font_segments_from_list`: Walks a linked list starting at offset 42 of the structure in a6, removing nodes whose word at offset 84 is non-positive.
- `close_library_and_free_memory`: Checks that two fields in the structure at a6 (offsets 38 and 40) are zero or non-positive, then calls CloseLibrary twice via global base pointers, frees a memory block whose size is computed from offsets 16 and 18 of the structure using FreeMem, unlinks the structure from its doubly-linked list, and returns the value stored at offset 34.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_beq_btst_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `fill_font_entry_list`: Fills a caller-supplied font entry list by iterating linked font descriptor nodes, computing each name length via null-terminator scan, copying names and metadata into output entries, then optionally opening a font file from disk to read additional entries.
- `build_font_entry_list`: Iterates a linked list of font descriptor nodes, computing each node's string length by scanning for a null terminator, then copies that many bytes one at a time into a buffer pointed to by a6 (tracked via offset -4) while decrementing a remaining-space counter in d2.
- `copy_bytes_build_font_entry`: Copies bytes one at a time from a source buffer pointed to by a1 into a destination buffer at an offset tracked in d3 relative to a base pointer stored at negative offset 4 of a6, looping back for each byte until the count in d4 is reached.
- `parse_disk_font_directory`: Checks a flag bit, then opens a font file and allocates memory for it.
- `process_disk_font_glyph_data`: Decrements a stack pointer at offset -4 of the frame by a 16-bit width value, copies that many bytes from a source buffer into the new position, then reads a 4-byte header and checks for a type-3840 record; when matched, it loops to read multiple 260-byte entries, writing 5-byte glyph descriptors (type flag, pointer, dimensions) into an output table and incrementing a glyph counter.
- `copy_bytes_with_disk_read`: Copies bytes one at a time from a source pointer into a buffer at offset -4 of the frame, incrementing a counter until it reaches a 16-bit limit in d4.
- `read_font_directory_entries`: Loops reading 260-byte directory entries from a file via a read stub, and for each entry with sufficient remaining space copies a 10-byte record (type value of 2, a long word, a word, and two bytes) into the output buffer pointed to by a2, advancing the buffer pointer and incrementing an entry counter.
- `allocate_and_return_size_or_error`: Calls another routine with the value at offset minus 8 from a6, then calls a second routine passing d5 as its argument.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `compute_font_metric_adjustment`: Reads a width value at offset 256 of the structure in a1 and subtracts a reference width from offset 4 of the structure in a0, then scales the difference by multiplying by 64 or negating and multiplying by 256 depending on sign, adding an initial bias of 32767.
- `accumulate_table_values_with_mask_2`: Loops over up to seven entries indexed by d6, subtracting values from two lookup tables (at offsets 8 and 104 in a data block) from an accumulator in d5 based on bitmask comparisons between bytes at offsets 6-7 of the structure in a0 and offsets 258-259 of the structure in a1.
- `accumulate_table_values_with_mask`: Loops over up to seven entries indexed by d6, subtracting values from two lookup tables (at offsets 8 and 104 in a data block) from accumulator d5, selecting which table to use based on bitwise-AND tests of masks in d3 and d4 against a byte at offset 259 of the structure pointed to by a1.
- `compute_scaled_value_from_table`: Multiplies d6 by 2, uses the result as an index into a table at absolute address 72, subtracts the fetched longword from d5, doubles d3, increments d6, then compares d6 against 7; if d6 is less than or equal to 7 it returns d5, otherwise it falls through to a shared exit sequence.
- `function_epilogue_14`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `load_font_from_disk`: Copies an 8-byte font filename from the argument structure, resolves its path via a slash-search helper, locks the file with read access, reads a 4-byte header containing the glyph count, allocates a buffer of count times 260 bytes, then loops over each glyph slot to load and process font data entries, updating per-glyph fields at offsets within the 260-byte records.
- `load_font_data_from_disk`: Opens a font file by locking it with access mode 1005, reads a 4-byte header containing the glyph count, allocates a buffer of count times 260 bytes, and reads the full font data into that buffer.
- `frag_clr_moveq_movea_bra`: Short code fragment that clears the memory at an offset from a6, then loads 255 into d3, then clears d7, then copies d7 to a2, then jumps to another point in the code.
- `scan_font_table_for_widest`: Iterates over all entries in the font table indexed by a2 (up to the count at offset -16 from a6), calling a sub-routine on each 260-byte entry and tracking the one with the largest returned width value stored at offset -14 from a6.
- `frag_move_jsr_ext_mulu_movea_adda_clr_a`: Short code fragment that copies a0 to the stack, then calls another routine, then copies d3 to d2, then sign-extends d2, then multiplies d2 by 260 (unsigned), then copies d2 to a0, then adds d5 to a0, then clears the memory at an offset from a0, then adds 4 to a7, then jumps to another point in the code.
- `clear_font_entry_and_release_resources`: Clears a 16-bit field at offset 256 of a 260-byte entry indexed by d3 from a table in d5, then if d3 is negative calls several subroutines to release resources (including closing files and freeing memory via library stubs) and returns the value stored at offset -4 of the frame in a6.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem_2`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `frag_movea_move_tst_bne_rts`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to the memory at a1 (advancing a1), then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then returns.
- `frag_move_movea_tst_beq_addq_bra`: Short code fragment that copies d2 to the stack, then copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d2, then tests the memory at a0, then branches if the last result was zero, then adds 1 to a0, then jumps to another point in the code.
- `frag_move_jsr_addq_rts_5`: Short code fragment that copies d2 to the stack, then copies a0 to the stack, then calls another routine, then adds 8 to a7, then copies the top of the stack to d2, then returns.
- `frag_movea_moveq_tst_beq_addq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movea_move_cmp_bne_tst_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then copies the memory at a0 to d0, then compares d0 with the memory at a1 (advancing a1), then branches if the last result was not zero, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `frag_move_subq_movea_cmp_ble_moveq_bra`: Short code fragment that copies the memory at a0 to d0, then subtracts 1 from a1, then copies a1 to a0, then compares d0 with the memory at a0, then branches if the comparison was less or equal, then loads 255 into d0, then jumps to another point in the code.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movea_move_beq_cmp_bne_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then copies the memory at a0 to d1, then branches if the last result was zero, then compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_bra`: Short code fragment that adds 1 to a0, then jumps to another point in the code.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `search_backward_for_byte_in_buffer`: Calls another routine to get a size from the buffer pointer in d3, then computes a pointer at one byte before the end of that buffer.
- `frag_subq_bra`: Short code fragment that subtracts 1 from a0, then jumps to another point in the code.
- `function_epilogue_15`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `resolve_path_separator_in_string`: Library code that takes a string pointer from the stack and calls another routine to search for byte 47 (slash), then if not found searches for byte 58 (colon).
- `function_epilogue_16`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `frag_movem_move_jsr_adda_rts`: Short code fragment that saves registers on the stack, then copies a0 to the stack, then calls another routine, then adds 12 to a7, then returns.
- `frag_move_jsr_addq_rts_6`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then returns.

### Amiga Karate v1.0 (1987)(Lucky-Soft).adf:  AMIGA KARATE

- `program_entry_open_dos_file`: Saves the stack pointer and initial registers into globals, reads the Exec base from absolute address 4, and calls FindTask; if offset 172 of the returned task structure is nonzero it restores the stack and returns immediately.
- `close_library_and_reply_message_2`: Calls exec.CloseLibrary on a library pointer stored in a global variable if it is non-null, then calls exec.Forbid followed by exec.ReplyMsg on a message pointer from another global if that is also non-null.
- `frag_lea_jsr_rts_2`: Short code fragment that loads the address of the memory at an offset from a4 into a0, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then calls another routine, then returns.
- `frag_clr_lea_move_jsr_beq_rts_2`: Short code fragment that clears a fixed memory address, then loads the address of a fixed memory address into a1, then copies 31 to d0, then calls another routine, then copies d0 to a fixed memory address, then branches if the last result was zero, then returns.
- `load_karate_data_file`: Allocates 10000 bytes of memory, opens a file using the name at offset 8 of the frame, reads and validates a magic identifier, then reads a null-terminated name string into a local buffer followed by a count.
- `read_signed_16bit_value`: Calls the byte-read routine twice, combines the first result as the low byte and the second shifted left by 8 bits as the high byte into a 16-bit value in d7.
- `read_unsigned_16bit_value`: Calls the byte-read routine twice, shifts the second result left by 8 bits and ORs it with the first to form a 16-bit unsigned value.
- `frag_clr_rts`: Short code fragment that clears a fixed memory address, then returns.
- `frag_moveq_move_rts_2`: Short code fragment that loads 99 into d0, then copies d0 to a fixed memory address, then returns.
- `decrement_counter_or_fetch_next_value`: If the countdown at a global variable is positive, decrements it and returns the stored value from another global; otherwise calls a fetch routine twice.
- `decode_huffman_bitstream_value`: Advances a global bit counter at offset 2052; when it exceeds 7 it calls a byte-read routine to refill a bit buffer stored at offset 2056 and resets the counter, returning -1 if that call yields -1.
- `refill_buffer_and_read_next_byte`: When the read pointer equals the end pointer, calls a file-read routine with two buffer pointers and a count of 10000, then resets the read pointer to the start of the buffer.
- `check_flag_and_return_pointer`: Optionally calls a helper, then, if the index provided in a parameter is in range and the table entry has its flag bit set, returns a pointer into the table; otherwise it stores an error code and returns a null pointer.
- `open_file_and_set_flags`: Finds a free file table entry, writes its flag bits from the mode argument, and opens the file with the matching access mode, storing the handle in the entry.
- `clear_status_flag_and_recurse`: Calls another routine with the first argument unchanged and the second argument modified by setting bit fifteen and clearing bits zero through eight.
- `read_with_error_handling`: Obtains a file handle and reads the requested number of bytes into the buffer.
- `validate_index_and_return_entry_pointer`: Checks whether the third argument is negative and if not calls a helper routine with the first argument to obtain a pointer, storing the result locally; if the pointer is zero it writes error code twenty-two to a global variable and returns minus one, otherwise it branches onward to further processing.
- `write_data_to_handle`: If a bit is set in a byte at a negative offset of a structure, calls another routine with three arguments, then calls another routine with three arguments using pointers from the structure, and stores the result in a negative offset of a6.
- `seek_file_with_validation`: Calls a helper to obtain a pointer, then validates that the index parameter is less than 3; if valid it seeks in the file using an offset from a table and resets the position to zero, otherwise it stores error code 22 in a global variable and returns minus one.
- `seek_and_reset_file`: Calls a seek library routine using a value from a table, records an error code if the result is minus one, and then calls a library routine to seek the handle to position zero.
- `close_file_entry`: Closes a file entry's handle unless a flag bit says not to, records an I/O error and minus one if the close fails, and clears the entry's flag byte; it returns minus one when the entry is missing.
- `delete_file_check_error`: Calls an external file-deletion function with a filename pointer passed on the stack.
- `function_epilogue_17`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_link_move_bsr_addq_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to the stack, then calls another routine, then adds 4 to a7, then removes the stack frame held in a6, then returns.
- `rename_file_with_error_handling`: Calls the Rename library function with two filename arguments pushed onto the stack; if renaming fails it retrieves the I/O error code into a global variable, stores error code 5 in another global, and returns minus one.
- `function_epilogue_18`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `frag_move_pea_jsr_addq_rts`: Short code fragment that copies 1005 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then copies d0 to a fixed memory address, then returns.
- `read_byte_from_file_handle`: Checks a global flag and calls a helper routine if set, then checks whether a file handle is available; if a buffered byte exists at a global address it clears the buffer and returns that byte, otherwise it reads one byte from the file handle.
- `frag_moveq_move_pea_jsr_lea_unlk_rts`: Short code fragment that loads 1 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies a fixed memory address to the stack, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then loads 0 into d0, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_link_tst_beq_move_clr_andi_unlk_rt`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then copies a fixed memory address to d0, then clears a fixed memory address, then copies d0 to the memory at an offset from a6, then masks d0 with 255, then removes the stack frame held in a6, then returns.
- `frag_bsr_unlk_rts`: Short code fragment that calls another routine, then removes the stack frame held in a6, then returns.
- `write_single_byte_file`: Writes a single byte argument to an output file handle after checking for error conditions.
- `frag_link_tst_beq_moveq_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests a fixed memory address, then branches if the last result was zero, then loads 255 into d0, then removes the stack frame held in a6, then returns.
- `frag_move_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address, then removes the stack frame held in a6, then returns.
- `read_file_via_dispatch`: Runs the signal check and dispatch routine when a global flag is nonzero, opens the file if its handle is zero, then reads up to 255 bytes into the buffer and writes a zero terminator after the bytes read, returning the buffer pointer.
- `write_string_to_file`: Runs the signal check and dispatch routine when a global flag is nonzero, opens the file if its handle is zero, then computes the byte count of the string argument and writes that many bytes to the file.
- `_SetIntVector`: Library stub: loads a library base from a global variable and calls the library function at offset minus 162 of that base, returning its result to the caller.
- `_AddIntServer`: Library stub: loads a library base from a global variable and calls the library function at offset minus 168 of that base, returning its result to the caller.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_FindTask`: Library stub: loads a library base from a global variable and calls the library function at offset minus 294 of that base, returning its result to the caller.
- `_SetTaskPri`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `_SetSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 306 of that base, returning its result to the caller.
- `_AllocSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 330 of that base, returning its result to the caller.
- `_FreeSignal`: Library stub: loads a library base from a global variable and calls the library function at offset minus 336 of that base, returning its result to the caller.
- `_AddPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 354 of that base, returning its result to the caller.
- `_RemPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_OpenLibrary`: Library stub: loads a library base from a global variable and calls the library function at offset minus 408 of that base, returning its result to the caller.
- `_OpenDevice`: Library stub: loads a library base from a global variable and calls the library function at offset minus 444 of that base, returning its result to the caller.
- `_DoIO`: Library stub: loads a library base from a global variable and calls the library function at offset minus 456 of that base, returning its result to the caller.
- `game_setup_open_libs_alloc_bitmaps`: Opens a library, closes the Workbench screen, raises task priority to 127, allocates a block of about an address bytes with chip memory, initializes a five-plane bitmap of 320 by 106 pixels, then loops five times storing successive pointers spaced 4240 bytes apart into a table.
- `display_error_and_cleanup`: Calls a message-display routine twice with the same arguments (value 1, the pointer at offset 8 of the frame, and three zeros), calling through a null function pointer between the two displays, then pushes zero and calls a cleanup routine to free a null pointer before returning.
- `load_form_and_decompress_sprite_data`: Opens a file via a global handle, reads and validates a 4-byte FORM header, then reads sprite dimension data from offset 20 of the parameter structure.
- `refill_buffer_and_fetch_next_byte`: When the read counter at a global variable reaches 10000, refills the buffer from the file handle by calling a read routine for 10000 bytes and resets the counter to zero, then returns the next byte from the buffer and advances the counter by one.
- `handle_game_event`: The routine is 21 instructions long but ends with an immediate return, performing no observable work on data or registers.
- `decode_form_iff_bitplanes_to_chunky`: Reads a 20-byte header from the stream and validates it as a FORM chunk by checking for the four identifier bytes, then reads a second 20-byte sub-chunk header to extract dimensions and plane count.
- `copy_bytes_from_stream_offset`: Copies a requested count of bytes one at a time from a source pointer plus a global stream offset into a destination buffer, advancing the global offset by one for each byte transferred.
- `load_pictures_and_run_animation_loop`: Sets up a stack frame, loads four picture slots by calling subroutines that decompress sprite data, stores their pointers into a global table at successive four-byte offsets, and blits each slot to the screen.
- `frag_link_jsr_andi_move_cmpi_bge_nop_un`: Short code fragment that creates a stack frame in a6, then calls another routine, then masks d0 with 255, then copies d0 to the memory at an offset from a6, then compares d0 with 90, then branches if the comparison was greater or equal, then pauses for one no-operation step, then copies the memory at an offset from a6 to d0, then removes the stack frame held in a6, then returns.
- `frag_pea_jsr_addq_rts`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then returns.
- `store_five_offsets_and_draw_digits`: Loops five times, storing the incoming value into successive four-byte slots of a global table starting at a fixed address, accumulating each stored value back into the running total, and writing the loop index plus the ASCII digit zero character to a global byte.
- `reset_sprite_and_init_animation`: Loads a global object pointer, clears the word at offset six of that object, then calls an animation setup routine passing the data area six bytes past the object start along with the object's word at offset two and two zeroed arguments.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to d0, then returns.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to d0, then returns.
- `frag_lea_move_rts_3`: Short code fragment that loads the address of a fixed memory address into a0, then copies 32 to the memory at an offset from a0, then returns.
- `frag_lea_move_rts_4`: Short code fragment that loads the address of a fixed memory address into a0, then copies a0 to a fixed memory address (2 times in a row), then copies an address to a fixed memory address, then returns.
- `initialize_bitplane_pointers_and_audio`: Builds four linked 10-byte structures in a global table, each storing a half-word count derived from a source pointer and a pointer to font data.
- `program_two_audio_channels_and_dma`: Writes channel two and three period, volume, length, and pointer registers from a0, d5, d6, and d7 into the custom chip at offset 192 onward.
- `setup_two_audio_channels_for_sample`: Configures Paula audio channels 0 and 1 with the sample pointer from a0, a half-word length stored in d7 and also saved to two global variables, volume 64, and periods 300 and 301.
- `install_four_interrupt_vectors`: Fills four interrupt vector structures with mode bytes, data pointers and handler addresses, then registers each structure for interrupt levels seven through ten by calling a shared registration routine.
- `open_read_and_close_file`: Checks the stack against a global limit and jumps to an error handler if insufficient space remains, otherwise calls a helper to open a file using the first argument, then if successful calls a second helper to read data into a buffer specified by the second and third arguments, and finally calls a third helper to close the file, returning the read result or minus one on failure.
- `handle_request_with_global_flag_check`: Checks a global flag byte and returns zero if set; otherwise it copies a pointer from a global variable into a local field, stores the argument plus 48 as a character byte at offset 2 of that structure, and dispatches to different handlers based on whether the argument equals 2, 4, 5, or 6 by calling routines with the structure pointer and additional data pointers.
- `dispatch_animation_frame_by_index`: Reads an animation index argument from offset 8 of the stack frame, loads a global data pointer into a0, and calls the frame drawing routine with different width, height, and period parameters for indices one through six.
- `accumulate_offsets_set_base_pointers`: Checks the stack pointer against a global limit and jumps to another routine if insufficient.
- `build_twelve_entry_letter_table`: Loops twelve times, writing sequential characters starting from 'a' into a global byte, then reads two longwords from indexed tables and calls a helper routine with each pair of values.
- `frag_cmpa_bcc_jmp_moveq_rts`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code, then loads 0 into d0, then returns.
- `clear_first_sound_and_play_sample`: Checks the stack limit against a global boundary and jumps to an error handler if exceeded, otherwise loads the first global sound pointer, clears the word at offset six of that structure, then calls the audio channel routine with the structure address plus six, its word at offset two, and two zero arguments.
- `frag_cmpa_bcc_jmp_moveq_rts_2`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code, then loads 0 into d0, then returns.
- `check_stack_and_jump_to_handler`: Compares the stack pointer against a global limit value and conditionally branches forward if there is sufficient space, otherwise jumps unconditionally to an address loaded from zero, providing no further logic of its own.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_cmpa_bcc_jmp_moveq_rts_3`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code, then loads 0 into d0, then returns.
- `select_sound_slot_and_play`: Checks the stack limit, obtains a random value masked to two bits as a sound slot index, optionally adds three when a parameter byte is nonzero, indexes into a pointer table of sound structures, clears word at offset six of the chosen structure, then calls the audio routine with that structure plus six, its word at offset two, and a flag of one.
- `clear_second_sound_channel_and_play`: Checks the stack limit against a global boundary, loads the second global sound pointer, clears the word at offset six of that structure, calls the audio channel routine with the structure plus six, its word at offset two, and two zero arguments, then returns zero in d0.
- `pick_random_sound_slot_and_play`: Checks the stack limit, obtains a random value masked to two bits, adds six or eight depending on whether a parameter byte is nonzero, indexes into a sound pointer table with that combined index, clears the chosen structure's word at offset six, then calls another routine passing the data pointer from offset two of the structure, the computed index, and a flag of one.
- `frag_cmpa_bcc_jmp`: Short code fragment that compares a7 with a fixed memory address, then branches if the carry flag is clear, then jumps to another point in the code.
- `advance_pseudo_random_and_scale`: Reads a 16-bit seed from a global variable, computes a new seed using the formula (seed shifted left by eight masked to ten) times four minus the original seed times three plus one, stores it back, and if nonzero divides 65535 by the span between two arguments to produce a scaled offset added to the first argument before returning.
- `select_animation_frame_pointer`: Tests flag bits in the first argument and a byte at offset eighteen of a table entry indexed by the second argument to choose among frame indices one, two, or three, stores a pointer to one of three global frame tables through the third argument, and when the second argument is zero writes the chosen index plus fifteen to a byte in a global variable.
- `_BltBitMap`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then returns.
- `_LoadRGB4`: Library stub: loads a library base from a global variable and calls the library function at offset minus 192 of that base, returning its result to the caller.
- `_InitRastPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_InitVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 204 of that base, returning its result to the caller.
- `_MrgCop`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_MakeVPort`: Library stub: loads a library base from a global variable and calls the library function at offset minus 216 of that base, returning its result to the caller.
- `_LoadView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 222 of that base, returning its result to the caller.
- `_WaitBlit`: Library stub: loads a library base from a global variable and calls the library function at offset minus 228 of that base, returning its result to the caller.
- `_WaitTOF`: Library stub: loads a library base from a global variable and calls the library function at offset minus 270 of that base, returning its result to the caller.
- `_QBlit`: Library stub: loads a library base from a global variable and calls the library function at offset minus 276 of that base, returning its result to the caller.
- `_BltClear`: Library stub: loads a library base from a global variable and calls the library function at offset minus 300 of that base, returning its result to the caller.
- `_InitView`: Library stub: loads a library base from a global variable and calls the library function at offset minus 360 of that base, returning its result to the caller.
- `_InitBitMap`: Library stub: loads a library base from a global variable and calls the library function at offset minus 390 of that base, returning its result to the caller.
- `blit_masked_glyph_into_bitplanes`: Allocates two bitplane pointer buffers on first call by invoking two allocation routines and adding 8 to each result.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `load_palette_with_zero_index`: Pushes a zero value onto the stack and calls the palette-loading routine to load thirty-two colors starting at color index zero, then cleans up the stack and returns.
- `push_zero_and_call_subroutine`: Pushes a zero longword onto the stack, calls another subroutine via branch-to-subroutine, then discards the pushed argument by adding 4 to the stack pointer and returns.
- `wait_tof_load_colors_twice`: Waits for vertical blank, loads thirty-two colors from the palette pointer passed on the stack, toggles bit zero of a global flag, looks up a table entry using the current frame counter and copies a longword from offset four of the found entry into offset twenty of a global structure, then repeats the entire sequence once more before returning.
- `decrement_matching_nibbles_in_table`: Loops a counter from 15 down to 1, scanning 32 words of a global table and subtracting 1, 16, or 256 from each word whose low nibble, middle nibble, or high nibble equals the current counter value.
- `clear_table_and_accumulate_nibble_counts`: Zeroes 32 words of a global table, then for each counter from 15 down to 1 scans 32 words of the passed table and adds 1, 16 or 256 to the corresponding global word when its low, middle or high nibble is at least the counter value.
- `count_nibbles_above_threshold`: Scans 32 words of the passed table and, for each word whose low, middle or high nibble exceeds the threshold argument from offset 12 of the stack frame, adds 1, 16 or 256 respectively to the corresponding global table word.
- `frag_link_tst_beq_jsr_subq_bra_unlk_rts`: Short code fragment that creates a stack frame in a6, then tests the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then subtracts 1 from the memory at an offset from a6, then jumps to another point in the code, then removes the stack frame held in a6, then returns.
- `clear_32_word_global_table`: Zeroes 32 consecutive words of a global table by looping an index from 0 to 31, writing zero to each word at twice the index offset.
- `build_double_buffer_view_and_bitmaps`: Opens graphics.library, initializes a view, rastport, and viewport at 320 by 200 resolution, then loops twice to create two double-plane bitmaps of five planes each, filling their plane pointers from the argument pointer which is advanced by 8000 bytes per plane.
- `wait_blit_load_view_set_play`: Waits for blit completion, loads a view from a global variable, waits for time-of-flight, then copies a longword from offset 4 of the structure pointed to by one global into offset 20 of the structure pointed to by another global.
- `load_view_and_reset_state`: Waits for blitter, loads a view from a global descriptor, then waits for time-of-flight.
- `clear_bitmap_planes_with_bltclear`: Loops over two bitmaps, each with five planes, calling _BltClear on each plane pointer for 8000 bytes with flag zero, then waits for the blitter to finish via _WaitBlit and returns.
- `clear_five_bitmap_planes_and_wait`: Loops five times, calling a lookup routine with a byte argument to get a base pointer into a table at offset 1024, then clears 8000 bytes at each of the five plane pointers (offset by four bytes per iteration) using the blitter, and waits for the blitter to finish.
- `frag_move_moveq_jsr_movea_adda_rts`: Short code fragment that copies a fixed memory address to d0, then loads 44 into d1, then calls another routine, then copies d0 to a0, then adds 970 to a0, then copies a0 to d0, then returns.
- `blit_full_screen_bitmap_and_wait`: Calls the blit function to copy a 320 by 200 pixel bitmap from one global source pointer to another global destination pointer with minterm zero and maxterm all-ones, then checks whether the result equals five; if not, it displays an error message via another routine.
- `blit_bitmap_region_and_wait`: Looks up a base pointer from a global long via an allocation helper, adds a fixed offset to get the source address, then calls _BltBitMap to blit a 320-by-106 region with dimensions 94 wide and 192 tall.
- `blit_screen_with_error_check`: Calls an indirect routine to obtain a value, then performs a bitmapped blit of a 320 by 106 pixel region with specific dimensions and colors from a source offset into a destination bitmap.
- `load_and_show_screen_by_index`: Loads a screen file for the given index, displays it with index-specific setup for indices 1 and 3, then waits 150 frames via time-of-flight if the index matches the previously stored one.
- `blit_screen_with_inverted_check`: Reads a global variable, flips bit 0 to select one of two bitmap sources by calling an indirect lookup routine twice with offsets added from a base address, then performs a blit of a 36 by 80 pixel region (24 words wide) between the two resolved bitmaps using complement and copy minterms, and waits for the blit to complete.
- `multiply_signed_integers`: Calculates the product of two signed 16-bit integers using multiple 16-bit multiplication and addition steps to produce a 32-bit result in d0; it handles sign conversion by negating operands when negative and applies sign correction on the final result before returning.
- `_Open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `_Close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `_Read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `_Write`: Library stub: loads its arguments and the dos library base, calls Write and returns its result to the caller.
- `_Seek`: Library stub: loads its arguments and the dos library base, calls Seek and returns its result to the caller.
- `_DeleteFile`: Library stub: loads its arguments and the dos library base, calls DeleteFile and returns its result to the caller.
- `_Rename`: Library stub: loads its arguments and the dos library base, calls Rename and returns its result to the caller.
- `_IoErr`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `check_signal_and_dispatch`: Calls another routine and, if the result masked with 12288 is non-zero, checks a global variable and calls another routine with either 67 or 68, then calls another routine with 10, and finally loops from 0 up to a global count to call another routine with each index.
- `frag_link_clr_movea_adda_move_tst_beq_a`: Short code fragment that creates a stack frame in a6, then clears the memory at an offset from a6, then copies the memory at an offset from a6 to a0, then adds the memory at an offset from a6 to a0, then copies the memory at a0 to d0, then tests d0, then branches if the last result was zero, then adds 1 to the memory at an offset from a6, then jumps to another point in the code.
- `function_epilogue_19`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `store_selected_menu_value`: Reads a global byte, subtracts one and shifts right by two to produce an index.
- `insert_sorted_highscore_entry`: Scans eight high-score records for the first whose score is below the given value, shifts lower records down by sixteen bytes each in a byte-copy loop of sixteen iterations, stores the new score and name pointer into the vacated slot, calls a helper routine with the slot address, and returns zero.
- `enter_high_score_name`: Displays score-related text strings on screen, initializes an 8-character name buffer with spaces, then enters a loop that reads two joystick ports to navigate a cursor across a character grid (two sets of characters selected by a shift flag), appending chosen characters to the name buffer and waiting eight frames per keypress.
- `draw_high_score_entry_panels`: Waits for vertical blank, draws four text strings at fixed screen positions using the string rendering routine, then computes a horizontal position from a value at offset 8 of the frame struct multiplied by 8 plus 108, calls another routine with the value at offset 12 and that computed position to obtain a result, adds 150 to it, and draws one more string at the resulting coordinate.
- `display_master_warriors_table`: Clears a buffer, draws the master warriors score table with names, grades and scores by iterating eight entries from a global table, then waits six hundred frames via time-of-flight calls before restoring the display and returning.
- `draw_grade_belt_congratulation_screen`: Reads a belt index from a global byte by subtracting 1 and shifting right by 2, clamps it to a maximum of 6, and stores the corresponding belt word from a lookup table into a global variable.
- `frag_link_move_movea_adda_unlk_rts`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then copies d0 to a fixed memory address, then copies d0 to a0, then adds 8200 to a0, then copies a0 to d0, then removes the stack frame held in a6, then returns.
- `set_digit_char_and_init_text_cursor`: Adds 48 to the argument to convert it to an ASCII digit, stores the result in a global byte, then calls a text setup routine with that byte and a saved pointer.
- `advance_frame_counter_and_reload_anim`: Compares the frame counter at a global long with 10; if equal it clears the counter and sets the animation pointer to a base pointer plus 4, then calls the animation loader with 4000 and the pointer, stores the result, calls the frame update routine, and increments the counter.
- `step_animation_frame_and_trigger_sound`: Reads the frame index word; when it reaches 31 it increments a loop counter word instead of advancing, otherwise it calls the frame advance, plays a sound with volume 15 minus the index when below 16, reloads the animation pointer when the index exceeds 11, then increments the index.
- `frag_lea_clr_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then clears the memory at an offset from a0 (2 times in a row), then copies 12 to the memory at an offset from a0, then clears a fixed memory address, then returns.
- `program_two_audio_channels_dma`: Takes a sample pointer, length, volume, period, and DMA parameters from the stack frame, halves the length, stores it and the pointer into a global data block and three global variables, then tail-calls a routine that programs two audio channels with those values and configures DMA for playback.
- `start_audio_channel_zero_or_one`: Checks a mute flag, then programs AUD0 or AUD1 length, pointer, period and volume registers based on parameters, enables the matching DMA channel via DMACON, and stores the length in a per-channel active word.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_tst_beq_move_clr_bra`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies 1 to the memory at an offset from a0, then clears the memory at a1, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies 1 to the memory at an offset from a0, then copies 128 to the memory at an offset from a0, then returns.
- `frag_tst_beq_move_clr_bra_2`: Short code fragment that tests the memory at a1, then branches if the last result was zero, then copies 1 to the memory at an offset from a0, then clears the memory at a1, then jumps to another point in the code.
- `frag_move_rts_2`: Short code fragment that copies 2 to the memory at an offset from a0, then copies 256 to the memory at an offset from a0, then returns.
- `frag_move_lea_movea_rts`: Short code fragment that copies a2 to d0, then loads the address of a fixed memory address into a2, then copies the memory at an offset from a2 to the memory at an offset from a0 (2 times in a row), then copies d0 to a2, then copies 255 to the memory at an offset from a0, then copies 512 to the memory at an offset from a0, then returns.
- `advance_animation_pointer_and_store_frame`: Swaps a2 with the pointer at a1, compares it to a global value, optionally increments a counter, checks for a magic value, writes frame values to offsets 216, 200, 208, 212, 158 and 156 of the structure in a0, updates globals, and restores a2.
- `_NewList`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to the memory at a0, then adds 4 to the memory at a0, then clears the memory at an offset from a0, then copies a0 to the memory at an offset from a0, then returns.
- `open_input_device_and_send_request`: Clears two global variables, allocates an IO request via a system call and stores its pointer in a global, then opens the input device using that request as the IORequest structure, setting the command word at offset 28 to 9 and the data pointer at offset 40 to a global buffer before sending the request synchronously.
- `return_constant_8`: Returns the constant an address in d0 to the caller without any other effect.
- `_L10`: The routine allocates a signal bit and a memory block, initializes fields in the block with parameters and the current task pointer, and either initializes a message list or adds the port to a global list.
- `_L16`: Removes the block from a global list when its stored pointer is non-zero, sets a status byte to 255 and a longword to all ones, frees the signal bit recorded in the block, then frees the 34-byte memory block.
- `_L7_2`: Allocates a cleared 48-byte block, marks it with type code 5 and a zero flag, and stores the argument in it.
- `_L11_2`: Marks byte 8 of the passed structure as 255, sets the two longwords at offsets 20 and 24 to minus one, then releases the 48-byte block pointed to by the structure via a memory-free call.
- `init_fourteen_slots_with_sentinel`: Calls a setup routine with the argument from the stack frame, stores that argument into a global variable, then loops fourteen times calling a lookup routine with index thirty and writing negative one as a word into offsets twenty and twenty-four of each returned entry.
- `update_sprite_record_position`: Computes a sprite record address by multiplying an index by 4 then by 20.
- `set_sprite_absolute_and_animate`: Calls a position updater in absolute mode (last argument zero), stores the frame byte at offset 22 of the 30-byte sprite record indexed by the actor number, and when the animation index at offset 20 differs from the new value reloads the image pointer and dimensions from a pointer table and calls a blitter setup routine.
- `set_sprite_relative_and_animate`: Calls a position updater in relative mode (last argument one), stores the returned frame byte at offset 22 of the 30-byte sprite record, and reloads animation data from a pointer table when either the animation index changes or the frame byte exceeds 127.
- `update_actor_animation_and_position`: Calls a position updater in relative mode, stores the returned frame byte at offset 22 of the 30-byte sprite record, and reloads animation data from a pointer table when the animation index changes or the frame exceeds 127.
- `dispatch_actor_sound_by_state`: Rejects actor indices greater than one, checks the state word at offset eighteen against a list of ten specific values, and if matched calls a sound routine with channel sixty-six or sixty-seven depending on whether the state equals thirteen, otherwise calls a simpler routine with just the actor index plus ten.
- `frag_link_move_muls_movea_adda_moveq_un`: Short code fragment that creates a stack frame in a6, then copies the memory at an offset from a6 to d0, then multiplies d0 by 30 (signed), then copies d0 to a0, then adds 4 to a0, then loads 255 into d0, then copies d0 to the memory at an offset from a0 (2 times in a row), then removes the stack frame held in a6, then returns.
- `advance_frame_counter_and_blit_background`: Calls a setup routine, increments a frame counter word, and triggers sound effects when the counter reaches four and a key global equals fifty-one or fifty-three.
- `initialize_sprite_slots_in_loop_2`: Loops from counter two down to one, allocating a thirty-byte structure each iteration via an allocation call.
- `initialize_sprite_slots_in_loop`: Loops from counter 3 to 12, allocating a structure of size 30 bytes each iteration via an allocation call.
- `function_epilogue_20`: Function exit sequence shared or jumped to by a routine: puts the result in d0, removes the stack frame with unlk, then returns to the caller.
- `resolve_two_offsets_and_compare`: Converts two arguments through a lookup function with size parameter 30, adds a fixed offset to each resulting pointer, then calls a comparison routine passing both pointers and the original first argument.
- `relocate_twelve_pointers_and_copy_tables`: Stores the base pointer from the argument into a global, adds twelve successive offsets to it updating a pointer table, then copies 23 bytes and 17 bytes from source tables into relocated memory and returns the end pointer.
- `setup_blitter_sprite_for_animation_frame`: Reads sprite dimensions and frame index from the object, looks up width/height and image pointer tables, then programs the blitter registers to copy the sprite data and waits for each blit to finish.
- `check_hit_and_place_impact_sprite`: Computes attacker screen coordinates by summing offsets 10, 16, and 26 of the first structure and storing them in two globals, then computes defender screen coordinates similarly from the second structure.
- `play_impact_sound_for_sprite_slot`: Checks a global lock byte; if it is zero, reads a slot index from offset 8 of the frame struct, tests a flag in a table indexed by that slot, and selects one of two sound handler routines based on whether the flag is set.
- `copy_and_or_bitplane_rows`: Reads source and destination pointers plus width and height from the structure pointed to by d0, copies the first row of words to a scratch area, then ORs three further rows into it using nested dbra loops.
- `blit_sprite_with_copper_wait`: Computes sprite tile layout from a descriptor structure, programs Custom blitter registers (control, modulo, pointers, size) for a multi-pass blit with copper DMA wait synchronization between passes, and loops through up to three blit iterations using a counter in register d3.
- `compute_sprite_tile_layout`: Reads a descriptor from a1, computes tile offsets and dimensions from d2, stores derived values into global variables and fields of the structure in a3 (offsets 64, 66, 76), then loops waiting on a status bit at offset 2 of a3 while writing layout parameters into the sprite structure.
- `compute_frame_layout_and_fill_fields`: Computes a frame layout from a descriptor structure in a1 (reading fields at offsets 0, 4, 12, 14, and 23) and stores derived dimensions into a display structure in a3 at offsets 62 through 150, including width, height, scroll position, and color registers.
- `frag_move_movem_unlk_rts`: Short code fragment that copies 65535 to the memory at an offset from a3, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `initialize_frame_and_compute_layout`: Computes a frame layout size from a global dimension and a parameter at offset 14 of the structure in a1, stores it into offsets 98 and 100 of the structure in a3, calculates a bitmap address into a global variable, then conditionally sets word values at offsets 150 and 152 of the a3 structure before branching to another routine.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_rts`: Short code fragment that loads 0 into d0, then copies d0 to a fixed memory address (3 times in a row), then returns.
- `read_two_joystick_ports_combine`: Reads CIAA_PRA shifted right by one and JOY1DAT for the first port pair, then reads CIAA_PRA and JOY0DAT for the second port pair, passing each pair through a shared decode routine that stores results into two global words, and returns the first word plus the second word shifted left by eight.
- `build_input_flag_word`: Reads two parameter bytes from the stack frame, tests individual bits (bit 6 of the first, bits 1 and 9 of the second) and sets corresponding flag bits in a local word.
- `initialize_match_state_variables`: Calls two setup routines, stores 200 into a global word, clears several global bytes and sets one to 1, then calls another routine with the address of a global byte.
- `frag_link_movem_move_lea_bra`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to d1, then copies the memory at an offset from a6 to d2, then copies the memory at an offset from a6 to d3, then copies the memory at an offset from a6 to d4, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `draw_text_with_wrap_offset`: Reads four long-word arguments from the stack frame, then adds 10000 to the third argument if it is below that threshold and advances a string pointer by one byte; otherwise subtracts 8 from the first argument.
- `render_string_with_cursor_wrap`: Reads bytes from the string in a0, calls the sprite data routine for each non-zero byte, advances d0 by 8 and wraps to the next line by adding 9 to d1 when d0 exceeds 312, returning when a zero byte is found.
- `select_sprite_data_and_copy_planes`: Selects a sprite data table pointer in a2 by comparing d2 against constants 40, 41, 38, 60, 61 and 32, computes a byte offset from d0 and d1 into a memory block via a slot allocator call, loads five plane pointers from the returned record, then calls a masked-plane copy routine with the selected source data.
- `render_character_glyph`: Selects a character glyph bitmap address from a table based on an input value at offset 16, calculates the source bitmap coordinates using offsets 8 and 12, retrieves five plane base addresses, and copies masked bytes to multiple bit planes via a helper routine.
- `copy_masked_bytes_to_five_planes`: For each of d0+1 rows, reads up to five bytes from a0 selecting which ones to use based on bits 0 through 4 of d6, writes the selected or zeroed values to five separate plane pointers (a1 through a5) at offset d7, advances a0 by one and d7 by forty each iteration, then loops via dbra.
- `_CloseWorkBench`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `_AutoRequest`: Saves d2-d3 and a2-a3-a6, copies six longword arguments from the stack into a0-a3 and d0-d3, jumps through the library base at offset minus 348, then restores the registers and returns.
- `close_active_handles`: Loops over a table of six-byte entries up to a global count, closing each entry that is non-zero and does not have flag bit four set, then calls another routine with its original parameters.
- `process_bit_table_and_resolve_pointers`: Loops 256 times over a table of bytes, performing an eight-bit left rotation on each byte using shift-left and rotate-right-through-extend.
- `blit_tile_rows_through_palette_lookup`: For a tile index below 3, selects a buffer at offset index times 2400 from a global pointer table.
- `blit_sprite_to_screen`: Saves all registers, waits for the blitter to finish, then computes a destination pointer by dereferencing a global address plus an offset of 4000.
- `blit_bitmap_with_mask_loop`: Saves registers, calls a helper to obtain a base address, then computes source and destination offsets from structure fields at offsets 8 through 18.
- `frag_link_movem_move_bsr_unlk_rts`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to d0, then calls another routine, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `toggle_sound_and_play_twice`: If a global flag byte is clear, reads a byte from one global variable, doubles it to index into a word table, adds a byte from another global to that word entry and stores the sum back.
- `decompress_four_plane_tile_data`: Calls a routine to get a base pointer, then for four planes copies a run-length encoded byte stream into memory at an offset, expanding escape bytes (255) into word offsets, and returns the advanced source pointer aligned to even.
- `install_level_five_interrupt_server`: Writes fields of an interrupt server node at absolute addresses 8 through 18, setting a priority byte to 2 and another byte to 127, then stores pointers and the routine's own address into subsequent longword fields.
- `run_options_menu_state`: Clears globals, initializes menu state variables, loads sprite data for options, and enters a loop reading joystick input to navigate between four selectable items with wrapping.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `jump_to_toggle_flag_and_call_routine`: Jump stub: passes control straight on to toggle_flag_and_call_routine.
- `frag_move_bra_5`: Short code fragment that copies 1 to the memory at an offset from a6, then jumps to another point in the code.
- `cycle_phase_and_render_frame`: Increments a global byte at d15 offset 136 wrapping it at 2, and when it exceeds 2 resets it to zero then calls another routine with arguments 1 and 2 before branching onward.
- `frag_move_eori_moveq_bsr_addq_bra`: Short code fragment that copies a fixed memory address to d0, then exclusive-ors 1 into d0, then copies d0 to a fixed memory address, then loads 2 into d0, then copies d0 to the stack (2 times in a row), then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `toggle_flag_and_call_routine`: Toggles the byte at global address a fixed address by XOR-ing it with 1, pushes constants 3 and 2 onto the stack and calls another routine, then cleans up 8 bytes of stack.
- `run_frame_state_machine`: Increments a 16-bit counter at offset -12 of the stack frame in a6 each iteration and resets it along with six local bytes when an input byte at offset -13 equals '@' or the counter reaches 2000.
- `render_status_bar_with_switch`: Calls a text-rendering routine with a local buffer and fixed dimensions, clears a byte at offset -2 of the frame, then reads a byte from offset 11 and uses it as an index into a four-way jump table (values 0 through 3) to select one of four rendering paths.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_pea_jsr_lea_bra`: Short code fragment that loads 10 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then pushes the address of a fixed memory address onto the stack, then calls copy_bytes_counted, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_move_cmpi_bls_subq_bne_lea_bra`: Short code fragment that copies a fixed memory address to d0, then compares d0 with 0, then branches if the comparison was lower or same (unsigned), then subtracts 1 from d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_moveq_move_pea_jsr_bra`: Short code fragment that loads the address of a fixed memory address into a0, then loads 9 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies a0 to the stack, then calls copy_bytes_counted, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_move_tst_bne_lea_bra`: Short code fragment that copies a fixed memory address to d0, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `frag_lea_moveq_move_pea_jsr_bra_2`: Short code fragment that loads the address of a fixed memory address into a0, then loads 11 into d0, then copies d0 to the stack, then pushes the address of the memory at an offset from a6 onto the stack, then copies a0 to the stack, then calls copy_bytes_counted, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_move_tst_bne_lea_bra_2`: Short code fragment that copies a fixed memory address to d0, then tests d0, then branches if the last result was not zero, then loads the address of a fixed memory address into a0, then jumps to another point in the code.
- `render_game_text_and_blt_bitmaps`: Copies a byte string from a global table into a local buffer via a handler call, formats a numeric value with a decimal separator character, then computes two source and destination addresses by indexing into a global table with alternating bit-flip selection.
- `initialize_player_slots_and_clear_state`: Clears the slot counter at a global byte, then for each slot below the limit sets flag bytes in several player tables to one, zeroes a word, calls the slot allocator with type three, marks the returned record fields with value one and six, and increments the counter.
- `run_match_setup_and_input_loop`: Initializes match state by clearing global counters, toggling a flag byte, and calling a setup routine, then builds a list of up to three fighter entries by reading from a selection table and drawing each via sprite placement.
- `format_word_as_decimal_string`: Converts the 16-bit value in the first argument to decimal digits in the buffer pointed to by the second argument, dividing by successive powers of ten, suppressing leading zeros, and writing a terminating null byte.
- `parse_decimal_string_backwards`: Calls a length routine twice on the string argument, then walks backwards from its end accumulating digit characters into a decimal value in d0 by multiplying each digit's place value by an increasing power of ten.
- `copy_bytes_counted`: Copies a count of bytes from the source pointer at offset 8 to the destination pointer at offset 12, decrementing the count in d0 until it wraps, then restores a0-a1 and returns.
- `append_two_strings`: Copies the first string argument byte by byte into the destination pointer until a null terminator is written, then decrements the destination pointer by one to overwrite that null and copies the second string argument in the same manner, restoring registers a0-a2 before returning.
- `fill_memory_with_byte_count`: Writes the byte value from the third argument into successive bytes of the buffer pointed to by the first argument, decrementing the count from the second argument each iteration via dbra until it reaches minus one, then restores d1/a0 and returns.
- `frag_link_movem_movea_moveq_addq_tst_bn`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to a0, then loads 255 into d0, then adds 1 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `search_string_in_data_block`: Reads a length byte from the first parameter, searches for a substring within a data block using two helper routines, and loops incrementing a pointer until a match is found or the search returns negative one.
- `frag_movea_suba_move_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then subtracts a0 from a1, then copies a1 to d0, then restores saved registers from the stack, then removes the stack frame held in a6, then returns.
- `compare_memory_blocks`: Compares bytes from two memory locations pointed to by parameters at offsets 8 and 12 of the stack frame, up to a count given at offset 16.
- `frag_link_movem_movea_moveq_cmp_beq_tst`: Short code fragment that creates a stack frame in a6, then saves registers on the stack, then copies the memory at an offset from a6 to a0, then loads 0 into d0, then compares d1 with the memory at a0, then branches if the last result was zero, then tests the memory at a0 (advancing a0), then branches if the last result was zero, then adds 1 to d0, then jumps to another point in the code.
- `function_epilogue_21`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `init_intuition_request`: Opens the intuition library, stores the handle in a global variable, and performs an auto request with fixed dimensions.
- `tiny_addq_moveq_rts`: Small routine of 3 instructions that adds 1 to (a1), then loads 0 into d0, then returns.
- `reset_ten_slots_and_init_display`: Loops ten times calling another routine with each index value, then reads a byte from a table indexed by a global variable and passes it to another routine.
- `update_fighter_state_and_animation`: Checks busy and input flags for the current fighter, advances animation frame counters with wraparound at 6 or 7 depending on parity, decrements a sequence counter and triggers sound and delay calls via subroutines, then scans a table of active fighters to select the next one; returns minus one when a sequence finishes.
- `update_character_action_timers`: Loops over character slots from a starting index up to a passed limit, decrementing active action counters for occupied slots and calling two subroutines to pick a new action byte for idle slots.
- `frag_jsr_tst_beq_moveq_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was zero, then loads 0 into d0, then returns.
- `frag_bsr_rts`: Short code fragment that calls another routine (2 times in a row), then returns.
- `init_player_heights_and_offsets`: Loops over eight player slots, computing a height value via multiplication by 38 and adding 32 to store it in a table entry.
- `update_player_positions_and_bounce`: Loops over active player slots from index 1 up to a global count, selecting a character code of 50 or 43 based on a slot-active flag and zeroing velocity when bit 2 of a status byte is set.
- `spawn_players_by_difficulty`: Chooses a spawn count from the difficulty byte by comparing it against thresholds of eight and twenty to select seven, nine, or twelve.
- `find_max_high_score_entry`: Calls a setup routine, then loops over score table entries indexed by a byte counter, inserting each entry's word value and player index into the high-score table via another routine.
- `wait_for_space_key_toggle`: Toggles bit 0 of a global flag byte, then calls another routine with arguments (32, 150, address of a string table entry, 2) to display the text "PRESS THE SPACE BAR TO CONTINUE". It then polls a keyboard input byte masked with 127 in a loop until it equals 32 (the space bar), and toggles bit 0 of the global flag back before returning.
- `display_round_result_screen`: Toggles a display flag, waits ten iterations via a delay call, then either loads a view or advances a screen index depending on the flag.
- `apply_damage_and_redraw_health`: Subtracts a damage value from a 16-bit health word in a global table indexed by a fighter parameter, clamps it to zero and marks the fighter defeated when health reaches zero or below.
- `blink_fighter_health_bar_twice`: Loops twice over a counter at frame offset -1, each iteration reading a byte from a global table indexed by a selected fighter number and calling a two-digit-number drawing routine with palette values 25 or 8.
- `draw_two_digit_number_at_position`: Initializes a two-byte buffer with ASCII zero characters, then selects an offset based on whether the value at stack offset 8 is less than or equal to 9.
- `advance_fighter_state_machine`: Advances a fighter's animation and attack state by reading bytes from its script pointer, updating position via a relative-mode position updater, managing frame counters at offset 9 of the 30-byte sprite record, selecting animation frames through a table lookup, playing sounds on two channels, and writing status bytes back into the fighter structure while returning a status flag.
- `resolve_fighter_matchup_result`: Takes two fighter indices scaled by 80 bytes into a structure table, reads each fighter's position word and a facing or state flag at offset 18, then determines a four-way matchup category from the combination of both flags and which position is larger.
- `compute_signed_magnitude_division`: Divides two register inputs by a restoring division loop over 32 bit iterations on their magnitudes, giving the quotient the sign of the xor of the inputs.
- `draw_animation_frames_with_stepping`: Adjusts a frame count parameter at offset 16 by adding 3, then branches based on the value at offset 24: if zero it loops drawing two frames per iteration while advancing the source pointer by 8 and decrementing the count by 8 until negative; if 3 or other values it calls a helper routine with a fixed count of 4 or 3 respectively.
- `draw_repeated_animation_frames`: Computes a frame count by dividing the argument at offset 16 by 5 via a called routine, returns zero if the count is zero, otherwise repeatedly calls the blit routine advancing the source pointer by 5 bytes each iteration until all frames are drawn.
- `lookup_object_type_in_table`: Searches a null-terminated byte table starting at a global address for a match against the type byte in d1, and when found stores the index into a global variable and advances a pointer through a linked offset chain to return the resolved data address in d0.
- `swap_byte_in_global_table`: Reads the byte from a global table at the index given in the second argument, compares it to the first argument, and if they differ scans forward through the table to find the entry equal to the first argument, then swaps the two bytes in the table before restoring registers and returning.
- `mask_blit_columns_with_pattern`: Uses a pattern table indexed by color and row to AND-mask five consecutive byte pairs spaced 40 bytes apart in the destination bitmap pointed to by the first argument, looping four rows with dbra.
- `blit_masked_sprite_pair_to_bitmap`: Calls a lookup routine twice with a toggle flip between calls to get source and destination bitmap pointers, computes a blitter offset from x and y arguments by multiplying y by forty, programs the BltCon0 and BltCon1 registers with mask value 4042, sets modulo registers, then calls a blit helper twice to draw two masked sprites.
- `init_sprite_control_block`: Stores two PC-relative pointers and per-sprite fields into the control block at a3, then waits on bit 6 of the status word at offset 2 while decrementing d3 and advancing a0 in a loop.
- `frag_movea_jsr_move`: Short code fragment that copies a fixed memory address to a7, then calls another routine, then copies 20 to the stack, then calls another routine.

### Amiga Karate v1.0 (1987)(Lucky-Soft).adf:spdata

- `copy_byte_via_a6_pointer`: Reads a single byte from the address held in register A6 and writes it back to the same address, performing a self-copy of one byte through the pointer.

### Amiga Karate v1.0 (1987)(Lucky-Soft).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_movem_movea_jsr_moveq_rts`: Short code fragment that saves registers on the stack, then copies a1 to a2, then copies an address to a0, then copies the memory at an offset from a2 to a1, then copies the memory at an offset from a2 to a2, then calls the routine whose address is in a2, then restores saved registers from the stack, then loads 0 into d0, then returns.
