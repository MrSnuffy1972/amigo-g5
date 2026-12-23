# Game 2665 (alternate reality - the city (1988)(electronic arts)): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/02665). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901184 top-level bytes in 104 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 12 of 12 units identical (bytes and relocations), 3 raw-word lines |
| Functions named and described | pass, 314 of 314 named (0 author symbols), 314 of 314 described (137 by rule, 159 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2 of 2 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 83018 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 5136 of 5136 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 554378 |
| code | 16792 |
| data | 218715 |
| padding | 29891 |
| unused | 81408 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| Alternate Reality - The City (1988)(Electronic Arts).adf:ds | 2 | 2631 | 186 |
| Port-Handler | 1 | 306 | 1 |
| Disk-Validator | 1 | 386 | 1 |
| Ram-Handler | 2 | 1674 | 123 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:boot | 1 | 127 | 1 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 2 | 1 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:FILE03 (raw code file, load address unknown) | 1 | 0 | 0 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:file05 (raw code file, load address unknown) | 1 | 0 | 0 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:file06 (raw code file, load address unknown) | 1 | 0 | 0 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:FILE0B (raw code file, load address unknown) | 1 | 0 | 0 |
| Alternate Reality - The City (1988)(Electronic Arts).adf:FILE01 (raw code file, load address unknown) | 1 | 0 | 0 |

## Cases handled

- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf: file xyzzy (header 5298 bytes, blocks hold 488): its blocks are judged as raw blocks outside the filesystem
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf:ins/Flute.ss: high-entropy data file (7.68 bits/byte), classified as packed data
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf:FILE03: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf:file05: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf:file06: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf:FILE0B: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf:FILE01: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf: blocks 869-878 (bytes 444928-450048) hold ASCII text
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf: blocks 884-884 (bytes 452608-453120) hold ASCII text
- alternate reality - the city (1988)(electronic arts)/Alternate Reality - The City (1988)(Electronic Arts).adf: blocks 1100-1110 (bytes 563200-568832) outside the filesystem hold data, not code (opcode density 0.002, entropy 6.76)
- 5 never-loaded region(s), 83018 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- none found

## Functions


### Alternate Reality - The City (1988)(Electronic Arts).adf:ds

- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_bchg_move_movea_jsr_rts`: Short code fragment that flips bit d0 of the memory at a2, then copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_2`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_3`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_4`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_5`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_6`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_7`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_8`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_9`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_10`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_11`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_12`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_13`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_14`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_15`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_16`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_17`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_movea_jsr_rts_18`: Short code fragment that copies a6 to the stack, then copies a location in the code to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `initialize_memory_and_call_function`: Calls another routine to allocate and initialize memory, then checks if a byte at a pointer in d2 is zero, and if not, enters a loop that iterates through a buffer until a zero byte is found, finally calling a routine at an offset from a pointer in a global variable.
- `write_string_to_file`: Validates that the file handle in d1 and the string pointer in d2 are non-null, then scans forward from the string pointer to find a null terminator.
- `initialize_structure_and_fill`: Clears a 16-bit word at offset 32 of a structure in a6, clears bit 3 of a byte at offset 14 of the structure, fills a memory area starting at offset 34 with zero using a loop of 680 iterations, sets a long at offset 454 to 4096, copies a pointer from a0 to offset 1060, sets a word at offset 1090 to 63, calls another routine, and if the result is zero, stores the structure pointer in a global variable.
- `frag_clr_bra`: Short code fragment that clears d0, then jumps to another point in the code.
- `allocate_and_initialize_memory`: Allocates a memory block of size 19814, writes 19814 to offset 18 of the returned pointer, calls another routine, and if successful, calls two more routines before storing the resulting pointer in a global variable.
- `frag_bsr_move_movea_jsr_clr_bra`: Short code fragment that calls another routine, then copies 1268 to d0, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then clears d0, then jumps to another point in the code.
- `frag_movem_move_beq_movea_bset_bsr_clr`: Short code fragment that saves registers on the stack, then copies a fixed memory address to d0, then branches if the last result was zero, then copies d0 to a6, then sets bit 3 of the memory at an offset from a6, then calls another routine, then clears a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_clr_cmpi_beq_bsr_tst_bne_move_bclr`: Short code fragment that clears d0, then compares the memory at an offset from a6 with 1, then branches if the last result was zero, then calls another routine, then tests d0, then branches if the last result was not zero, then copies a6 to d0, then copies 1 to the memory at an offset from a6, then clears bit 3 of the memory at an offset from a6, then returns.
- `frag_bsr_clr_bra`: Short code fragment that calls another routine, then clears d0, then jumps to another point in the code.
- `frag_clr_bsr_btst_beq_rts`: Short code fragment that clears the memory at an offset from a6, then calls another routine, then clears d0, then tests bit 3 of the memory at an offset from a6, then branches if the last result was zero, then calls another routine, then returns.
- `release_memory_and_remove_node`: If a word at offset 32 of a6 is zero, it retrieves a pointer from offset 1060, checks a global variable, calls a routine to remove a node, calls another routine, calculates a size from offsets 16 and 18 of a6, and calls a routine to free memory.
- `frag_bset_clr_bra`: Short code fragment that sets bit 3 of the memory at an offset from a6, then clears d0, then jumps to another point in the code.
- `tiny_clr_rts`: Small routine of 2 instructions that clears d0, then returns.
- `tiny_move_rts`: Small routine of 2 instructions that copies a6 to d0, then returns.
- `frag_move_jsr_movea_rts`: Short code fragment that copies a0 to the stack, then calls another routine, then copies a0 to d0, then copies the top of the stack to a0, then returns.
- `frag_move_jsr_movea_rts_2`: Short code fragment that copies a0 to the stack, then calls another routine, then copies a0 to d0, then copies the top of the stack to a0, then returns.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `execute_signal_sequence`: Calls a sequence of three different functions from a global table, passing an argument to one, and returns a value formed by masking an input register with the result of a table call.
- `update_task_pointer`: Clears a 16-bit value at offset 1082 of a structure in a6, and if d1 is not zero, stores d0 at offset 1086, stores d2 at offset 1082, and calls a routine using a pointer from a table.
- `initialize_library_and_pointer`: Calls a routine to allocate memory, stores the resulting pointer in a global variable, and if the pointer is not zero, calls another routine to open a library and stores that library pointer in a second global variable.
- `frag_bsr_moveq_bra`: Short code fragment that calls another routine, then loads 255 into d0, then jumps to another point in the code.
- `close_and_clear_library_handles`: Closes a library if it's open, clears its handle reference, frees memory blocks from two different locations, and sets their references to zero.
- `compare_strings_case_insensitive`: Compares two byte strings character by character, converting lowercase letters to uppercase before comparison, and advances both pointers until a mismatch or a zero terminator is found.
- `frag_movem_suba_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then subtracts a1 from a1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then copies d0 to a fixed memory address, then restores saved registers from the stack, then returns.
- `frag_movem_move_bset_suba_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies an address to d7, then sets bit 31 of d7, then subtracts a5 from a5, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `allocate_memory_with_size`: Adds 4 to d0, checks if the result minus a value from a table is less than the available memory, and if so, allocates memory of the new size and stores that size at the start of the allocated block.
- `free_memory_block`: If a0 is not zero, it retrieves a pointer from the memory location pointed to by the value at a0 minus 4 and calls a routine to free that memory.
- `check_and_branch_on_result`: Calls another routine and tests its return value; if non-zero, it calls several other routines in sequence, conditionally invoking another routine based on a pointer and a bitmask check, before returning a 64-bit value.
- `format_path_string`: Copies a null-terminated string from a0 to a destination buffer, potentially inserting a slash if the last character is not a colon or slash, then appends a second string from a1 and a third string from a2 to the same buffer.
- `open_file_conditional`: Checks a value at an offset of a table; if it is zero, it calls a routine using a pointer from a second table.
- `frag_movea_jsr_bra`: Short code fragment that copies d0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `close_file_conditional`: Checks a value at an offset of a table; if it is not zero, it calls a routine using a pointer from a second table.
- `frag_movea_jsr_bra_2`: Short code fragment that copies d0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `read_file_conditional`: Checks a value at an offset of a table; if it is zero, it calls a routine to read data using the parameters in d0, a0, and d1, otherwise it calls another routine using a pointer from the table.
- `frag_movea_jsr_bra_3`: Short code fragment that copies d0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `frag_movem_move_movea_jsr_rts_3`: Short code fragment that saves registers on the stack, then copies d1 to d3, then copies d0 to d1, then copies a0 to d2, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `frag_movem_move_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies d0 to d2, then copies a0 to d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `frag_movem_move_movea_jsr_rts_2`: Short code fragment that saves registers on the stack, then copies a0 to d2, then copies d0 to d1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `frag_movem_movea_move_bne_jsr_rts`: Short code fragment that saves registers on the stack, then copies a location in the code to a6, then copies the memory at an offset from a6 to d0, then branches if the last result was not zero, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `frag_movea_jsr_bra_4`: Short code fragment that copies d0 to a0, then calls the routine whose address is in a0, then jumps to another point in the code.
- `load_and_parse_object_header`: Allocates memory for an object, initializes a portion of it with a specific byte pattern, and then parses a header to identify object types by comparing magic numbers.
- `frag_bsr_cmpi_bcc_clr_bra`: Short code fragment that calls another routine, then compares d0 with 3601, then branches if the carry flag is clear, then clears d0, then jumps to another point in the code.
- `search_table_and_update_structure_offsets`: Searches a table for a word less than or equal to a quotient of a constant and a value in d0, then updates offsets 12 and 14 of a structure in a5 based on the search result and calls another routine.
- `frag_subq_bra`: Short code fragment that subtracts 4 from d6, then jumps to another point in the code.
- `update_multiple_offsets`: Calls three different routines, stores the results into two specific offsets of a structure in a5, and then enters a loop that calls a routine seven times to store values into a memory location starting at an offset of a5.
- `update_data_table_entry`: Checks if a value in a register is less than 64 and if a corresponding byte in a table at offset 106 from a5 is zero; if both conditions are met, it calls another routine to copy 25 bytes from a memory location to a destination, then calculates a new value based on the difference between a pointer and a constant, dividing by 6 and adding 1 before storing the result back into the table.
- `allocate_and_process_object_data`: Increments a counter at offset 1076 of a structure in a6 and, if the counter is less than 8, allocates memory for an object and populates its data.
- `update_status_byte`: Compares d1 with 32768, and if not equal, modifies d1 by shifting it right by 3, masking with 31, adding 1, and storing the result at offset 8 of the structure in a5, then masks d0 with 7, sets bit d1 of d0, and stores d1 at offset 10 of the structure in a5 before branching.
- `frag_cmpi_bne_andi_asl_move_clr_bra`: Short code fragment that compares d1 with 33792, then branches if the last result was not zero, then masks d0 with 127, then shifts d0 left by 1, then copies d0 to the memory at an offset from a4, then clears d0, then copies d0 to the memory at a0 (advancing a0), then jumps to another point in the code.
- `frag_lea_move_beq_movea_bra`: Short code fragment that loads the address of the memory at an offset from a6 into a0, then copies the memory at a0 to d0, then branches if the last result was zero, then copies d0 to a0, then loads the address of the memory at an offset from a0 into a0, then jumps to another point in the code.
- `frag_move_beq_bsr_clr_movem_rts`: Short code fragment that copies a5 to the memory at a0, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then calls another routine, then clears the memory at an offset from a6, then copies a5 to d0, then restores saved registers from the stack, then returns.
- `frag_movea_bsr_suba_bra`: Short code fragment that copies the memory at an offset from a6 to a7, then copies a5 to a0, then calls another routine, then subtracts a5 from a5, then jumps to another point in the code.
- `call_5a0_with_long_zero`: Loads 4 into d0, pushes a long zero on the stack, calls the routine at 5a0, pops the long into d0 and returns.
- `call_5a0_with_word_zero`: Loads 2 into d0, pushes a word zero on the stack, calls the routine at 5a0, pops the word into d0 and returns.
- `set_d0_flag_and_call_5a0`: Loads 1 into d0, pushes a zero byte on the stack, calls the routine at offset 5a0, then pops that byte into d0 and returns.
- `frag_move_lea_bsr_movea_rts`: Short code fragment that copies a0 to the stack, then loads the address of the memory at an offset from a7 into a0, then calls another routine, then copies the top of the stack to a0, then returns.
- `frag_movem_move_bsr_cmp_bne_rts`: Short code fragment that saves registers on the stack, then copies d0 to d1, then copies the memory at an offset from a6 to d0, then calls another routine, then compares d0 with d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_move_beq_movea_bsr_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies d0 to a0, then calls another routine, then jumps to another point in the code.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_channel_data_2`: If a0 is not zero and matches a value at offset 38 of a6, it clears a word at offset 98 and sets a word at offset 100 of a new structure, then loops through a list of 64 items to call another routine if a byte is non-zero, followed by a loop of 8 calls to another routine, and finally updates a pointer in a list if a comparison with a0 fails.
- `frag_move_movea_jsr_movem_rts`: Short code fragment that copies a1 to the memory at a0, then copies a5 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `reset_channel_tables`: Checks a table value and, if non-zero, resets a global variable and table entries before iterating through a list to reset channels and update data.
- `iterate_channel_list`: Checks a word at offset 20 of a structure pointed to by a value at offset 38 of a6; if non-zero, it clears a long value at offset 1082 of a6, clears a word at offset 20 of the structure, and then loops up to 8 times, calling another routine for each non-zero entry in a list starting at offset 34 of the structure.
- `process_channel_data`: Clears several fields in a structure at offset 298 from a0, then iterates through a list pointed to by a value at offset 170 of a0, performing arithmetic and conditional updates to fields at offsets 0, 33, and 8 of the structure at offset 298 from a0.
- `frag_addq_move_bra`: Short code fragment that adds 1 to d0, then copies d0 to the memory at an offset from a1, then jumps to another point in the code.
- `frag_addq_cmpi_bcs_movem_rts`: Short code fragment that adds 4 to a0, then adds 4 to a1, then adds 1 to d7, then compares d7 with 8, then branches if the carry flag is set, then restores saved registers from the stack, then returns.
- `update_channel_data`: Copies a block of data from one location to another, then iterates through a list to update several values including a counter, a status byte, and a pointer derived from a table.
- `iterate_and_update_data_table`: Iterates through a table of 64 entries, calling another routine for each non-zero entry to update a counter.
- `process_file_data`: Calls several routines to perform string and file operations, then if a pointer is returned by a call via a table, copies 36 bytes from a source to a destination, copies a null-terminated string, and stores the pointer in a structure at a location pointed to by a5.
- `frag_suba_bra`: Short code fragment that subtracts a5 from a5, then jumps to another point in the code.
- `frag_movem_lea_moveq_clr_movea_bsr_addq`: Short code fragment that saves registers on the stack, then loads the address of the memory at an offset from a6 into a5, then loads 63 into d7, then clears the memory at an offset from a5, then copies a5 to a0, then calls another routine, then adds 6 to a5, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `process_channel_decrement`: Decrements a word at offset 4 of a structure in a0 if it is greater than 1; if the structure's first word is non-zero, it loops up to 8 times through a list at offset 458 of a6, calling another routine if a match is found between a value in the list and a value in a0, then calls a routine via a pointer at offset 32 of a0 and clears the structure's first two words.
- `search_and_copy_string`: Loops through a list of pointers, calling a routine to compare strings case-insensitively, and if a match is found and a second routine returns zero, it copies a null-terminated string from a0 to a destination offset within a structure.
- `copy_path_string`: Calls two routines, and if the second returns zero, it copies a null-terminated string from a source at a0 to a destination starting at offset 4 of a0, using a pointer at a1.
- `frag_jsr_clr_bra`: Short code fragment that calls another routine, then clears d0, then jumps to another point in the code.
- `free_structure_contents`: Saves registers, loads a pointer from offset 34 of a6, and if non-zero, calls a routine with that pointer as an argument; then it loads a second pointer from offset 36 of that same structure, checks a value at offset -4 of that second pointer, and if non-zero, calls another routine.
- `frag_clr_movem_rts`: Short code fragment that clears the memory at an offset from a6, then restores saved registers from the stack, then returns.
- `frag_movem_clr_move_lea_beq_movea_bra`: Short code fragment that saves registers on the stack, then clears the memory at an offset from a0, then copies 8966 to the memory at an offset from a0, then loads the address of the memory at an offset from a6 into a5, then copies the memory at an offset from a5 to d0, then branches if the last result was zero, then copies d0 to a5, then jumps to another point in the code.
- `frag_jsr_tst_bne_move_movem_rts`: Short code fragment that calls another routine, then tests d0, then branches if the last result was not zero, then copies a0 to the memory at an offset from a5, then restores saved registers from the stack, then returns.
- `initialize_audio_resource`: Performs several library calls to allocate a signal, open a device, and open a resource, then configures hardware registers and calls several other routines using pointers from a resource.
- `frag_moveq_bra`: Short code fragment that loads 26 into d0, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 28 into d0, then jumps to another point in the code.
- `release_system_resources`: Calls four routines, then if a global pointer is non-zero and a specific byte at offset 14 of a structure is zero, it calls a routine via a pointer, clears the CIAA command register, and calls another routine via a pointer.
- `frag_movem_movea_bsr_move_beq_jsr_bra`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then calls another routine (2 times in a row), then copies the memory at an offset from a6 to a5, then copies a5 to d0, then branches if the last result was zero, then calls another routine, then copies the memory at an offset from a5 to a5, then jumps to another point in the code.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `update_timer_and_process_channel_list`: Decrements a counter at offset 154 of a structure and, if it reaches zero, calculates a new timer value using a table lookup and updates the CIA timer registers.
- `frag_tst_beq_subq_bne_move_addq_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d0, then branches if the last result was not zero, then adds 1 to d6, then jumps to another point in the code.
- `parse_channel_data_entry`: Reads a 16-bit word from a list, updates a pointer in a structure at offset 362, and if the high byte of the word is 129, fetches a byte from a table at offset 106 of a2, performs a calculation involving a multiplication by 6 and an addition with a value from offset 54 of a6, and stores the result at offset 202 of the structure.
- `process_channel_data_list`: Iterates through a list of channel entries, performing fixed-point arithmetic to update values at offset 236 and 268 of a structure, and manages a linked list of items by decrementing counters and updating pointers based on specific byte markers.
- `decrement_status_counter`: Compares d1 and d0, and if they are not equal, checks if a word at offset 20 of a structure in a2 is negative; if it is, it decrements that word and, if it reaches zero, calls another routine and increments d6 before branching.
- `frag_movea_tst_bne_bsr_clr_rts`: Short code fragment that copies the memory at an offset from a6 to a2, then tests the memory at an offset from a2, then branches if the last result was not zero, then calls another routine, then clears the memory at an offset from a6, then returns.
- `frag_movem_move_beq_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a6 to d0, then branches if the last result was zero, then copies the memory at an offset from a6 to a1, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then returns.
- `update_dma_and_audio_masks`: Iterates through a list of eight structures, calling a routine via a pointer in each to update a bitmask based on a return value.
- `search_channel_table_entry`: Checks if a pointer in a0 and its first word are non-zero, then enters a loop that searches a table for an entry matching a specific byte value and a secondary byte condition, updating a word at offset 1090 of a6 with the found index; otherwise, it attempts to find an entry by decrementing a search counter and returns a value.
- `update_channel_entry`: Checks a word at offset 20 of a structure in a5 and a long at offset 34; if conditions are met, it updates a word at offset 1090 of a6, calculates an offset into a list in a1, and if a comparison between two pointers succeeds, calls another routine and updates several fields in the list entry including a byte from d1 and a word from d2.
- `frag_moveq_bra_3`: Short code fragment that loads 255 into d0, then jumps to another point in the code.
- `reset_channel_state`: Calculates an offset from a6 by multiplying a signed word in d0 by 22, clears a byte at that offset, and if the next byte is 1, sets that byte to 2.
- `clear_channel_state`: Calculates an offset from a6 by multiplying a signed word in d0 by 22, clears a byte at that offset, and if the next byte is non-zero, sets it to 3, calls a routine at an offset from a pointer in the structure, and clears the byte and the next byte.
- `clear_channel_state_list`: Checks a pointer at offset 38 of the structure in a6; if non-zero, it clears a long at offset 1050 of the structure in a6, clears a word at offset 20 of the pointed-to structure, and calls clear_channel_state in a loop 8 times.
- `clear_channel_state_loop`: Loads a pointer from offset 38 of the structure in a6, clears a long at offset 1082 of the structure in a6 and a word at offset 20 of the pointed-to structure, then calls another routine in a loop 8 times.
- `frag_movem_move_jsr_beq_clr_rts`: Short code fragment that saves registers on the stack, then copies 1128 to d0, then copies 65539 to d1, then calls another routine, then copies a0 to a fixed memory address, then branches if the last result was zero, then clears d0, then restores saved registers from the stack, then returns.
- `frag_moveq_bra_4`: Short code fragment that loads 22 into d0, then jumps to another point in the code.
- `frag_movem_lea_movea_jsr_clr_rts`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then copies the memory at a1 to a0, then calls another routine, then clears the memory at a1, then restores saved registers from the stack, then returns.
- `allocate_and_verify_buffer`: Allocates a memory block of 506 bytes and calls a routine to read 65537 bytes of data into it; if the read is successful, it calls another routine to check a value at offset 466 of the allocated structure before returning.
- `frag_movea_bsr_suba_bra_2`: Short code fragment that copies d2 to a0, then calls another routine, then subtracts a0 from a0, then jumps to another point in the code.
- `decrement_and_free_memory`: Saves registers, calls another routine to get a pointer from offset 502 of a0, and if that pointer is non-zero, decrements a 16-bit value at offset 8192 of that pointer; if the value becomes zero, it calls the same routine again.
- `frag_clr_cmpi_bge_move_rts`: Short code fragment that clears d0, then compares d7 with 4, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to the memory at an offset from a2 (4 times in a row), then copies the memory at an offset from a1 to d0, then clears the memory at an offset from a1, then returns.
- `validate_and_clear_byte`: If a value in d7 is less than 4, it calculates an offset using a multiplication, retrieves a pointer from a table, and checks if a byte at offset 0 of a1 is 1; if it is 1 and a byte at offset 3 of a1 is less than 36, it clears the byte at offset 0 of a1, otherwise it branches to other routines.
- `calculate_scaled_values_2`: Performs arithmetic on d1, including a subtraction and a division by 12, uses a table to multiply a value into d0, and updates several offsets in a2 based on the results.
- `calculate_scaled_values`: Performs arithmetic involving a subtraction, a division by a value from a table, and a multiplication, storing results in a structure at a2, then checks a byte from a3 to conditionally clear values at offsets 272, 274, and 278 of a2.
- `frag_cmpi_bne_move_bra_2`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 6 to the memory at an offset from a2, then jumps to another point in the code.
- `configure_audio_hardware_2`: Compares d0 to 3, and if not equal, clears d0, sets bit 0 of d7, writes d0 to the AUD0LCH register, then calculates a value using d7 and a multiplication to write to an offset of the hardware register at a0.
- `frag_tst_bmi_beq_subq_bra`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was negative, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then jumps to another point in the code.
- `compare_and_set_flag`: Adds a value to offset 110 of a2, where the value is derived from a table entry at offset 1dc of a3 multiplied by a constant from offset 66 of a6 and shifted left by 6.
- `update_scaled_value`: Stores a word from d0 into offset 272 of a2, retrieves a byte from a table using a shifted value from d0, and updates offset 276 of a2.
- `frag_cmp_blt_sub_bra_2`: Short code fragment that compares d2 with d1, then branches if the comparison was less, then subtracts d3 from d2, then jumps to another point in the code.
- `decrement_and_scale_counter`: Adds d3 to d2 and stores the result in offset 268 of a2, then enters a loop that decrements a value at offset 258 of a2 and updates a value at offset 256 of a2 by adding a value from offset 260 of a2, provided the value at offset 256 is not 428.
- `compute_scaled_values`: Calculates several values using multiplication and bit shifting from a1, a2, and a3, stores a result in offset 16 of a1, performs further arithmetic including a negation and multiplication, and stores a final result in offset 18 of a1 before branching.
- `calculate_scaled_offset`: Performs multiple arithmetic operations involving multiplication, bit shifting, and subtraction on values from a1, a2, and a3 to store a result in offset 20 of a1, then enters a loop that copies bytes from offset 68 of a3 to a destination calculated from a2, using a loop counter derived from offset 264 of a2.
- `blend_and_copy_buffers`: Checks a value at offset 484 of a3, and if zero, enters a loop that performs byte-wise addition and bit-shifting of values from a0 and a5, storing the results in a destination buffer pointed to by a4.
- `copy_data_with_scaling`: Calculates a value using multiplication and division, then enters a loop that copies bytes from a source buffer to a destination buffer using a calculated offset and a loop counter.
- `compare_and_update_linked_list`: Iterates through a list of structures to find a match based on a specific identifier and a 128-byte data comparison; if a match is found, it updates a pointer in a linked list and manages a reference counter at offset 8192 of the target structure.
- `rescale_and_expand_image_data`: Allocates memory for a new buffer and performs a fixed-point scaling operation on a source data block to populate a destination buffer.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `update_conditional_values`: Clears d0, compares d7 to 4, and if d7 is less than 4, checks a byte at an offset from a1 and performs several conditional moves and assignments to offsets of a1 and a2.
- `frag_movea_move_mulu_adda_rts_2`: Short code fragment that copies a location in the code to a3, then copies d7 to d1, then multiplies d1 by 20 (unsigned), then adds d1 to a3, then copies the memory at an offset from a3 to the memory at an offset from a2 (2 times in a row), then copies the memory at an offset from a1 to the memory at an offset from a2 (2 times in a row), then returns.
- `frag_cmpi_blt_clr_rts`: Short code fragment that compares d7 with 4, then branches if the comparison was less, then clears d0, then returns.
- `update_audio_sample_parameters`: Calculates audio sample timing and playback parameters by performing arithmetic on values from a table and updates a structure in memory.
- `calculate_audio_sample_parameters`: Calculates audio sample data and timing parameters by performing various multiplications and bit shifts on values from a table, then updates DMA and audio period registers to configure hardware playback.
- `frag_cmpi_bne_move_bra`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then copies 6 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_cmpi_bne_clr_bset_move_mulu_lea_br`: Short code fragment that compares d0 with 3, then branches if the last result was not zero, then clears d0, then sets bit d7 of d0, then copies d0 to a fixed memory address, then copies d7 to d0, then multiplies d0 by 16 (unsigned), then loads the address of a fixed memory address into a0, then copies 2 to an indexed entry from a0, then jumps to another point in the code.
- `frag_tst_beq_subi_bra`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was zero, then subtracts 1 from the memory at an offset from a2, then jumps to another point in the code.
- `update_calculated_values`: Performs arithmetic on a word from a structure in a2 using values from a3 and a4, stores the result in a2, and then performs a series of comparisons and conditional updates to a long integer at offset 10 of a2 and a word at offset 8 of a2.
- `frag_cmp_blt_sub_bra`: Short code fragment that compares d2 with d1, then branches if the comparison was less, then subtracts d3 from d2, then jumps to another point in the code.
- `calculate_and_store_values`: Performs arithmetic operations on multiple values and stores the results in specific memory locations.
- `frag_movem_move_jsr_beq_clr_rts_2`: Short code fragment that saves registers on the stack, then copies 88 to d0, then copies 65539 to d1, then calls another routine, then copies a0 to a fixed memory address, then branches if the last result was zero, then clears d0, then restores saved registers from the stack, then returns.
- `frag_moveq_bra_5`: Short code fragment that loads 22 into d0, then jumps to another point in the code.
- `frag_movem_lea_movea_jsr_clr_rts_2`: Short code fragment that saves registers on the stack, then loads the address of a fixed memory address into a1, then copies the memory at a1 to a0, then calls another routine, then clears the memory at a1, then restores saved registers from the stack, then returns.
- `update_linked_list_item_reference`: Allocates memory for a new structure, clears a field at offset 100, and iterates through a list to find a matching entry.
- `process_list_items`: Iterates through a list using a dbra loop, calling another routine for each item, and if a specific condition is met, updates a pointer at offset 100 of a3 and increments a word at offset 30 of the pointed-to structure.
- `frag_movea_bsr_suba_bra_3`: Short code fragment that copies a3 to a0, then calls another routine, then subtracts a0 from a0, then jumps to another point in the code.
- `decrement_and_free_block`: Decrements a value at an offset within a memory block and frees the block if the value reaches zero.
- `decrement_counter_and_copy`: Checks if d7 is 4 or greater, and if not, checks a byte at offset 10 of a1; if that byte is not 0 or 1, it copies values from offsets 16 and 12 of a1 to offsets 4 and 0 of a2.
- `frag_movea_move_mulu_adda_rts`: Short code fragment that copies a location in the code to a3, then copies d7 to d1, then multiplies d1 by 10 (unsigned), then adds d1 to a3, then copies the memory at an offset from a3 to the memory at an offset from a2 (2 times in a row), then copies the memory at an offset from a1 to the memory at an offset from a2 (2 times in a row), then returns.
- `frag_cmpi_blt_clr_rts_2`: Short code fragment that compares d7 with 4, then branches if the comparison was less, then clears d0, then returns.
- `update_audio_parameters`: Checks a status byte at offset 0 of a structure and, if it equals 1, calculates a value using a table lookup and division, then stores it at offset 6 of a calculated address.
- `calculate_velocity_and_audio`: Compares a byte at offset 82 of a3 with d2, and if less, calculates a value using offsets 68 and 72 of a3, stores results in a1, and configures DMA and audio registers.
- `frag_cmpi_bne_clr_bra`: Short code fragment that compares d0 with 2, then branches if the last result was not zero, then clears the memory at an offset from a2, then jumps to another point in the code.
- `configure_audio_hardware`: Compares d0 to 3, and if equal, clears d0, sets bit 7 of d7, writes d0 to a hardware register, and writes a word to a table at offset 6 of a pointer derived from d7 multiplied by 16.
- `calculate_velocity`: Calculates velocity components based on input values and stores results at offsets 18 and 20 of a structure pointed to by a1.
- `frag_movem_move_jsr_beq_clr_rts_3`: Short code fragment that saves registers on the stack, then copies 48 to d0, then copies 65539 to d1, then calls another routine, then copies a0 to a fixed memory address, then branches if the last result was zero, then clears d0, then restores saved registers from the stack, then returns.
- `frag_moveq_bra_6`: Short code fragment that loads 22 into d0, then jumps to another point in the code.
- `frag_movem_lea_movea_jsr_clr_rts_3`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then copies the memory at a1 to a0, then calls another routine, then clears the memory at a1, then restores saved registers from the stack, then returns.
- `validate_and_parse_resource_header`: Calls another routine to retrieve a pointer, then validates a header by checking for specific four-byte signatures.
- `frag_lea_moveq_bsr_tst_bne_sub_bra`: Short code fragment that loads the address of the memory at an offset from a3 into a0, then loads 20 into d0, then calls another routine, then tests the memory at an offset from a0, then branches if the last result was not zero, then subtracts d0 from d6, then subtracts d0 from d7, then jumps to another point in the code.
- `allocate_aligned_memory`: Checks if a long integer at offset 88 of a3 is zero and if a byte at offset 82 of a3 is zero, otherwise it aligns d6 to an even value, calls another routine to allocate memory, and stores the result at offset 88 of a3.
- `count_leading_bits`: Checks a value at offset 136 of a3, and if non-zero, extracts three longwords, performs bit shifts and logical operations to determine a count, and stores that count at offset 92 of a3.
- `frag_movea_bsr_suba_bra_4`: Short code fragment that copies a4 to a7, then copies a3 to a0, then calls another routine, then subtracts a0 from a0, then jumps to another point in the code.
- `frag_subq_movea_moveq_bsr_move_rts`: Short code fragment that subtracts 4 from a7, then copies a7 to a0, then loads 4 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_subq_movea_moveq_bsr_move_rts_2`: Short code fragment that subtracts 2 from a7, then copies a7 to a0, then loads 2 into d0, then calls another routine, then copies the top of the stack to d0, then returns.
- `frag_movem_tst_beq_move_subq_bra`: Short code fragment that saves registers on the stack, then tests d0, then branches if the last result was zero, then tests d5, then branches if the last result was zero, then copies the memory at a5 (advancing a5) to the memory at a0 (advancing a0), then subtracts 2 from d5, then subtracts 2 from d0, then jumps to another point in the code.
- `frag_move_bsr_cmp_bne_movem_rts`: Short code fragment that copies d0 to d1, then copies d2 to d0, then calls another routine, then compares d0 with d1, then branches if the last result was not zero, then restores saved registers from the stack, then returns.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then copies the memory at an offset from a1 to a0, then calls another routine, then copies a1 to a0, then calls another routine, then restores saved registers from the stack, then returns.
- `frag_bra`: Short code fragment that jumps to another point in the code.

### Port-Handler

- `parse_amigados_hunks`: Parses a structure containing AmigaDOS hunk type codes to determine memory allocation or relocation requirements.

### Disk-Validator

- `update_display_buffer_and_initialize`: Converts a value to an ASCII character and stores it in a buffer alongside another character derived from a global variable.

### Ram-Handler

- `frag_ori_movem_movea_move_jsr_suba_jmp`: Short code fragment that merges 12 into d0, then saves registers on the stack, then copies d1 to a0, then copies d2 to a1, then copies d3 to d0, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then subtracts a0 from a0, then jumps to the address in a6.
- `register_ram_handler_command_sequence`: Updates a command table with a new function pointer, a string constant, and the value 2, then executes a series of subroutines that manipulate various offsets in a structure and perform conditional branching based on values read from a table.
- `register_ram_handler_command`: Updates a command table with a new function pointer, a string constant, and a value of 2, then executes a subroutine via a pointer in a5.
- `register_ram_handler_object`: Retrieves an index from a structure in a1, updates a command table at a0 with a new function pointer, a string constant, and a value of 2, and then stores a value into a structure in a1.
- `execute_dual_io_requests`: Performs two sequential calls to a function using parameters passed via registers and pointers; the first call uses a value from an offset in a1 and a pointer from a4, while the second call uses a value from an offset in a2 and a pointer from a2.
- `execute_dual_parameter_calls`: Loads a value from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 232, and calls a function via a pointer in a5.
- `frag_moveq_move_movea_jsr_bra`: Short code fragment that loads 0 into d3, then copies the memory at an offset from a1 to d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_resource_request`: Retrieves an index from a structure in a1, uses it to look up a pointer in a table in a0, and calls a subroutine with a specific command code.
- `dispatch_resource_request_2`: Calculates an index from a value at offset 200 of a structure in a1, retrieves a pointer from a table using that index, and performs two conditional calls to a subroutine using specific command codes in d0 and parameters from a2 and a4.
- `update_object_properties`: Retrieves an index from a pointer in a1, scales it, and uses it to fetch four consecutive longwords from a table in a0.
- `update_object_state_via_table`: Reads an index from an offset in a structure, uses it to look up a value in a table, and then performs a series of conditional calls to a subroutine based on that value.
- `frag_move_moveq_movea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 220 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `execute_dual_io_requests_2`: Loads a longword from an offset of 200 in a structure pointed to by a1 into d1, sets d0 to 232, and calls a routine via a pointer in a5 using a parameter from a2 plus an offset of 140.
- `update_object_state_via_table_2`: Uses an index from a pointer in a1 to fetch three values from a table in a0, then calls a function twice with different parameters and offsets.
- `dispatch_indexed_command_data`: Calculates an index from a value at offset 200 of a structure in a1, uses this index to fetch three values from a table in a0, and performs two calls with different parameters based on the results.
- `update_ram_handler_state`: Calculates an index from a value at offset 200 of a structure in a1, uses this index to fetch three pointers from a table in a0, and performs two calls to a function via a pointer in a5 using specific command codes and parameters derived from the structure in a1 and a2.
- `update_ram_handler_state_2`: Calculates an index from a value at offset 200 of a structure in a1, uses this index to fetch three pointers from a table in a0, and performs two calls with specific function codes in d0.
- `dispatch_resource_type_handler`: Fetches an index from a structure, uses it to retrieve three related pointers from a table, and performs a series of conditional calls to a subroutine based on the value of the retrieved index.
- `dispatch_ram_handler_request`: Calculates an index from a value at offset 200 of a structure in a1, uses it to fetch a pointer from a table in a0, and calls a function with a constant value of 216.
- `execute_callback_function`: Calculates an offset using a value from a1, loads a pointer from a0, calls a routine at the address in a5, and then stores the returned value and other values back into a1.
- `update_structure_fields_via_function`: Sets d2 to negative 2 and d0 to negative 20, then calls a function using a pointer from a1 plus offset 204 and a pointer from a4 plus offset 5432.
- `update_resource_index_and_call_handler`: Retrieves an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and calls a handler with two different function codes.
- `execute_conditional_io_sequence`: Checks a flag at offset 600 of a structure in a2; if zero, it performs a sequence of three calls to a function pointer in a5 using specific parameters passed via d0, d1, d2, and d3, before branching to another routine.
- `dispatch_ram_handler_request_2`: Fetches a value from a structure in a1, loads a command constant into d0, and calls a function via a pointer in a5.
- `dispatch_memory_attribute_actions`: Retrieves an index from a structure in a1, uses it to look up a value in a table pointed to by a0, and then executes a series of conditional branches that call a subroutine based on the retrieved value.
- `frag_move_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 216 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_movea_jsr_bra_2`: Short code fragment that loads 0 into d3, then loads 255 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_move_moveq_movea_jsr_bra_2`: Short code fragment that copies 209 to d3, then loads 0 into d2, then copies the memory at an offset from a1 to d1, then copies 216 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `dispatch_ram_handler_command`: Retrieves an index from a structure in a1, uses it to look up a command ID from a table in a0, and executes a sequence of calls to a function pointer in a5 based on the command ID. Depending on the command ID, it may also update values at offsets 200, 204, or 220 of the structure in a1.
- `dispatch_ram_handler_command_id_2`: Compares a value in register d1 against several constants and branches to specific subroutines based on the match.
- `dispatch_ram_handler_command_id_3`: Compares a value in d1 against several constants and calls a function via a pointer in a5 multiple times based on the match.
- `dispatch_ram_handler_command_id`: Compares a value in d1 against several constants and calls a function via a pointer in a5 multiple times based on the match.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `check_command_and_allocate_buffer`: Compares d1 with 123; if equal, calls a system function via a5 (command 20) with parameters from offsets 24 and 352 of the handler structure.
- `allocate_and_store_result`: Loads a value from offset 0 of the structure in a1 into d1, then calls a system function via a5 with command 20 using an argument table at offset 116 of a2.
- `store_indices_and_call`: Calculates and stores three longwords at offsets 20, 56, and 144 of a1, then calls a routine via a5 and either jumps to a6 or sets d1 to 0 and jumps to a6.
- `transfer_and_jump_on_null`: Copies three longwords from a structure at a1 into d1, d2, and d3, calls a routine using a pointer in a5, and then either jumps to a routine at a6 if d1 is zero or jumps to a routine at a6 if d1 is non-zero.
- `frag_move_lea_jsr_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `execute_conditional_calls`: Copies values from a1 into d1 and d2, calls a routine via a5, and if d1 is not zero, performs further arithmetic and calls another routine via a5.
- `clear_and_call_with_check`: Clears a longword at an offset from a1, copies values from a1 into d1 and d2, calls a routine using a pointer in a5, and then either jumps to a routine at a6 or performs a comparison and jumps to a routine at a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp`: Short code fragment that loads 45 into d1, then copies 160 to d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_structure_members`: Clears several longword offsets in a1, calls a routine via a5, updates an indexed entry in a0, increments a global variable at offset 616 of a2, and conditionally calls another routine via a5.
- `process_complex_structure_updates`: Performs multiple calls to a routine via a5 using various offsets from a2 and a1, and contains several loops and conditional branches that update longwords and bytes within structures at a1 and a0.
- `allocate_and_link_two_entries`: Sets up parameters (d0=24, d1 from offset 8 of a1, d2=58, d3 from d2, d4=1, a4 from offset 1060 of a2) and calls another routine via a5 to allocate an entry, storing the result at offset 12 of the structure in a1; if zero, it forces offset 12 to 1.
- `validate_and_advance_entry_index`: Adds 1 to the long at offset 12 of the structure in a1 and compares it with the long at offset 16; if they differ, it branches away.
- `frag_move_lsl_moveq_cmp_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 0 into d2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a1 to the memory at an offset from a1, then jumps to another point in the code.
- `copy_fields_and_allocate`: Copies the long at offset 16 of the structure in a1 to offset 12, loads the value at offset 8 into d1, and calls a system function via a5 with command 32 using an argument table at offset 172 of a4.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then jumps to another point in the code.
- `validate_entry_type_and_code`: Tests whether d1 is zero, branching to an error path if so.
- `frag_move_moveq_jmp`: Short code fragment that copies 212 to d1, then copies d1 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_add_move_lsl_bra`: Short code fragment that loads 3 into d1, then adds the memory at a1 to d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies an indexed entry from a0 to the memory at an offset from a2, then jumps to another point in the code.
- `allocate_entry_from_global_index`: Adds 9 to the long at offset 384 of the structure in a2 and stores the sum in d2, then loads the long at offset 4 of the structure in a1 into d1.
- `advance_global_entry_pointer`: Copies the long at offset 388 of the structure in a2 to offset 392, then loads offset 388 into d1, shifts left by 2, and uses it as an index into a table in a0 to load a new pointer back into offset 388.
- `read_and_validate_characters_2`: Uses d1 shifted left by 2 as an index into a byte table in a0, reads a byte into d3, stores it at offset 4 of the structure in a1, and writes 210 to offset 1572 of the structure in a2.
- `read_and_validate_characters`: Copies the value at offset 4 to offset 8 and sets offset 12 to 1 in the structure in a1, then loops reading bytes from a table in a0 via a system call (command 28) using an argument table at offset 300 of a2.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_moveq_jmp_2`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `update_structure_via_call_2`: Calls a routine via a5 using a pointer from a4, stores the result in a global variable at offset 8 of a1, calculates a new value based on a1 and stores it at offset 20 of a1, and then branches to another routine or jumps to a6.
- `validate_and_update_structure`: Calls a routine via a5, checks a byte from a table at a0, and if certain conditions are met, calls another routine via a5 to update values in a structure at a1.
- `frag_move_moveq_lea_jsr_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then loads 254 into d2, then copies the memory at an offset from a1 to d1, then loads 68 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to the address in a6.
- `initialize_table_entry`: Calls a routine via a5 using a pointer from a4, stores the result in a global variable at offset 12 of a1, and then branches to another routine or jumps to a6.
- `initialize_table_entries`: Calculates offsets using values from a1, copies a longword from a table at a0 to a1, and then clears or sets specific longword fields at offsets 8, 20, 24, 28, and 36 of a structure at a0.
- `call_indexed_handler`: Copies d3 to d2, loads a longword from offset 4 of a1 into d1, calls a routine at address a5 with a pointer at offset -104 of a4, then stores d1 into offset 12 of a1 and either clears d1 or jumps to a new address.
- `copy_indexed_structure_fields`: Copies a longword from offset 12 of a1 to d1, uses d1 as a scaled index to copy a longword from a0 to offset 16 of a1, then uses a value from offset 16 of a1 as a scaled index to compare a value from a0 with negative three, and if not equal, calls a routine via a5 and writes a constant to offset 620 of a2.
- `set_structure_fields`: Copies a longword from a structure at a1 to a structure at a0, then sets specific longword fields at offsets 24, 28, and 36 of the structure at a0 using values from a1.
- `copy_indexed_longwords`: Shifts a value in d1 left by 2, then copies four longwords from a table at an offset determined by the shifted value into a structure pointed to by a1.
- `frag_tst_beq_move_lsl_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to another point in the code.
- `frag_move_clr_bra`: Short code fragment that copies 495 to d1, then copies d1 to the memory at an offset from a1, then clears the memory at an offset from a1, then clears the memory at an offset from a2, then jumps to another point in the code.
- `calculate_structure_offsets`: Calculates a value by subtracting offset 24 of a1 from offset 32 of a1 and adding 1, storing the result in offset 40 of a1.
- `fetch_and_call_handler`: Copies a longword from a table into offset 52 of a1 using an index from offset 20 of a1 shifted left by 2.
- `frag_cmpi_bge_move_bra`: Short code fragment that compares the memory at an offset from a1 with 488, then branches if the comparison was greater or equal, then copies the memory at an offset from a1 to d1, then jumps to another point in the code.
- `clear_and_set_table_entries`: Stores the constant 464 in offset 56 of a1, clears a longword in a table at an index derived from offset 52 of a1, and writes the value 7 to offset 4 of a table at an index derived from offset 52 of a1.
- `copy_scaled_longword`: Shifts a longword from offset 20 of a1 left by 2, uses it as an index to copy a longword from a0 to a destination, increments offset 412 of a2, and then either branches or performs a second scaled copy from a0 into d1.
- `set_structure_limits`: Stores the constant 495 in offset 32 of a1, sets offset 24 of a1 to 8, and calculates a value for offset 40 of a1; if the value at offset 44 of a1 is not greater than the value at offset 40, it branches to another routine.
- `modify_structure_pointers`: Copies a longword from offset 44 of a1 to offset 48 of a1, then if offset 12 of a1 is not zero, calculates two values using offsets 4, 20, 24, and 36 of a1, stores them in offset 68 and offset 48 of a1, and calls a routine at address a5 using a pointer from offset 624 of a2.
- `modify_and_copy_structure_data`: Calculates a value using offsets 4, 36, 20, 24, and 48 of a1, calls a routine via a5, updates offsets 36, 24, and 28 of a1 with the result, and then performs several conditional copies of longwords from a1 to a0 using scaled indices derived from a1.
- `update_indexed_pointers`: Copies three longwords from a table at a0 to offsets 12, 16, and 20 of a1 using a scaled index from d4, then uses a scaled value from offset 12 of a0 to copy a longword to offset 24 of a1, and clears offsets 28 and 32 of a1 before branching to another routine.
- `update_indexed_pointer`: Enters a loop that updates a pointer in a structure by calculating an offset from a table, then performs several conditional checks and memory updates involving a2 and a1 before jumping to an address in a6.
- `frag_move_lsl_cmp_bge_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d2, then compares d2 with the memory at an offset from a1, then branches if the comparison was greater or equal, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `frag_tst_bne_move_lsl_moveq_jmp`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then tests an indexed entry from a0, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `frag_move_lsl_tst_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then tests the memory at an offset from a1, then branches if the last result was not zero, then copies 219 to the memory at an offset from a2, then loads 255 into d1, then jumps to the address in a6.
- `adjust_indexed_value`: Calculates a new value by adding an indexed value from a0 to a value from offset 24 of a1, and then either stores this value in offset 36 of a1 and copies a longword from a0 to offset 24 of a1, or stores the value in offset 32 of a1 and branches to another routine.
- `transfer_indexed_data`: Uses an index from a structure to copy a longword from a table to a destination, calculates a new value based on a structure offset, and writes it to another indexed location in a table.
- `store_calculated_index`: Calculates two values based on a1, stores them at offsets 16 and 52 of the structure, calls another routine with d0 set to 100, and then stores the result in offset 88 of the structure.
- `frag_move_moveq_lea_jsr_tst_bne_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `execute_dual_calls`: Calls a routine via a5 twice using different pointers in a4 and the value 120 in d0, updating offset 88 of a1 with the result of the first call, and then branches to another routine or jumps to a6 based on the value in d1.
- `update_structure_via_call`: Copies a longword from offset 640 of a2 to offset 100 of a1, then calls another routine using d0 set to 120 and updates offset 92 of a1 with the result, branching if the result is non-zero.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_2`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `sync_and_call_pointers`: Loads a longword from offset 10 of a1, calls a routine at address a5 with a pointer at offset -1472 of a4 and d0 set to 120, then if d1 is not zero, loads a longword from offset 104 of a1 and calls a routine at address a5 with a pointer at offset 1384 of a4 and d0 set to 120.
- `sync_structure_and_call`: Compares offset 88 and 92 of a1, and if they are equal, calls a routine via a5 twice using different pointers in a4 and the value 120 in d0, updating offset 104 of a1 with the result of the second call.
- `sync_table_entries`: Calls a routine, then performs several indexed longword copies between a0 and a2, and finally enters a loop that copies bytes from a table to another location based on a value in a1.
- `frag_move_moveq_lea_jsr_jmp_2`: Short code fragment that copies the memory at an offset from a1 to d1, then loads 120 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then loads 255 into d1, then jumps to the address in a6.
- `check_and_set_structure_value`: Calculates a value and stores it at offset 16 of a1, calls a routine via a5, stores the result in the longword at the address pointed to by a1, calls another routine via a5, and then branches to another routine or jumps to a6.
- `check_and_set_flag`: Compares a value at an offset from a table with 2, and if it matches and a longword at an offset from a0 is non-zero, it writes a value to offset 576 of a2.
- `frag_move_lsl_moveq_and_tst_beq_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then loads 1 into d2, then masks d2 with an indexed entry from a0, then tests d2, then branches if the last result was zero, then copies 222 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_lea_jsr_tst_bne_jmp_3`: Short code fragment that loads 255 into d2, then copies the memory at an offset from a1 to d1, then loads 64 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `decrement_and_copy_data`: Decrements a value from a table, calls a routine, and then performs several more calls to copy data between a0 and a2 based on values stored in a1 and a2.
- `update_table_and_call`: Uses d1 to index into a table at a0, stores a value from offset 8 of that table into offset 4 of a1, and if a comparison with 28 matches, calls a routine at address a5, then updates offset 20 of a1 using a value derived from a1 and d1.
- `validate_byte_threshold`: Checks if offset 8 of a1 is zero, otherwise retrieves a byte from a table at a0 using a scaled index from offset 12 of a1, compares it to 80, and if it is greater than 80, writes a constant to offset 684 of a2 before jumping to a6.
- `execute_dual_subroutine_calls`: Calculates an index from a value in a structure, retrieves a pointer from a table, and calls another routine with seventy-two passed in d0.
- `frag_move_cmp_bne_moveq_jmp`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then copies the memory at an offset from a1 to d1, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then copies 212 to the memory at an offset from a2, then loads 0 into d1, then jumps to the address in a6.
- `execute_dual_copy`: If a value at offset 8 of a1 is non-zero, it calls a routine twice with d0 set to 72 to copy data from two different locations in a2 to offsets in a1, then branches.
- `frag_move_lsl_moveq_cmp_bne_bra`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then loads 21 into d2, then compares d2 with an indexed entry from a0, then branches if the last result was not zero, then copies the memory at an offset from a1 to d3, then shifts d3 left by 2, then copies the memory at an offset from a1 to an indexed entry from a0, then jumps to another point in the code.
- `update_indexed_structure`: Loads a value from a pointer in a1, shifts it left by 2, compares an indexed value from a0 with 34, and if equal, performs a series of calculations including a call to a routine via a5 and updates several offsets in a1 and a0.
- `frag_moveq_jmp`: Short code fragment that loads 255 into d1, then jumps to the address in a6.
- `copy_and_call_routine`: Shifts d2 left by 2, copies a longword from an indexed location in a0 to a1, calls a routine via a5 with a4 pointing to an offset from its original value, and then either jumps to a6 or sets d1 to 0 and jumps to a6.
- `frag_move_lsl_clr_tst_bne_moveq_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then clears the memory at an offset from a2, then tests the memory at an offset from a1, then branches if the last result was not zero, then loads 0 into d1, then jumps to another point in the code.
- `process_complex_data_tree`: Performs multiple conditional checks and calls to a routine via a5, involving various indexed reads from a0 and writes to a1 and a2, including a loop that uses dbra and several arithmetic operations on values from a1 and a2.
- `frag_tst_bne_move_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then copies the memory at an offset from a2 to d1, then jumps to another point in the code.
- `frag_move_bra_3`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `follow_pointer_chain_to_root`: Loops by indexing into a table in a0 using the value at offset 4 of the structure in a1 (shifted left by 2) to replace that field with the next pointer.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at a1 to d1, then shifts d1 left by 2, then copies an indexed entry from a0 to d1, then jumps to the address in a6.
- `frag_move_bra_4`: Short code fragment that copies the memory at an offset from a2 to the memory at an offset from a1, then jumps to another point in the code.
- `traverse_tree_and_check_sentinel`: Loops by indexing into a table in a0 using the value at offset 8 of the structure in a1 (shifted left by 2), replacing that field each iteration until the entry's second long matches the original root value at offset 0.
- `frag_moveq_lea_jsr_move_tst_bne_jmp`: Short code fragment that loads 7 into d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `query_resources_and_allocate_memory`: Makes three system calls via a5: command 60 stores a result at offset 48 of the structure in a1, command 64 (with an address derived from offset 176 of a4 shifted right by 2) stores at offset 52, and command 28 (using arguments from offsets 12 and 304) stores its result to offset 600 of a2.
- `frag_tst_bne_moveq_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then loads 255 into d1, then jumps to another point in the code.
- `frag_move_add_lsr_bra`: Short code fragment that copies 600 to d1, then adds a2 to d1, then shifts d1 right by 2, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `traverse_and_match_entry_chain`: Loads the long at offset 4 of the structure in a1, shifts left by 2, and uses it as an index into a table in a0 to replace offset 4 with the entry found there.
- `copy_entry_and_free_source`: Uses the values at offsets 0 and 4 of the structure in a1 (each shifted left by 2) as indices into a table in a0, copying the entry at the source index to the destination index.
- `copy_indexed_longwords_2`: Stores d2 at offset 68 of a1, compares d1 with this value, and if not greater, calculates new indices using a1 and d1 to copy longwords from a0 to a0 before updating an offset in a1.
- `frag_move_jmp`: Short code fragment that copies the memory at a1 to d1, then jumps to the address in a6.

### Alternate Reality - The City (1988)(Electronic Arts).adf:boot

- `initialize_resource_buffers`: Opens required libraries and allocates several memory blocks, including a large chunk for data and a smaller chunk for a secondary buffer.

### Alternate Reality - The City (1988)(Electronic Arts).adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
