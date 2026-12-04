# Game 4320 (magelore (1990)(j. podesta)[cr pns]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/04320). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901216 top-level bytes in 77 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 30 of 30 units identical (bytes and relocations), 5 raw-word lines |
| Functions named and described | pass, 1079 of 1079 named (6 author symbols), 1079 of 1079 described (447 by rule, 584 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 2335 of 2335 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 54424 bytes, 15 functions |
| Independent decoder cross-check (Ghidra against capstone) | 33281 of 33281 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 300014 |
| code | 99846 |
| data | 200031 |
| padding | 21261 |
| unused | 280064 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 759 | 12 |
| type | 6 | 230 | 17 |
| runback | 3 | 163 | 2 |
| assign | 2 | 435 | 7 |
| endcli | 2 | 208 | 3 |
| copy | 2 | 1277 | 51 |
| ml.music | 2 | 1021 | 33 |
| keytest | 3 | 1921 | 67 |
| piclink | 2 | 1869 | 46 |
| test | 2 | 1491 | 44 |
| editor2 | 2 | 2216 | 58 |
| magelore | 7 | 9410 | 239 |
| editor3 | 2 | 1893 | 41 |
| editor4 | 2 | 3353 | 87 |
| editor | 2 | 3929 | 250 |
| peek | 2 | 1561 | 48 |
| 8 | 1 | 2 | 1 |
| 8 | 1 | 2 | 1 |
| diskfont.library | 15 | 1040 | 50 |
| Magelore (1990)(J. Podesta)[cr PNS].adf:bootblock | 1 | 10 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 6 | 6 |
| magelore.o (raw code file, load address unknown) | 1 | 42 | 0 |
| ml.guild.o (raw code file, load address unknown) | 1 | 0 | 0 |
| piclink.o (raw code file, load address unknown) | 1 | 0 | 0 |
| ml.disk.o (raw code file, load address unknown) | 1 | 35 | 0 |
| ml.combat.o (raw code file, load address unknown) | 1 | 11 | 3 |
| ml.global.o (raw code file, load address unknown) | 1 | 0 | 0 |
| ml.inter.o (raw code file, load address unknown) | 1 | 348 | 8 |
| ml.people.o (raw code file, load address unknown) | 1 | 26 | 4 |
| ml.text.o (raw code file, load address unknown) | 1 | 23 | 0 |

## Cases handled

- 2 executed PCs run code whose absolute operand the game patches at run time (first an address): mapped to the file bytes they came from
- runtime segment an address: 3 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:c/type: Imploder (xfd) stream found by ancient scan (2068 -> 2284 bytes) but only 0 of 2 sampled windows are in reference RAM: not used
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/magelore.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.guild.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/piclink.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.disk.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.combat.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.global.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.inter.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.people.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- magelore (1990)(j. podesta)[cr pns]/Magelore (1990)(J. Podesta)[cr PNS].adf:f/ml.text.o: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 4 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 jump target, 1 immediate+address
- 8 never-loaded region(s), 51948 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `initialize_and_process_4` (peek): Initializes a global data structure, sets up signal handling, processes system messages, and handles file operations including opening and reading from a file specified in the message. Kind: disk/track check. Pass path: the branch where dos_Open succeeds and iRam01021a88 != 0, indicating successful file access and valid disk access.

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `frag_move_bra`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_entity_data`: Loads entity data from a table using a pointer offset, stores the result at a specific structure offset, and updates related counters and flags.
- `load_entity_data`: Loads entity data from a table using a pointer offset, stores the result at a specific structure offset, and updates related counters and fields based on calculations involving pointers and offsets.
- `update_entity_counter`: Increments a counter at offset 16 in a data structure and updates related fields based on calculations involving pointers and offsets.
- `update_entity_data`: Updates various fields in a data structure referenced through a pointer, including counters, flags, and memory locations based on calculations involving offsets and shifts.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_move_and_tst_beq_ori_moveq_cmp_blt`: Short code fragment that copies 128 to d1, then masks d1 with the memory at an offset from a1, then tests d1, then branches if the last result was zero, then merges an address into the memory at an offset from a1, then loads 133 into d1, then compares d1 with the memory at an offset from a1, then branches if the comparison was less, then jumps to another point in the code.
- `copy_and_initialize`: Copies data from one structure field to another, initializes multiple fields in a data structure with default values, and performs conditional memory clearing based on calculated offsets.
- `initialize_structure`: Initializes multiple fields in a data structure, clears specific memory locations based on calculated offsets, and sets default values for various counters and pointers.
- `initialize_and_process`: Initializes multiple global variables and performs conditional operations based on structure field values, including memory clearing and arithmetic operations.

### type

- `free_memory_blocks_loop`: Calls one routine, then calls the exec library's memory-free routine in a loop of three passes.
- `frag_move_lea_movea_adda_dbra_addq_rts`: Short code fragment that copies d6 to d7, then loads the address of a location in the code into a1, then copies the memory at a1 to a1, then adds a1 to a1 (2 times in a row), then loops back while counting down d7, then adds 4 to a1, then returns.
- `initialize_and_process_3`: Initializes a counter and processes data through multiple subroutine calls, updating memory locations based on loop iterations and conditional checks.
- `process_loop_2`: Processes a loop that iterates based on a counter value, updating memory locations and calling another routine.
- `frag_beq_movea_bsr_bra`: Short code fragment that branches if the last result was zero, then copies a3 to a1, then calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs two instructions (lea.l, moveq) and then falls through into the code that follows, with no return of its own.
- `frag_cmpa_beq_move_subq_bne_rts`: Short code fragment that compares a2 with a6, then branches if the last result was zero, then copies the memory just below a2 (moving a2 down) to the memory at a1 (advancing a1) (4 times in a row), then subtracts 2 from d0, then branches if the last result was not zero, then copies the memory just below a1 (moving a1 down) to d0, then returns.
- `decode_pattern_data_3`: Processes compressed pattern data by decoding bits from a source buffer and copying decoded bytes to a destination buffer, while managing carry flags and bit extraction.
- `frag_moveq_add_bne_move_addx_dbra_addq`: Short code fragment that loads 2 into d7, then adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d0 and the extend flag to d0, then loops back while counting down d7, then adds 6 to d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra`: Short code fragment that loads 5 into d0, then loads 3 into d7, then jumps to another point in the code.
- `frag_moveq_bra_2`: Short code fragment that loads 4 into d0, then loads 2 into d7, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 3 into d0, then loads 1 into d7, then jumps to another point in the code.
- `decode_pattern_bits`: Processes compressed pattern data by decoding bits from a source buffer and copying decoded bytes to a destination buffer, while managing carry flags and bit positions through multiple conditional branches.
- `frag_add_bne_move_addx_bra`: Short code fragment that adds d1 to d1, then branches if the last result was not zero, then copies the memory just below a0 (moving a0 down) to d1, then adds d1 and the extend flag to d1, then adds d2 and the extend flag to d2, then jumps to another point in the code.
- `decode_pattern_data_2`: Processes compressed pattern data by decoding bits from a source buffer and copying decoded bytes to a destination buffer, while managing carry flags and bit positions.
- `decode_pattern_data`: Processes compressed pattern data by decoding bits from a source buffer and copying decoded bytes to a destination buffer, while managing counters and pointers through multiple conditional branches.
- `frag_move_movem_bra`: Short code fragment that copies d0 to the memory just below a4 (moving a4 down), then copies d1 to the memory just below a4 (moving a4 down), then copies d2 to the memory just below a4 (moving a4 down), then restores saved registers from the stack, then jumps to another point in the code.

### runback

- `parse_runback_command`: Parses command-line arguments for background task execution, handling options like '-S' for setting a value and processing quoted strings.
- `skip_null_terminated_string`: Reads and discards bytes from a pointer until it reaches a null terminator, then makes two library calls and returns.

### assign

- `find_max_and_prepare_buffer_2`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_2`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `initialize_assignment`: Sets up assignment data by configuring pointers, clearing flags, and processing entity references based on conditional logic.
- `update_assignments_3`: Processes entity assignment data by updating linked list pointers, clearing flags, and performing conditional operations based on structure offsets.
- `update_magic_properties`: Updates magic-related properties in a data structure based on indexed table lookups and conditional checks, then performs additional operations on related entries.
- `update_assignments_2`: Updates linked list pointers and clears flags based on structure offsets, then performs multiple conditional operations involving global data.
- `update_assignments`: Updates linked list pointers and clears flags based on structure offsets, then performs multiple conditional operations involving global data and jump table dispatch.

### endcli

- `find_max_and_prepare_buffer_3`: Walks a linked list to find the maximum value in a field, writes a header with that value, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_3`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `update_sprite_data`: Updates sprite-related data in a structure pointed to by a1, including clearing a memory location and modifying counters based on calculated offsets, then performs a final jump through an unrecovered table.

### copy

- `find_max_and_prepare_buffer_4`: Walks a linked list to find the maximum value, writes a header, fills a buffer with sequential words, and sets up a stack frame for a subsequent call.
- `frag_move_bra_4`: Short code fragment that copies d1 to d0, then jumps to another point in the code.
- `update_character_counter_2`: Increments a counter in a data structure and compares it with another value, branching if the first is greater or equal.
- `load_character_data`: Reads character codes from a structured data buffer and updates counters based on the code values, then branches to another routine.
- `initialize_rendering`: Sets up rendering parameters by loading values from memory locations and invoking a graphics routine, then branches to update display state.
- `initialize_and_process_2`: Initializes a global variable with a fixed value and processes data through a loop, updating counters and handling specific byte values from a buffer.
- `process_character_code`: Reads a character code from a structured data buffer and performs conditional operations based on the code's value, updating counters and processing subsequent data elements.
- `update_character_counter`: Increments a counter in a data structure and compares it with another value, branching if the first is greater or equal.
- `frag_tst_bne_moveq_jmp`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then loads 0 into d1, then jumps to the address in a6.
- `update_character_data`: Updates character-related data based on calculated offsets and compares values with constants, modifying global variables accordingly.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `update_tile_reference`: Loads a byte from a calculated offset in a0 using values from a1 and a2, stores it in a global variable, and compares it with another value from a2 before branching.
- `check_character_codes`: Compares a value from a calculated offset with multiple constants and branches based on the comparison results, updating a global variable with a byte from the buffer.
- `frag_moveq_add_bra_2`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_nop_tst_bne_moveq_move_bra`: Short code fragment that pauses for one no-operation step, then tests d1, then branches if the last result was not zero, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `update_counter`: Updates a counter in memory and performs a comparison with another value before branching to a different routine.
- `frag_addq_move_add_lsl_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then adds the memory at an offset from a2 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then jumps to the address in a6.
- `frag_move_cmp_bgt_moveq_bra`: Short code fragment that copies the memory at an offset from a2 to d1, then compares d1 with the memory at an offset from a2, then branches if the comparison was greater, then loads 255 into d2, then copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_addq_move_lsl_add_moveq_jmp`: Short code fragment that adds 1 to the memory at an offset from a2, then copies the memory at an offset from a2 to d1, then shifts d1 left by 2, then adds the memory at an offset from a2 to d1, then loads 0 into d2, then copies an indexed entry from a0 to d2, then copies d2 to the memory at an offset from a2, then jumps to the address in a6.
- `check_condition`: Compares a value from memory with a constant and calls a routine if they are not equal, then calls the same routine twice more.
- `frag_move_moveq_lea_jsr_bra`: Short code fragment that copies the memory at an offset from a2 to the memory at a1, then copies the memory at an offset from a2 to the memory at an offset from a1, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then copies the memory at a1 to d1, then jumps to the address in a6.
- `frag_moveq_lea_jsr_move_jmp`: Short code fragment that loads 32 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d2, then loads 20 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then copies the memory at a1 to d1, then jumps to the address in a6.
- `process_data`: Calls a routine to process data, stores a value in memory, and conditionally sets another memory location based on a comparison result.
- `process_character_codes`: Compares a value from memory with several constants and branches to different locations based on the comparison results, setting a global variable to -1 in some cases.
- `handle_special_values`: Clears a memory location, calls a routine multiple times, and conditionally stores values based on comparisons with specific constants from another memory location.
- `copy_byte_to_offset`: Calculates a byte offset using a value from a global structure, copies a byte from another global structure to a memory location at that offset, then updates values in two global structures before calling another routine.
- `frag_move_moveq_lea_jsr_bra_2`: Short code fragment that copies the memory at an offset from a2 to d2, then copies the memory at an offset from a1 to d1, then loads 24 into d0, then loads the address of the memory at an offset from a4 into a4, then calls the routine whose address is in a5, then jumps to another point in the code.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `copy_and_compare`: Copies bytes from one memory location to another, updates a counter, and continues looping until the copied value is zero.
- `frag_nop_move_tst_bne_jmp`: Short code fragment that pauses for one no-operation step, then copies d1 to the memory at an offset from a1, then tests d1, then branches if the last result was not zero, then copies d2 to d1, then jumps to the address in a6.
- `frag_bra_3`: Short code fragment that jumps to another point in the code.
- `load_and_branch`: Loads a byte from memory, stores it in a register, checks if the loaded value is non-zero, and branches back to itself if true.
- `initialize_and_copy_data`: Clears several memory locations, copies data from one location to another, and performs bitwise operations on values before storing results in memory.
- `execute_functions`: Calls three routines through a register with different parameters, performs a bitwise NOT operation on a value from memory, and jumps to another location.
- `copy_and_update`: Copies bytes from one location to another, updates several memory locations, and continues looping while updating a counter.
- `frag_move_add_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then adds the memory at an offset from a1 to d1, then copies the memory at a1 to d2, then shifts d2 left by 2, then copies d1 to an indexed entry from a0, then jumps to the address in a6.
- `process_loop`: Copies data between memory locations, calls a routine multiple times in a loop, and stores updated values at calculated addresses.
- `indirect_jump_stub`: Jump stub: passes control to an address held in or computed from register a6, so the target is only known at run time.
- `initialize_and_call`: Initializes a counter, calls routines with different parameters, and conditionally updates memory locations based on the counter's value.
- `frag_move_lsl_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at an offset from a2 to an indexed entry from a0, then copies the memory at an offset from a1 to d1, then shifts d1 left by 2, then copies the memory at a1 to an indexed entry from a0, then copies the memory at an offset from a1 to the memory at an offset from a2, then jumps to the address in a6.
- `copy_and_process_structure`: Copies data between structures, performs bit shifting operations on a value, and calls another routine to process the copied data before jumping to an address in register a6.
- `frag_moveq_jmp`: Short code fragment that loads 0 into d1, then jumps to the address in a6.
- `frag_moveq_move_tst_beq_lsl_bra`: Short code fragment that loads 255 into d4, then copies d4 to the memory at an offset from a1, then tests d3, then branches if the last result was zero, then copies d3 to d5, then shifts d5 left by 2, then copies an indexed entry from a0 to the memory at an offset from a1, then copies d3 to the memory at an offset from a1, then jumps to another point in the code.
- `initialize_and_copy_data_2`: Initializes various data fields in a structure by copying values from other locations, performs conditional checks on flags and pointers, and calls routines to process different parts of the data.
- `initialize_and_call_2`: Initializes registers with zero values and performs a series of memory operations including loading, shifting, and storing values before calling other routines to process audio data.
- `compare_and_branch`: Compares values from memory with a constant and branches to different routines based on the comparison result, while performing bit shifts and loading data into memory locations.
- `update_memory_pointers`: Updates memory pointers based on calculated offsets and performs bit shifts to prepare data for a subsequent call to another routine, clearing a specific memory location after the operation.
- `initialize_audio_processing`: Initializes audio data processing by loading values from memory, performing bit shifts, and calling a routine with specific parameters.
- `process_audio_data_3`: Processes audio data by loading values from memory, performing calculations with a multiplier, and calling another routine to handle the processed data before jumping to an address in register a6.

### ml.music

- `initialize_audio_system_3`: Initializes audio system components by parsing input data, setting up memory buffers, and configuring hardware registers based on parsed values.
- `cleanup_and_exit_7`: Saves the return address, checks for and processes a library pointer, calls several system functions, and restores the stack before returning.
- `frag_lea_moveq_jsr_move_beq_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `initialize_audio_system`: Initializes audio system components by opening required libraries, setting up message ports, and configuring hardware registers for sound processing.
- `find_free_memory_slot`: Scans a table for the first unused entry, sets a flag when found, and returns a pointer to the allocated memory block.
- `allocate_memory_block_2`: Allocates memory using a system call and stores the result in a global table at an offset calculated from a register value, then returns the allocated pointer.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `free_memory_block_4`: Frees memory using a system call and clears the corresponding entry in a global table, but only if a condition is met based on pointer comparison.
- `free_memory_block`: Frees memory using a system call and clears the corresponding entry in a global table, but only if a condition is met.
- `cleanup_memory_blocks`: Iterates through a memory management table to free allocated blocks, calls CloseLibrary for message ports, and releases signal bits for each block.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_read`: Validates a data structure pointer, reads file data using a handle, and performs conditional file operations based on flags in the structure.
- `parse_and_initialize_audio_2`: Parses input text to extract string tokens, stores them in a global array, and initializes audio system components including hardware registers and message ports.
- `validate_and_process_loop`: Iterates through a linked list of data structures using a counter, checks specific bit flags in each structure, and calls another routine with calculated values when conditions are met.
- `append_bounded_string`: Appends up to a limit of characters from a source string to the end of a destination string, writes a terminating zero, and returns the destination.
- `free_all_memory_blocks`: Iterates through a linked list of memory blocks, frees each one using a system call, and resets the head pointer and counter.
- `read_file_chunk`: Reads a chunk of data from a file handle using a seek operation and validates the result, returning an error code if the operation fails or a valid pointer otherwise.
- `validate_and_process`: Checks flags in a data structure, calculates a length difference, and if conditions are met, calls another routine with the calculated value and additional parameters from the structure.
- `write_with_error_handling`: Writes data using a file handle and manages error states by clearing a flag, calling a signal processing routine, and setting an error code in a global variable when the write operation fails.
- `seek_with_positioning`: Performs a seek operation on a file handle with different positioning behaviors based on input parameters, updates a global error flag, and returns calculated position values for various seek modes.
- `free_msgport_signal_and_memory`: Removes the message port from the exec list if its name is set, marks it invalid, frees its signal bit and releases its thirty-four byte memory block.
- `close_file_handle_6`: Closes a file handle using the operating system call and returns zero without performing any additional operations or checks.
- `open_intuition_library_6`: Checks if a library is already open, opens the intuition library if needed, copies a string from one location to another, and prepares parameters for a system call.
- `check_and_limit_value`: Checks a byte value against a threshold and limits it to a maximum value, then calculates an address offset for memory access.
- `copy_and_write_data_2`: Copies data from one memory location to another, updates a task structure pointer, writes debug information to a file handle when available, and returns an error code based on the success of the write operations.
- `open_intuition_and_display`: Verifies if a library is open, opens it if necessary, sets up memory pointers, and calls a system function to display an interface dialog with specific parameters.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `allocate_and_initialize_structure`: The routine allocates memory for a structure, populates its fields with provided arguments and system values, and inserts it into a linked list.
- `validate_and_get_pointer`: Validates an index against a limit, checks if a table entry is non-zero, and returns either a calculated pointer or a default value.
- `check_signal_and_process`: Sets a signal mask, checks the result, and conditionally calls another routine based on the signal status before returning a value.
- `frag_bsr_rts`: Short code fragment that calls another routine, then returns.
- `display_user_interface_request`: Calls a system function to display a user interface dialog with specified parameters and returns the result.

### keytest

- `initialize_and_process_input`: Initializes a data structure at offset 0 of a global area, processes input from a message port, and handles file operations based on received messages.
- `cleanup_and_exit_2_2`: Saves the return address, processes a library pointer, calls several system functions, handles message processing, and restores the stack before returning.
- `frag_lea_moveq_jsr_move_beq_rts_2`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `process_input_character`: Reads a byte from a memory location, compares it against specific values, and performs conditional operations including calling another routine with parameters.
- `process_input_characters_2`: Handles input character processing by checking bit flags, updating counters, and storing processed characters in a buffer with specific conditions based on character values.
- `frag_jmp`: Short code fragment that jumps to another point in the code.
- `frag_jmp_2`: Short code fragment that jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `load_validate_and_write`: Loads and validates a table entry, checks a flag in the entry, writes data to a file if the flag is set, and returns a status code.
- `parse_and_initialize`: Initializes multiple memory locations with default values, processes input characters through a lookup table, and performs conditional jumps based on character comparisons to handle different parsing scenarios.
- `frag_ori_bra`: Short code fragment that merges 0 into the memory just below a3 (moving a3 down), then merges 32 into the memory just below a0 (moving a0 down), then jumps to another point in the code.
- `frag_ori_moveq_bra`: Short code fragment that merges 0 into the memory at an offset from a3, then merges 0 into the memory at an offset from a5, then loads 1 into d7, then jumps to another point in the code.
- `frag_moveq_bra_4`: Short code fragment that loads 1 into d6, then jumps to another point in the code.
- `frag_moveq_bra_5`: Short code fragment that loads 1 into d5, then jumps to another point in the code.
- `parse_and_process_input`: Increments a pointer, compares byte values with constants, updates memory locations, and calls parsing routines based on input character sequences.
- `frag_ori_andi_bset_bra`: Short code fragment that merges 24576 into the memory just below a3 (moving a3 down), then masks the memory at an offset from a2 with 115, then sets bit d0 of the memory at an offset from a0, then jumps to another point in the code.
- `frag_tst_beq_movea_lea_move_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then jumps to another point in the code.
- `frag_movea_lea_move_bra`: Short code fragment that copies the memory at a2 to a0, then loads the address of the memory at an offset from a0 into a1, then copies a1 to the memory at a2, then copies the memory at a0 to d0, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `update_and_copy_pointer`: Updates a pointer in a structure and copies data from one location to another based on the updated pointer value.
- `update_pointer_and_copy_2`: Updates a memory pointer and copies data between locations based on calculated offsets, then performs conditional operations on the copied data.
- `update_and_copy_pointer_2`: Updates a pointer in a structure and copies data from one location to another based on the updated pointer value, similar to routine R3.
- `update_pointer_and_copy`: Updates a pointer and copies data from one memory location to another based on calculated offsets, then performs conditional operations on the copied data.
- `process_string_with_loop`: Processes a string by calculating its length, updating internal counters, and executing character-by-character operations with conditional logic.
- `initialize_and_update_counter`: Initializes a counter to one, updates a pointer, copies data from memory to another location, and sets up a loop for processing.
- `parse_formatted_string`: Iterates through a string, calling a routine or skipping characters when a percent sign or a double percent sign is encountered, and passes characters to a routine.
- `parse_input_strings`: Parses input strings into an array of pointers, handling quoted substrings and whitespace separation, then initializes file handles for input/output operations.
- `initialize_and_configure_structure`: Initializes a structure by checking conditions, calling a system function to allocate memory, and updating various fields based on the result.
- `append_byte_to_buffer_3`: Appends a byte value to a managed buffer structure, updating the buffer's pointer and capacity tracking while handling overflow conditions and recursive operations.
- `process_file_handles_loop`: Iterates through a linked list of file handle structures using a counter, checks specific bit flags in each handle, and calls another routine with data from the handle when conditions are met.
- `process_key_input`: Reads a byte from a pointer, checks a bit in a table, and if set subtracts 32 from the byte before storing it back.
- `append_bounded_string_2`: Appends up to a limit of characters from a source string to the end of a destination string, writes a terminating zero, and returns the destination.
- `convert_long_to_decimal_string`: Repeatedly divides the long value by ten, stores each remainder plus character zero on the stack, then copies the digits in reverse into the destination buffer and null-terminates it.
- `format_number_as_octal`: Converts an unsigned value to octal digits by repeatedly taking its low three bits, stores the digits in a temporary stack buffer, then copies them in reverse order into the buffer given in the first argument, terminates the string with a zero byte, and returns the digit count.
- `format_uint_as_hex_string`: Converts the unsigned long in the second argument to lowercase hexadecimal digits using a lookup table, writes them reversed into the caller's buffer, null-terminates it and returns the character count.
- `parse_decimal_string_to_long`: Scans the string argument for an optional sign and decimal digits, accumulates the value in d1, stores the long through the second pointer and returns the number of characters consumed.
- `allocate_memory_block_3`: Allocates a memory block of specified size, updates linked list pointers, and returns a pointer to the allocated memory.
- `read_and_validate_entry`: Reads data from a file using a handle, validates the entry against a limit, and returns a pointer to the entry or zero.
- `update_character_buffer`: Increments a counter, decrements another counter, and stores a byte in a buffer if the counter is positive.
- `frag_move_moveq_pea_jsr_addq_rts`: Short code fragment that copies d7 to d0, then loads 0 into d1, then copies d0 to d1, then pushes the address of the memory at an offset from a4 onto the stack, then copies d1 to the stack, then calls another routine, then adds 8 to a7, then copies d0 to d1, then copies the top of the stack to d7, then returns.
- `format_string_and_parse`: Initializes a global counter, processes a formatted string through a parsing routine, and returns the final value of the counter after processing.
- `free_memory_chain_2`: Frees all memory blocks in a linked list by calling FreeMem for each block and clearing the list pointers.
- `load_and_validate_entry_2`: Loads a table entry using a file seek operation and validates the result, returning -1 if validation fails or the entry pointer otherwise.
- `allocate_memory_node`: Allocates a memory node, initializes its fields, and inserts it into linked lists for tracking.
- `allocate_memory_block_5`: Allocates a memory block of specified size by searching through a linked list, updating pointers and sizes, or allocating a new block if no suitable existing block is found.
- `frag_move_jsr_addq_rts`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `validate_and_write_file_2`: Checks file handle validity and specific flag bits in a structure, calculates a difference between two values, and calls another routine with the difference and additional parameters when conditions are met.
- `write_file_with_error_handling`: Writes data to a file using the dos library, sets error flags in a global variable when the operation fails, and updates a status counter in another global variable.
- `seek_file_with_error_handling`: Seeks to a position in a file using the dos library, handles errors by setting error flags in a global variable, and adjusts the return value based on the seek mode parameter.
- `read_file_with_error_handling`: Reads data from a file using the dos library, sets error flags in a global variable when the operation fails, and returns the number of bytes read or -1 on failure.
- `close_file_handle_7`: Closes a file handle using the dos library and returns zero regardless of success or failure.
- `initialize_intuition_library`: Initializes the intuition library if not already open, copies a string from a global buffer to local storage, sets up a pointer to that local storage, and displays a user interface dialog with specific parameters.
- `compute_fixed_point_product`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `divide_signed_numbers`: Performs division of two signed 32-bit numbers using a normalized fixed-point method with sign handling.
- `normalize_fixed_point_divide`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `check_and_limit_value_2`: Checks a byte value against a threshold and limits it to a maximum value, then calculates an address offset for memory access.
- `copy_and_display_text`: Copies bytes from one memory location to another in a loop, then checks for a specific task and displays text through the dos library if found.
- `display_intuition_request_4`: Checks if the intuition library is initialized, sets up a pointer to local storage, and displays a user interface dialog with specific parameters, returning 0 on success or -1 on failure.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_lookup_entry_2`: Validates an index against a limit, checks if a table entry exists, and returns a pointer to the entry or zero.
- `check_signal_and_execute_6`: Sets a signal mask, checks if the signal is set, and if so, executes a function pointed to by a global variable if it's not null, returning 1 if successful or 0 otherwise.
- `frag_bsr_rts_2`: Short code fragment that calls another routine, then returns.
- `display_user_interface_request_2`: Calls the intuition library's AutoRequest function with window and text parameters to display a user interface dialog.
- `frag_lea_move_rts`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `handle_keyboard_input`: Reads keyboard input from CIA registers, processes key events, and updates keyboard state variables in memory.
- `frag_lsr_lea_moveq_move_addq_movem_jmp`: Short code fragment that shifts d0 right by 1, then loads the address of a fixed memory address into a0, then loads 0 into d1, then copies a fixed memory address to d1, then copies d0 to an indexed entry from a0, then adds 1 to d1, then copies d1 to a fixed memory address, then restores saved registers from the stack, then jumps to another point in the code.
- `frag_move_rts`: Short code fragment that copies a fixed memory address to a fixed memory address, then returns.

### piclink

- `initialize_and_process_5`: Initializes a data structure at offset 632 of a global variable, processes system messages, and handles file operations including opening and setting the current directory based on message content.
- `cleanup_and_exit_8`: Calls a function pointed to by a global variable if it's not null, closes a library, exits interrupts, forbids further operations, and replies to a message if one is pending.
- `frag_lea_moveq_jsr_move_beq_rts_3`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `read_and_process_file_data`: Reads data from a file into a global buffer, processes each line to extract filenames, opens those files, allocates memory blocks for file data structures, and links them together in a list.
- `validate_and_process_data_loop_2`: Validates data structures in a linked list, frees memory blocks when conditions are met, and processes pointers to update structure references.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_write_file`: Initializes registers for file processing, calls a routine to load data, validates the result, and based on flags in the data structure, performs additional operations including writing to a file and handling errors.
- `process_input_characters`: Iterates through input characters until null terminator, decrements a counter, and appends each character to a managed output buffer while handling overflow conditions.
- `parse_input_sequence`: Processes input characters in a loop, handling special sequences starting with a percent sign by comparing against a lookup table and dispatching to specific handlers.
- `frag_ori_bra_2`: Short code fragment that merges 24576 into the memory just below a4 (moving a4 down), then merges 120 into the memory at a0, then jumps to another point in the code.
- `frag_ori_movea_move_bra`: Short code fragment that merges 24576 into an indexed entry from a0, then merges 24576 into an indexed entry from a3, then copies the memory at an offset from a5 to a0, then copies the memory at a0 (advancing a0) to a2, then copies a0 to the memory at an offset from a5, then jumps to another point in the code.
- `decode_hex_string`: Decodes a packed nibble value into hexadecimal characters and stores them in a buffer in reverse order.
- `frag_clr_bra`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `parse_and_open_files`: Parses input strings into an array of pointers, opens files based on the parsed data, and configures system resources for audio processing.
- `initialize_object_data`: Initializes object data fields based on conditions from a structure, sets a global counter to 12 when initialization fails, and clears specific bits in the structure's memory.
- `append_byte_to_buffer_4`: Appends a byte value to a managed buffer, updating the buffer pointer and handling capacity management based on flags and conditions in the structure.
- `validate_and_process_data_loop`: Iterates through a linked list of data structures using a counter, checks specific bit flags in each structure, and calls another routine with data from the structure when conditions are met.
- `append_bounded_string_9`: Appends characters from one string to another up to a specified limit, writes a null terminator at the end, and returns the destination string pointer.
- `strcpy_copy_until_null`: Copies bytes from the source string pointer to the destination pointer one at a time until a null byte is copied, then returns the destination pointer in d0.
- `compare_c_strings`: Compares two null-terminated strings byte by byte.
- `format_signed_int_as_decimal_string`: Converts the signed long in the second argument to decimal digits on the stack, prepends a minus sign for negatives, copies the digits into the caller's buffer, null-terminates it and returns the length.
- `allocate_memory_block_4`: Allocates a memory block of specified size, updates linked list pointers in a global structure, and handles memory fragmentation by merging adjacent blocks when possible.
- `validate_and_process_4`: Validates a file handle and processes data using seek and read operations, setting error flags in a global variable when operations fail.
- `free_memory_list`: Frees all memory blocks in a linked list starting from a global pointer, clears the list head and tail pointers after freeing, and returns immediately if the list is empty.
- `validate_and_seek`: Validates a table index, seeks to a file position, and checks a global error flag before returning a result.
- `allocate_memory_node_2`: Allocates a new memory node with specified size, initializes its fields, links it into a global linked list, and returns a pointer to the data portion of the allocated block.
- `allocate_memory_block_7`: Allocates a memory block of specified size by searching through a linked list, updating pointers and sizes, or allocating a new block if no suitable existing block is found.
- `frag_move_jsr_addq_rts_2`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `validate_file_data`: Processes a data structure pointed to by a3, checks specific bit flags in byte at offset 27, calculates a difference between two long values, and calls another routine with the calculated difference and other parameters when conditions are met.
- `write_file_with_signal_handling`: Writes data to a file using the dos library, handles signals by calling another routine, sets error flags in a global variable when the operation fails, and updates a status counter.
- `seek_file_with_signal_handling`: Seeks to a position in a file using the dos library, handles signals by calling another routine, sets error flags in a global variable when the operation fails, and adjusts the return value based on the seek mode parameter.
- `read_file_with_signal_handling`: Reads data from a file using the dos library, handles signals by calling another routine, sets error flags in a global variable when the operation fails, and returns the number of bytes read or -1 on failure.
- `close_file_and_exit`: Checks a global flag and calls a library function if the flag is non-zero, then closes a file handle and returns zero.
- `load_library_and_copy_string_2`: Loads a library if not already loaded and copies a string from a buffer to a local array, then sets a pointer to the local array.
- `compute_fixed_point_product_2`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `perform_signed_division`: Performs division of two signed 32-bit integers with sign handling, calls another routine for the actual division calculation, and returns the result in d0 register.
- `normalize_fixed_point_divide_2`: The routine divides a 32-bit dividend in d0 by a 32-bit divisor in d1 using a normalized fixed-point method.
- `check_debug_flag`: Reads a byte from a global variable, compares it with 79, and stores 79 in the byte if it is less than 79.
- `write_debug_data`: Copies data from one buffer to another, clears a memory location, writes debug information to a file handle, and returns an error code.
- `open_intuition_library_7`: Checks if a library pointer is zero, opens the intuition library if needed, stores the library handle in a global variable, and calls another routine with multiple parameters including window and text elements.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_access_table_entry_3`: Validates an index against a global limit, checks if a table entry exists at that index, sets a global error code when validation fails, and returns a pointer to the table entry.
- `check_signal_and_call_2`: Checks for a specific signal bit pattern and calls a function pointer if the pattern matches, returning the result of that call or zero if no call is made.
- `frag_bsr_rts_3`: Short code fragment that calls another routine, then returns.
- `display_intuition_request_3`: Calls the intuition library's AutoRequest function with multiple parameters including window, text elements, and numeric values, then returns the result of that library call.

### test

- `initialize_and_process_6`: Initializes global data structures and processes system messages, handling directory changes and file operations based on message content.
- `cleanup_and_exit_9`: Handles library cleanup by closing libraries, manages interrupt handling, and performs message reply operations before returning to the caller.
- `frag_lea_moveq_jsr_move_beq_rts_4`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `process_display_string`: Iterates through a string buffer, processes format specifiers using another routine, and copies the result to a global variable location before returning a pointer to it.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `load_and_validate_entry`: Loads an entry using a validation routine, checks a flag in the loaded structure, and performs conditional file operations based on the flag's state.
- `fall_through_entry_2`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `process_string_characters_2`: Processes characters from a string by decrementing a counter, storing characters in a buffer when space is available, and calling another routine to handle end-of-string conditions.
- `process_format_string`: Iterates through a character buffer, handles format specifiers starting with '%', validates character codes against a lookup table, and either jumps to a routine or stores characters in another buffer based on validation results.
- `frag_ori_bra_3`: Short code fragment that merges 24576 into the memory just below a4 (moving a4 down), then merges 120 into the memory at a0, then jumps to another point in the code.
- `frag_ori_movea_move_bra_2`: Short code fragment that merges 24576 into an indexed entry from a0, then merges 24576 into an indexed entry from a3, then copies the memory at an offset from a5 to a0, then copies the memory at a0 (advancing a0) to a2, then copies a0 to the memory at an offset from a5, then jumps to another point in the code.
- `convert_hex_to_string`: Converts a hexadecimal value into a string representation by extracting nibbles, mapping them to characters from a lookup table, and storing the result in a buffer with null termination.
- `frag_clr_bra_2`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `parse_and_load_entries`: Parses input text into entries, stores pointers to each entry in a table, and initializes audio system components by opening required libraries and setting up message ports.
- `check_entity_state`: Checks conditions in an entity structure and updates its state based on those conditions, then returns a status value.
- `append_byte_to_buffer`: Appends a byte value to a managed buffer, updating the buffer's pointer and handling capacity management based on flags and conditions.
- `iterate_and_process_entries`: Iterates through a table of entries using a counter, checks flags in each entry, and calls another routine with data from the entry when certain conditions are met.
- `copy_string_bounded`: Copies characters from a source string to a destination string up to a specified limit, appends a null terminator, and returns the destination string pointer.
- `format_signed_int_as_decimal_string_2`: Converts the signed long in the second argument to decimal digits on the stack, prepends a minus sign for negatives, copies the digits into the caller's buffer, null-terminates it and returns the length.
- `update_memory_link`: Updates linked list pointers in a memory management structure when allocating a block of specified size, handling cases where the block fits between existing nodes or merges with adjacent blocks.
- `read_and_validate_file_data`: Reads file data using a DOS library call, validates the result against a global error flag, and returns the number of bytes read or -1 if an error occurred.
- `free_memory_list_2`: Frees all memory blocks in a linked list starting from a global pointer, clears the list pointers, and updates global memory tracking variables.
- `validate_and_index_2`: Checks if a value is within valid bounds and if a corresponding entry exists, then calculates and returns a memory address offset.
- `create_memory_block`: Allocates memory for a new block, initializes its header fields, links it into a global memory management structure, and returns a pointer to the data area.
- `allocate_memory_block_8`: Allocates memory for a block of specified size, manages linked list pointers in a memory management structure, and returns a pointer to the allocated block.
- `frag_move_jsr_addq_rts_3`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `validate_and_process_entry`: Checks flags in a structure, calculates a difference between two values, and calls a routine with the difference and other parameters when the difference is non-zero.
- `write_file_data`: Writes data to a file handle using DOS library calls, handles error conditions by setting global error codes, and updates status flags upon completion.
- `seek_file_position`: Seeks to a specific position in a file using DOS library calls, handles error conditions by setting global error codes, and returns the calculated file position.
- `read_file_data`: Reads data from a file handle using DOS library calls, handles error conditions by setting global error codes, and returns the number of bytes read.
- `close_file_handle`: Closes a file handle using DOS library calls and returns immediately without additional processing.
- `open_intuition_library_8`: Opens the intuition.library using exec.OpenLibrary if not already open, copies a string from a global structure to a local buffer, and calls two routines with various parameters.
- `compute_fixed_point_product_3`: The routine takes two 32-bit fixed-point values from registers and returns their product as a 32-bit fixed-point value.
- `normalize_fixed_point_divide_8_2`: Performs 32-bit division with normalization, returning a 64-bit result where the quotient is in the high 32 bits and remainder in the low 32.
- `normalize_fixed_point_divide_8`: Performs 32-bit division with normalization, returning a 64-bit result where the quotient is in the high 32 bits and remainder in the low 32 bits.
- `load_and_validate_value`: Loads a byte from a memory location, compares it with a constant, and stores the larger of the two values in a register before branching to another routine.
- `copy_and_write_2`: Copies bytes from one memory area to another based on a counter, writes a newline character to a global buffer, and then calls another routine with multiple parameters.
- `open_intuition_library_and_call`: Opens the intuition.library using exec.OpenLibrary if not already open, stores a pointer to a local buffer in a global variable, calls a routine with multiple parameters, and returns based on the routine's result.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_index`: Checks if a value is within valid bounds and if a corresponding entry exists, then calculates and returns a memory address offset.
- `check_signal_condition`: Calls the Amiga OS SetSignal function to check for specific signal conditions, performs bitwise operations on the result, and returns a value based on whether certain conditions are met or calls another routine with a parameter.
- `frag_bsr_rts_4`: Short code fragment that calls another routine, then returns.
- `call_auto_request`: Saves registers, retrieves a function pointer from a global structure, passes several parameters including window and text pointers, calls the intuition library function, and restores the saved registers before returning.

### editor2

- `initialize_editor_5`: Initializes editor data structures and sets up system communication channels, then processes input messages from the operating system.
- `cleanup_and_exit`: Performs cleanup operations including closing a library, exiting interrupt context if needed, forbidding interrupts, and replying to a message before returning a value.
- `frag_lea_moveq_jsr_move_beq_rts_5`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `clear_memory_blocks`: Clears memory blocks by setting their contents to zero, then opens several system libraries and allocates a memory block for display purposes.
- `initialize_editor_2`: Initializes editor components by setting up file operations, memory allocations, and graphical data structures.
- `validate_tile_coordinates`: Checks if given tile coordinates are within valid ranges and performs boundary validation for tile data processing, returning early if conditions are not met.
- `iterate_tile_coordinates`: Performs nested loops with counters d6 and d7, validates coordinate ranges, prepares parameters for another routine call, and handles stack operations before incrementing the inner loop counter.
- `frag_addq_bra`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_tile_data_2`: Processes tile data using a lookup table, calculates memory offsets based on input values, performs bit manipulation to determine coordinates, and calls another routine with calculated parameters for each iteration.
- `function_epilogue_8`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `iterate_even_coordinates`: Iterates through coordinate pairs with specific increment patterns, validates coordinate ranges, prepares parameters for another routine call, and handles stack operations before incrementing the loop counter.
- `frag_addq_bra_2`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_9`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `fill_tile_data`: Iterates through a grid of 8 rows and 32 columns to fill tile data, performing memory operations for each cell.
- `calculate_memory_offset`: Performs arithmetic operations on input values, calls division routines to calculate coordinates, combines results into a memory offset, stores the final value at a specific location in memory, and returns a calculated result.
- `calculate_coordinates`: Calculates memory offsets based on input values and performs bit manipulation to determine coordinates for data access.
- `copy_tile_data`: Copies 4 bytes at a time from a source address to a destination address, with nested loops iterating 8 times for rows and 4 times for columns.
- `copy_tile_data_reverse`: Copies 4 bytes at a time from a destination address to a source address, with nested loops iterating 8 times for rows and 4 times for columns.
- `process_file_operations`: Manages file I/O operations by calling DOS library functions with specific parameters.
- `handle_message_queue`: Retrieves a message from a message queue using GetMsg, stores message data fields into global variables, and replies to the message using ReplyMsg.
- `read_and_process_file`: Reads data from a file handle into a buffer and decodes it using a series of operations that involve shifting, adding, and copying bytes based on values read from the file.
- `compare_strings`: Compares bytes from two string pointers up to a specified count, returning a negative value if first string is less than second, zero if equal, or positive if greater.
- `unpack_color_data`: Unpacks 3-byte color values from input data, extracts and combines nibbles into 16-bit color values, and stores them in a table at offset 80 of a structure.
- `read_and_decode_data`: Reads data from a file handle into a buffer and decodes it using a series of operations that involve shifting, adding, and copying bytes based on values read from the input stream.
- `initialize_display`: Initializes screen and window resources by calling OpenScreen, OpenWindow, and RethinkDisplay, then sets up color plane pointers for the display.
- `update_screen_buffer`: Updates a screen buffer by processing 32 entries, extracting and combining fixed-point values, and writing results to a memory location.
- `process_io_operations`: Performs multiple file I/O operations using DOS library calls, including opening, reading, and writing data to files.
- `convert_integer_to_string`: Converts a signed integer value into its string representation using base-10 division and character conversion.
- `process_file_operations_2`: Checks stack pointer against a global value, then opens a file using a constant mode, reads data into a buffer, and closes the file.
- `write_file_data_7`: Opens a file for writing using DOS library calls, writes a fixed amount of data from memory to the file, and then closes the file handle.
- `allocate_memory_block_9`: Allocates memory using exec library calls for a block identified by an index.
- `free_memory_block_2`: Frees a previously allocated memory block by finding its index in a table, calling exec FreeMem with the block address and size, and clearing the table entry.
- `close_resources`: Closes multiple system resources including a window, screen, and several libraries, then frees memory blocks pointed to by a table.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `evaluate_nested_condition`: Checks the return value of a routine and, if non-zero, checks a bitmask in a memory location to decide whether to call another routine with specific parameters, while also checking a global flag.
- `parse_input_tokens`: Parses input text into tokens, handling quoted strings and whitespace separation, then initializes audio system components including message ports and hardware registers.
- `process_conditions`: Iterates through a linked list of conditions, checking bit flags and calculating differences between values to determine which entries should be processed.
- `append_bounded_string_3`: Appends characters from a source string to a destination string up to a specified limit, writes a terminating zero, and returns the destination pointer.
- `free_memory_blocks`: Frees all memory blocks in a linked list starting from a global variable, clears the head pointer and tail pointer after freeing.
- `traverse_table_with_error_check`: Checks a routine return value and, if valid, calls another routine using a pointer retrieved from a table, while monitoring a global error flag.
- `process_condition_list`: Iterates through a linked list of conditions, checking bit flags and calculating differences between values to determine which entries should be processed.
- `write_file_data_2`: Writes data to a file handle using a system call, clears a flag in a global structure, and updates error information if the write fails.
- `seek_file_position_2`: Seeks to a specific position in a file based on input parameters, updates a global error flag, and returns a calculated file offset.
- `close_file_handle_2`: Closes a file handle using a system call and returns zero regardless of the operation result.
- `setup_request_dialog`: Initializes an auto-request dialog by opening the intuition library if needed, copying text data into a local buffer, setting up dialog parameters, and calling the display function.
- `compute_fixed_point_product_4`: Computes the product of two 32-bit fixed-point values by multiplying high and low parts, combining cross terms, and returning a 32-bit fixed-point result.
- `handle_signed_division`: Handles division of signed 32-bit integers by checking signs, calling a fixed-point division routine, and adjusting results based on sign combinations.
- `normalize_fixed_point_divide_3`: Divides a 32-bit dividend by a 32-bit divisor using normalized fixed-point method, returning a 64-bit result with quotient in high 32 bits and remainder in low 32 bits.
- `validate_input_range`: Validates input data against a maximum threshold by comparing a value read from memory with a constant.
- `output_debug_info`: Copies data between memory locations, writes debug information to a file descriptor obtained from a task structure, and returns a specific error code.
- `open_intuition_library_2`: Opens the intuition library if not already open, sets up dialog parameters, and calls a display function to show an auto-request dialog box.
- `function_epilogue_10`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_lookup_table_entry`: Validates an index against table bounds, checks if a table entry exists, and returns either the valid entry address or sets an error code.
- `check_signal_and_execute`: Checks for specific signal bits using a system call, executes a routine if conditions are met, and returns a result based on whether the executed routine succeeded.
- `frag_bsr_rts_5`: Short code fragment that calls another routine, then returns.
- `display_auto_request_dialog`: Displays an auto-request dialog box with specified window and text parameters using the intuition library's AutoRequest function.

### magelore

- `initialize_game`: Initializes game data structures, sets up system resources including memory allocation and message handling, and processes input from the operating system.
- `cleanup_and_exit_2`: Performs cleanup operations including closing a library, exiting interrupt context if needed, forbidding interrupts, and replying to a message before returning a value.
- `frag_lea_moveq_jsr_move_beq_rts_6`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `initialize_audio_system_4`: Initializes audio-related global variables and opens multiple system libraries including audio and graphics subsystems.
- `load_file_data_2`: Opens a file using dos.Open, reads data into allocated memory blocks, and processes the loaded data through multiple system calls while updating status flags.
- `update_text_cursor`: Updates a text cursor position based on comparison between two byte values, advances a counter, and writes a character from a lookup table to a global variable.
- `initialize_graphics_system`: Initializes graphics-related data structures and allocates memory for multiple tables, setting up pointers and clearing counters.
- `update_block_pointer`: Updates a block pointer in a data structure by calculating a new address based on a counter value, then stores this address in two locations.
- `setup_tile_processing`: Initializes tile data by setting up pointers based on character values and performing fixed-point arithmetic operations on coordinates, then copies tile grid data between memory locations.
- `initialize_tile_data`: Initializes tile data by setting up pointers based on character values and performing fixed-point arithmetic operations on coordinates.
- `initialize_tile_data_2`: Initializes tile-related data by iterating through 100 entries, extracting specific byte values from a table based on a counter, and storing them in global variables.
- `process_tile_data_3`: Reads tile coordinates from a structure, performs boundary checks on the coordinates, calculates an index into a table using multiplication and addition, then stores the resulting word value at specific memory locations.
- `calculate_tile_offset`: Takes two byte parameters representing coordinates, uses them to calculate an offset into a tile data table by shifting and adding, then returns the byte value found at that calculated address.
- `update_tile_data_2`: Processes a 9x9 grid of tile coordinates, updating each tile based on parameters and calling another routine with coordinate values.
- `process_tile_grid_2`: Processes a 9x9 grid of tile coordinates, updating each tile based on parameters and calling another routine with coordinate values.
- `allocate_memory_block_10`: Searches for an available slot in a memory management table, allocates memory using a system call when a free slot is found, stores the allocated pointer and size in the table, then returns the allocated pointer.
- `free_memory_block_3`: Finds a memory block in a management table by comparing a provided pointer with stored pointers, frees the memory using a system call when found, clears the table entry, and returns a success indicator.
- `cleanup_and_close_libraries`: Iterates through multiple global tables to free memory blocks and close library handles, then performs final cleanup operations on linked list elements and block structures.
- `frag_jmp_3`: Short code fragment that jumps to another point in the code.
- `frag_jmp_4`: Short code fragment that jumps to another point in the code.
- `frag_jmp_5`: Short code fragment that jumps to another point in the code.
- `frag_jmp_6`: Short code fragment that jumps to another point in the code.
- `frag_jmp_7`: Short code fragment that jumps to another point in the code.
- `jump_to__openworkbench`: Jump stub: passes control straight on to _OpenWorkBench.
- `frag_jmp_8`: Short code fragment that jumps to another point in the code.
- `frag_jmp_9`: Short code fragment that jumps to another point in the code.
- `jump_to__closeworkbench`: Jump stub: passes control straight on to _CloseWorkBench.
- `copy_string_with_null_check_2`: Validates stack pointer against a limit, then copies strings from memory locations using a loop until null terminator is found, and finally stores the copied string with a null terminator.
- `delete_file_path`: Checks stack pointer against a limit, then calls another routine to delete a file specified by a path offset from a4 register, returning the result of that operation.
- `read_and_decode_data_2`: Reads data from a file handle into a buffer and decodes it using a variable-length encoding scheme, updating pointers in a table during decoding.
- `unpack_color_table`: Reads packed color data from a source pointer, extracts 12-bit color values using bit shifts and masks, and stores the resulting 16-bit colors in a lookup table.
- `open_and_seek_file`: Allocates memory, opens a file with specific parameters, seeks to a position, and closes the file, storing the file handle in a global variable.
- `read_and_process_file_data_2`: Reads structured data from a file handle into a buffer, processes records based on their type, and returns a pointer to the buffer after closing the file.
- `read_and_decode_file_data`: Reads and decodes data from a file handle into a buffer using variable-length encoding, updates table pointers during decoding, and closes the file handle before returning.
- `write_block_data`: Writes block data to a file handle, processes linked list nodes, and manages file I/O operations including writing block contents and closing the file.
- `read_block_data`: Reads block data from a file handle using a global table, processes entries, and initializes block structures with read values.
- `load_file_data`: Opens a file using a filename from the data segment, reads data into a buffer, closes the file, and returns a success indicator based on whether the read operation was successful.
- `load_multiple_files`: Opens multiple files using predefined filenames, reads data into specific memory buffers, and closes each file.
- `save_file_data`: Opens a file for writing using a filename from the data segment, writes data from a buffer to the file, closes the file, and returns a success indicator based on whether the write operation was successful.
- `jump_to__bltbitmaprastport`: Jump stub: passes control straight on to _BltBitMapRastPort.
- `update_text_cursor_2`: Updates a text cursor position based on comparison between two byte values, advances a counter, and writes a character from a lookup table.
- `process_input_buffer_2`: Processes input characters from a global buffer, handling control commands like 'A', 'F', 'D', '@', and '$' while updating text cursor positions and managing string modifications.
- `process_input_string`: Processes a null-terminated string character by character, handling specific control characters and building output data while updating global counters and pointers.
- `update_block_counter`: Increments a block counter in a global structure and resets it to fourteen when it reaches fifteen.
- `process_entity_data`: Processes entity information from a table using a byte parameter to index into the data, performing multiple operations including string formatting and buffer management based on the indexed values.
- `process_entity_data_2`: Processes entity information from a table using a byte parameter to index into the data, performing multiple operations including string for.
- `format_string_buffer`: Processes a string buffer with formatting flags, handles padding and alignment, and writes formatted characters to memory while managing global variables and calling output routines.
- `format_string_with_padding`: Processes a string buffer with formatting flags, handles padding and alignment, and writes formatted characters to memory while managing global counters and buffers.
- `copy_string_with_null_check`: Copies bytes from one memory location to another until a null terminator is encountered, with a check against a stack pointer limit.
- `calculate_string_length`: Counts the number of characters in a null-terminated string by incrementing a counter for each byte until the terminator is found.
- `compare_substrings_up_to_limit`: Compares characters from two strings up to a specified limit, returning a value indicating if they match or not.
- `process_character_data_2`: Processes character-related data based on a parameter, updating global variables and calling routines with calculated offsets.
- `jump_to__scrollraster`: Jump stub: passes control straight on to _ScrollRaster.
- `load_and_save_data`: Reads data from a file into a global buffer and writes it back to another file, with conditional logic based on user input.
- `update_block_entry`: Updates a block entry in a table using data from another structure, with bounds checking on an index counter.
- `initialize_game_data`: Initializes game data structures including text cursor positions, block lists, and input handling variables.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_add_clr_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then adds d0 to d0, then copies d0 to the memory at an offset from a4, then clears the memory at an offset from a4, then jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a4, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a4, then loads 0 into d0, then copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a4, then jumps to another point in the code.
- `initialize_block_data_2`: Performs several arithmetic operations on bytes from a structure, runs a loop to copy data ten times, calls compute_modulo_remainder, write_block_data, process_block_list_2, check_and_process_blocks, copy_string_with_null_check, and read_and_decode_file_data, and finally returns.
- `process_string_copy`: Copies a string from a source location to a destination buffer, using a global table and handling string comparison operations.
- `find_valid_entry`: Iterates through a list of entries using an index counter, performs validation checks on each entry, and returns the index of the last valid entry found.
- `compare_strings_with_null_termination`: Compares characters from two strings and returns a result based on whether they are equal, with special handling for null terminators.
- `handle_text_input`: Processes text input characters, checking for specific conditions like '@' character, and calls a cursor update routine while decrementing a counter.
- `find_matching_blocks`: Searches through a block list for entries matching specific criteria stored in global variables, then records the matching block indices and associated pointers in separate tables.
- `render_text_screen`: Processes text rendering operations by updating cursor positions, handling input strings, and managing block list iterations while interacting with display routines.
- `compute_modulo_remainder`: Performs division and computes the remainder of a value divided by another, storing the quotient and remainder in registers.
- `frag_cmpa_bcs_clr_rts`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then clears the memory at an offset from a4, then returns.
- `allocate_and_copy_structure`: Allocates memory for a structure, copies data from an input pointer to the allocated space, and updates a global linked list pointer.
- `validate_and_process_blocks_2`: Iterates through a linked list of blocks, validates conditions based on bit flags, calculates differences between values, and calls another.
- `update_block_data`: Updates block data by copying values between memory locations, calling processing routines, and managing stack pointers during execution.
- `frag_movea_bra_2`: Short code fragment that copies a3 to a2, then copies the memory at an offset from a3 to a3, then jumps to another point in the code.
- `function_epilogue_11`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `free_linked_list_elements`: Frees memory blocks from a linked list by iterating through them and calling a memory deallocation routine until the list is empty.
- `validate_and_link_block`: Validates block properties against given parameters and links to the next block in sequence if conditions are met.
- `function_epilogue_12`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `remove_and_free_list_element`: Removes an element from a linked list and frees its memory, updating pointers in the process to maintain list integrity.
- `process_tile_selection_3`: Validates tile coordinates against global boundary values, checks a flag in a structure, and updates the structure's position data if the coordinates are valid.
- `validate_and_update_position`: Validates position coordinates against stored values, performs boundary checks using bit operations, and updates position data in a structure when conditions are met.
- `function_epilogue_13`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `validate_tile_coordinates_2`: Validates tile coordinates against boundary conditions using arithmetic and logical operations, and processes block list entries based on coordinate validity.
- `handle_tile_boundary`: Validates tile coordinates against boundary conditions using multiple arithmetic and logical operations.
- `validate_coordinates`: Processes tile coordinates by reading from a structure, performing arithmetic operations on them, applying bitwise masking, and calling another routine to validate the results.
- `process_collision`: Processes collision detection between two entities by calculating relative positions and invoking different handling routines based on entity type.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_tst_bpl_moveq_neg_move_bra`: Short code fragment that tests d5, then branches if the last result was not negative, then loads 255 into d0, then negates d5, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_ble_moveq_move_bpl_neg_bra`: Short code fragment that tests d5, then branches if the comparison was less or equal, then loads 1 into d0, then copies d0 to the memory at an offset from a5, then tests d4, then branches if the last result was not negative, then copies 255 to the memory at an offset from a5, then negates d4, then jumps to another point in the code.
- `validate_tile_movement_parameters`: Checks if a byte in d4 is positive, sets a byte at offset -9 of a structure in a5 to 1 if so, and then calls validate_tile_coordinates_2 using values derived from offsets -8 and -9 of the structure in a5 and the difference between d5 and d4.
- `frag_tst_bpl_moveq_neg_move_bra_2`: Short code fragment that tests d5, then branches if the last result was not negative, then loads 1 into d0, then negates d5, then copies d0 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_tst_ble_moveq_move_bpl_neg_bra_2`: Short code fragment that tests d5, then branches if the comparison was less or equal, then loads 255 into d0, then copies d0 to the memory at an offset from a5, then tests d4, then branches if the last result was not negative, then copies 1 to the memory at an offset from a5, then negates d4, then jumps to another point in the code.
- `validate_tile_movement_delta`: Checks if a byte in d4 is positive, sets a byte at offset -9 of a structure in a5 to -1 if so, and then calls validate_tile_coordinates_2 with parameters derived from the structure at a5 and the difference between d5 and d4.
- `frag_jsr_move_btst_beq_moveq_bra`: Short code fragment that calls frag_move_jsr_addq_andi_rts, then copies d0 to the memory at an offset from a5, then tests bit 7 of d0, then branches if the last result was zero, then loads 1 into d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_moveq_move_btst_beq_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a5, then tests bit 6 of d0, then branches if the last result was zero, then copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `set_tile_validation_flag`: Sets a byte at offset negative 9 of a structure in a5 to negative 1 and calls validate_tile_coordinates_2 using values from d0, d1, and a3 passed via the stack.
- `frag_tst_bpl_move_bra`: Short code fragment that tests d5, then branches if the last result was not negative, then copies 255 to the memory at an offset from a5, then jumps to another point in the code.
- `update_tile_selection_state`: Checks a byte in d5 and, if positive, sets a byte at offset -8 of a structure in a5 to 1; it then calculates a value by adding a byte from offset 1 of a3 to the value at offset -8 of a5, performs a bitwise NOT and AND operation with a byte from offset 2 of a3, and calls process_tile_selection_3 with the resulting value and the contents of a3.
- `frag_tst_bpl_move_bra_2`: Short code fragment that tests d4, then branches if the last result was not negative, then copies 255 to the memory at an offset from a5, then jumps to another point in the code.
- `update_tile_selection_and_list`: Checks a byte in d4 and updates a value at offset -9 of a structure in a5, then calculates a combined value from offsets 1 and 2 of a structure in a3 to call process_tile_selection_3.
- `search_linked_list_by_value`: Traverses a linked list starting at a given offset, comparing each element's first byte with a specified value until found or end of list.
- `process_linked_list_item`: Processes a linked list item by retrieving its value, performing a lookup operation, and returning the result from a table.
- `allocate_and_initialize_block`: Allocates memory for a block structure, initializes its fields with parameters from the stack, and links it to a global list.
- `copy_and_compare_2`: Copies data from one memory location to another, then compares bytes at specific offsets and updates pointers based on the comparison results.
- `frag_movea_move_pea_jsr_addq_suba_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at an offset from a2 to the memory at an offset from a0, then pushes the address of a fixed memory address onto the stack, then copies a2 to the stack, then calls another routine, then adds 8 to a7, then subtracts a2 from a2, then jumps to another point in the code.
- `frag_move_movea_bra`: Short code fragment that copies a2 to the memory at an offset from a5, then copies the memory at an offset from a2 to a2, then jumps to another point in the code.
- `function_epilogue_14`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_block_list_2`: Iterates through a linked list of blocks using a counter, processes each block if it's valid and not marked, and calls another routine with a specific parameter.
- `count_linked_list_items`: Counts items in a linked list by traversing pointers and incrementing a counter until reaching a null pointer.
- `find_and_skip_matching_item`: Searches through a linked list for an item matching a specific byte value, skipping to the next item when a match is found.
- `handle_list_item`: Handles a list item by performing a lookup operation on a data structure and returning a word value from the result.
- `function_epilogue_15`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `initialize_block_entry`: Initializes a block entry with parameters from the stack, updates linked list pointers, and returns a pointer to the initialized block.
- `compare_and_update_pointer`: Compares a byte value with data at a memory location, updates pointers in a structure based on comparison results, and returns a modified pointer.
- `copy_and_free_memory`: Copies data from one memory location to another, calls a memory freeing routine, then returns to the caller with a loop that continues until completion.
- `frag_move_movea_bra_2`: Short code fragment that copies a2 to the memory at an offset from a5, then copies the memory at an offset from a2 to a2, then jumps to another point in the code.
- `function_epilogue_16`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `check_and_process_blocks`: Checks if a structure field is non-zero, processes linked list blocks by calling another routine, and updates a pointer in the structure.
- `count_blocks`: Iterates through a linked list of blocks using a counter, increments the counter for each valid block, and returns the final count.
- `count_matching_bits`: Counts items in a linked list where the upper nibble of a byte matches a specified value, incrementing a counter for each match.
- `jump_to__freemem`: Jump stub: passes control straight on to _FreeMem.
- `jump_to__allocmem`: Jump stub: passes control straight on to _AllocMem.
- `process_tile_selection_2`: Iterates through tile data to find the highest priority tile, updates selection flags, and handles tile removal or processing based on prior.
- `process_tile_selection`: Iterates through tile data to find the highest priority tile, updates selection flags, and handles tile removal or processing based on priority and conditions.
- `process_input_chars`: Processes input characters by iterating through a global counter, updating character data pointers, and managing a character selection state based on comparison results.
- `initialize_text_entry`: Initializes text input processing by clearing a global counter and setting up a structure pointer, then enters a loop to process input characters until a specific condition is met.
- `frag_tst_bne_move_bsr_addq_bra`: Short code fragment that tests the memory at an offset from a0, then branches if the last result was not zero, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_cmp_bcc_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then copies the memory at an offset from a0 to d1, then compares d1 with d0, then branches if the carry flag is clear, then copies a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra`: Short code fragment that copies a0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_bsr_jsr_addq_moveq_cmp_bne_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine (2 times in a row), then adds 4 to a7, then loads 64 into d1, then compares d0 with d1, then branches if the last result was not zero, then loads 1 into d5, then jumps to another point in the code.
- `frag_clr_pea_jsr_bsr_moveq_movem_unlk_r`: Short code fragment that clears the stack, then pushes the address of the memory at an offset from a4 onto the stack, then calls another routine (2 times in a row), then loads 1 into d0, then copies several registers to or from memory, then removes the stack frame held in a5, then returns.
- `process_input_character_2`: Processes a character from input, updates text cursor position, handles control characters, and manages block counters while performing string operations and conditional jumps based on character values.
- `frag_clr_pea_jsr_addq_moveq_bra`: Short code fragment that clears the stack, then pushes the address of the memory at an offset from a4 onto the stack, then calls another routine, then adds 8 to a7, then loads 0 into d5, then jumps to another point in the code.
- `function_epilogue_17`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_input_string_2`: Processes a null-terminated string character by character, handling specific control characters and building output data while updating global variables.
- `process_block_data`: Processes block-related data using indexed table lookups and performs iterative operations on coordinates while updating global counters and status flags.
- `update_block_data_2`: Processes block entries based on indexed data, updates global counters, and performs calculations on byte values from tables before calling another routine with specific parameters.
- `frag_addq_bra_3`: Short code fragment that adds 1 to d4, then jumps to another point in the code.
- `update_byte_array`: Updates byte values in an array by performing calculations on indexed data and storing results at specific offsets based on loop iterations.
- `function_epilogue_18`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_copy`: Validates a byte parameter against a limit and copies data from a table, returning a pointer to the copied data or null if validation fails.
- `frag_movea_bra_3`: Short code fragment that copies the memory at an offset from a3 to a3, then jumps to another point in the code.
- `find_and_return_value`: Iterates through a data structure, performs calculations, and returns a value when a matching condition is found or returns zero if no match is found.
- `frag_addq_bra_4`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `function_epilogue_19`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `initialize_block_entry_2`: Initializes fields of a block structure using values from a data table, including dimensions, coordinates, and flags.
- `initialize_block_data`: Initializes multiple fields of a block structure using values from another data table, including dimensions, coordinates, and flags.
- `copy_sprite_data`: Copies sprite-related data from one memory location to another, iterating through a loop of ten iterations, and stores specific bytes from a global structure into a local buffer.
- `frag_move_movem_unlk_rts`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a3 (2 times in a row), then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `update_tile_flags_4`: Updates tile flags in a two-dimensional grid based on coordinates read from a global structure, using a lookup table to determine flag values and storing results in memory.
- `frag_addq_bra_5`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `update_tile_flags_3`: Reads two coordinates from a global structure, calculates a tile offset using multiplication, checks a bit mask in a table, and if the condition is met, writes specific values to two global arrays indexed by a loop counter.
- `update_tile_flags_2`: Reads two bytes from a global structure, passes them as coordinates to another routine, calculates an offset using multiplication, reads a word from a table, and updates flags in a tile data structure.
- `update_tile_flags`: Reads two bytes from a global structure, passes them as coordinates to another routine, calculates an offset using multiplication, reads a word value from a table, checks if the lowest two bits equal three, and if so, fills a pair of tables with specific values.
- `update_tile_properties`: Updates tile properties in a grid by checking specific bit conditions and setting flags in a memory table based on coordinates.
- `function_epilogue_20`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_tile_data_4`: Iterates through a grid of tile coordinates, calculates offsets, and stores tile properties including position and index into a global structure.
- `frag_addq_bra_6`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `check_object_collision`: Tests if an object's position overlaps with a player's bounding box, and if so, stores calculated offsets and calls another routine.
- `check_collision`: Tests if an object's position overlaps with a player's bounding box, and if so, stores calculated offsets and calls another routine.
- `frag_jsr_addq_bra`: Short code fragment that calls another routine, then adds 1 to d4, then jumps to another point in the code.
- `function_epilogue_21`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_object_flags`: Iterates through a list of objects, updates flags based on bit tests, and increments a counter under specific conditions.
- `update_and_count_objects`: Iterates through a linked list of objects, updates flags based on bit tests, and increments a counter under specific conditions.
- `frag_btst_bne_addq_bra`: Short code fragment that tests bit 2 of d7, then branches if the last result was not zero, then adds 1 to d6, then jumps to another point in the code.
- `frag_btst_bne_addq_movea_bra`: Short code fragment that tests bit 3 of d7, then branches if the last result was not zero, then adds 1 to d6, then copies the memory at an offset from a3 to a3, then jumps to another point in the code.
- `function_epilogue_22`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `iterate_block_list`: Iterates through a linked list of blocks, processing each block with multiple function calls and updating counters.
- `function_epilogue_23`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `frag_cmpa_bcs_movem_move_moveq_cmp_bcc`: Short code fragment that compares a7 with the memory at an offset from a4, then branches if the carry flag is set, then saves registers on the stack, then copies the memory at an offset from a7 to d7, then copies the memory at an offset from a7 to d6, then loads 4 into d0, then compares d7 with d0, then branches if the carry flag is clear, then loads 0 into d5, then jumps to another point in the code.
- `frag_moveq_cmp_bls_bra`: Short code fragment that loads 12 into d1, then compares d7 with d1, then branches if the comparison was lower or same (unsigned), then loads 8 into d5, then jumps to another point in the code.
- `frag_move_subq_cmp_bcc_moveq_bra`: Short code fragment that copies d7 to d5, then subtracts 4 from d5, then compares d6 with d0, then branches if the carry flag is clear, then loads 0 into d4, then jumps to another point in the code.
- `frag_moveq_cmp_bls_bra_2`: Short code fragment that loads 12 into d1, then compares d6 with d1, then branches if the comparison was lower or same (unsigned), then loads 8 into d4, then jumps to another point in the code.
- `load_tile_data`: Loads tile data by preparing coordinates from registers and calling a routine to process tile information.
- `check_bounds`: Validates if two summed coordinate values remain within a bounds limit of 16, updating the structure's coordinates if valid.
- `set_object_attributes`: Sets object attributes in a structure by storing byte values at specific offsets, then performs a lookup operation with those values.
- `function_epilogue_24`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `find_object_by_attributes`: Searches a list of objects for one matching two specified attribute values, returning a pointer to the object if found.
- `frag_addq_bra_7`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `compare_object_attributes`: Compares attributes of an object with given values using byte comparisons and returns the object address if all comparisons match.
- `frag_movea_bra_4`: Short code fragment that copies the memory at an offset from a3 to a3, then jumps to another point in the code.
- `function_epilogue_25`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `find_object_by_attributes_2`: Searches a list of objects for one matching two specified attribute values, returning a pointer to the object if found, or performs cleanup operations when no match is found.
- `frag_clr_pea_jsr_move_movem_unlk_rts`: Short code fragment that clears the stack, then pushes the address of the memory at an offset from a4 onto the stack, then calls another routine, then clears the top of the stack, then copies a3 to the stack, then calls another routine (2 times in a row), then copies several registers to or from memory, then removes the stack frame held in a5, then returns.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `initialize_file_operation`: Initializes a file operation by calling a routine to create a file handle, then checks if the handle is valid.
- `parse_and_initialize_audio`: Parses input strings into a structured format, initializes audio system components by opening required libraries and setting up message ports, and configures hardware registers for sound processing.
- `process_block_list`: Iterates through a linked list of blocks using a counter, processes each block if it's valid and not marked, and calls another routine with a parameter from the list.
- `append_bounded_string_4`: Appends characters from a source string to a destination string up to a specified limit, writes a terminating zero, and returns the destination string pointer.
- `frag_movea_move_tst_bne_subq_suba_rts`: Short code fragment that copies the memory at an offset from a7 to a0, then copies a0 to d0, then tests the memory at a0 (advancing a0), then branches if the last result was not zero, then subtracts 1 from a0, then subtracts d0 from a0, then copies a0 to d0, then returns.
- `strcpy_copy_until_null_2`: Copies bytes from the source string pointer to the destination pointer one at a time until a null byte is copied, then returns the destination pointer in d0.
- `frag_move_jsr_addq_andi_rts`: Short code fragment that copies the memory at an offset from a4 to d0, then copies 3677 to d1, then calls another routine, then adds 3 to d0, then masks d0 with an address, then copies d0 to the memory at an offset from a4, then returns.
- `frag_move_rts_2`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the memory at an offset from a4, then copies the top of the stack to d7, then returns.
- `free_memory_blocks_2`: Traverses a linked list of memory blocks starting at a global variable, frees each block using a system call, and clears the global pointers to the list head and tail.
- `handle_file_operation`: Initializes a file operation by calling a routine to create a file handle, then checks if the handle is valid.
- `validate_and_process_blocks`: Iterates through a linked list of blocks, validates conditions based on bit flags, calculates differences between values, and calls another routine with the results.
- `write_file_data_3`: Writes data to a file handle using a system call, clears a status flag, and updates error information in a global structure if the write fails.
- `seek_file_position_3`: Seeks a file position using a system call, handles different seek modes based on input parameters, and updates error information in a global structure if the seek fails.
- `close_file_handle_3`: Closes a file handle using a system call and returns zero without performing any other operations.
- `initialize_library`: Initializes a library reference if not already initialized, copies data from a source buffer to a local buffer, and calls two other routines with parameters.
- `multiply_fixed_point`: Performs 32-bit fixed-point multiplication on two input values and returns the result as a 32-bit fixed-point value.
- `divide_signed_fixed_point`: Performs division of two signed 32-bit values using fixed-point arithmetic and returns a 64-bit result with quotient in high 32 bits.
- `divide_fixed_point`: Divides a 32-bit dividend by a 32-bit divisor using normalized fixed-point arithmetic and returns a 64-bit result with quotient in high 32 bits and remainder in low 32 bits.
- `load_and_compare`: Loads a byte from a global variable, compares it with a constant value, and updates the byte if the constant is greater.
- `output_debug_string`: Copies bytes from one memory location to another, writes debug information to a file handle if available, and calls another routine with specific parameters.
- `open_intuition`: Checks if a library handle is initialized, opens the intuition library if needed, and stores the resulting pointer in a global variable.
- `function_epilogue_26`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_lookup`: Validates an index against bounds, checks if a table entry exists, and returns a pointer to the validated table entry or sets a default value.
- `check_signal_and_execute_2`: Checks for specific signal bits in the system, executes a callback function if one is registered, and returns a status value based on the execution result.
- `frag_bsr_rts_6`: Short code fragment that calls another routine, then returns.
- `display_request`: Calls the intuition library's AutoRequest function with parameters from the stack to display a requester window with specified text and button configurations.
- `copy_pattern_data`: Copies pattern data from one memory location to another using nested loops, performing byte-by-byte transfers with specific offsets and incrementing counters.
- `copy_sprite_data_2`: Copies sprite data from a table to memory locations using calculated offsets, performing bitwise operations on the data during the copy process.
- `combine_sprite_data`: Combines sprite data from two sources using bitwise AND and OR operations, storing the results back to memory locations with specific offset calculations.
- `calculate_table_offset`: Calculates an address offset in a table by combining two values from global variables, performs arithmetic operations on them, and returns the resulting address in a register.
- `frag_lea_move_rts_2`: Short code fragment that loads the address of a fixed memory address into a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then loads the address of a fixed memory address into a0, then copies a fixed memory address to a fixed memory address, then copies a0 to a fixed memory address, then returns.
- `update_audio_channels`: Manages audio channel states by checking hardware interrupt registers and updating counters for various audio parameters.
- `check_audio_interrupts`: Reads audio interrupt status registers, performs bit tests on them, and calculates a volume value based on keyboard input and interrupt conditions.
- `update_audio_volume`: Updates audio volume settings for multiple channels by shifting a value, comparing it with a global threshold, and storing the result to hardware registers.
- `frag_move_rts_3`: Short code fragment that copies a fixed memory address to a fixed memory address (2 times in a row), then returns.
- `update_audio_volumes`: Updates audio volume registers for four channels and clears multiple global variables while processing pattern data from memory.
- `mt_end`: Stops the ProTracker music replay by silencing all four audio channels and switching audio DMA off.
- `update_spell_audio`: Updates spell effect audio parameters by modifying hardware registers and managing audio channel states based on counter values and global flags.
- `process_spell_effect_2`: Processes spell effect data by updating position values, writing to hardware registers including DMA control, and managing audio channel settings.
- `process_spell_effect`: Reads spell data from a table using a lookup index, updates position and velocity values, writes to hardware registers including DMA control and custom chip registers, and handles conditional logic based on spell type to modify global state variables.
- `_AllocMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `_FreeMem`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `_ScrollRaster`: Library stub: loads a library base from a global variable and calls the library function at offset minus 396 of that base, returning its result to the caller.
- `_BltBitMapRastPort`: Short code fragment that saves registers on the stack, then copies a fixed memory address to a6, then copies the memory at an offset from a7 to a0, then copies several registers to or from memory, then copies the memory at an offset from a7 to a1, then copies several registers to or from memory, then calls another routine, then restores saved registers from the stack, then returns.
- `_CloseWorkBench`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `_OpenWorkBench`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.

### editor3

- `initialize_editor`: Initializes editor data structures and sets up system resources including signal handling and memory allocation.
- `cleanup_and_exit_3`: Cleans up resources by executing a callback function, closing libraries, handling messages, and returning a parameter value.
- `frag_lea_moveq_jsr_move_beq_rts_7`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `initialize_editor_3`: Initializes editor resources including libraries, memory allocation, and screen/window setup.
- `open_screen_and_window`: Opens a screen and window using intuition library calls.
- `initialize_graphics_context`: Sets up graphics display parameters by configuring screen dimensions, performing multiple file operations, and initializing memory blocks for rendering.
- `perform_file_operations`: Performs multiple file system operations including opening, reading, and writing files using dos library calls.
- `process_memory_blocks_3`: Processes memory blocks by calculating offsets and performing fixed-point arithmetic operations.
- `format_integer_as_string`: Formats an integer value as a string representation by performing division operations and converting results to character digits.
- `read_configuration_files`: Reads data from configuration files using dos library calls.
- `write_data_to_file`: Writes data to a file using dos library calls.
- `process_game_data`: Processes game data by performing various calculations including fixed-point arithmetic and bit operations.
- `update_tile_data`: Calculates an offset using arithmetic operations, calls another routine to process game data, then stores a byte value at a specific memory location.
- `process_memory_blocks_4`: Initializes loop counters and performs fixed-point arithmetic calculations on memory block data, updating a global variable with results from multiple iterations.
- `handle_graphics_operations`: Calls several routines to process graphics data, performs hardware register operations for display functions, and updates global variables related to tile attributes.
- `process_tile_attributes`: Processes tile attribute data by extracting specific bit fields from a table, using those fields as offsets to access other data structures, and making several library calls to handle file operations and memory management.
- `close_editor_resources`: Closes editor-related system resources including windows, screens, and libraries, then frees allocated memory blocks.
- `empty_stub_13`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_14`: Empty routine: returns to the caller immediately without doing anything.
- `process_memory_block`: Validates a memory block pointer and performs file operations on it, returning an error code if validation fails or if a global flag is set.
- `parse_command_line`: Parses command line arguments from a string, storing pointers to parsed tokens in a global array until 32 tokens are reached.
- `process_memory_blocks_2`: Iterates through memory blocks using a counter, accesses data at specific offsets, and calls another routine with the data when certain conditions are met.
- `append_bounded_string_5`: Copies characters from a source string to the end of a destination string up to a specified limit, writes a terminating zero byte, and returns the destination string pointer.
- `free_memory_blocks_3`: Frees all memory blocks in a linked list starting from a global variable, clears the list head pointer, and sets a global counter to zero.
- `process_file_operation`: Performs file position seeking and table validation operations, returning an error code if validation fails or if a global flag is set.
- `process_memory_blocks`: Iterates through memory blocks, performs calculations on their data, and calls functions to process them based on specific conditions.
- `write_file_data_4`: Writes data to a file handle using the dos.Write function and updates error information if the operation fails.
- `seek_file_position_4`: Moves the file position indicator to a specified location using dos.Seek, with special handling for different seek modes.
- `close_file_handle_4`: Closes a file handle using the dos.Close function and returns zero upon completion.
- `initialize_intuition`: Initializes the intuition library if not already initialized, copies a string from a global buffer to a local array, and sets a pointer to that array.
- `compute_fixed_point_product_5`: Multiplies two 32-bit fixed-point values and returns their product as a 32-bit fixed-point value using cross multiplication of high and low parts.
- `normalize_division`: Performs division of two 32-bit values with fixed-point normalization, handling negative inputs by negating them before calculation.
- `normalize_fixed_point_divide_4`: Performs 32-bit division with fixed-point normalization, returning a 64-bit result with quotient in high bits and remainder in low bits.
- `check_buffer_limit`: Loads a byte from a memory location, compares it with a constant value, and updates the byte if the comparison fails.
- `write_debug_output_2`: Copies data from one memory location to another, writes debug information to a task's output stream when available, and handles error reporting.
- `open_intuition_library_3`: Checks if the intuition library is open, opens it if needed, sets up a window request with predefined parameters, and calls a routine to display it.
- `function_epilogue_27`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_access_table_entry`: Validates an index against table bounds, checks if a table entry is initialized, and returns the address of the entry or sets a global flag to nine.
- `check_signal_and_execute_3`: Checks for specific signal bits using the SetSignal function, and if those bits are set, executes a function pointed to by a global variable.
- `frag_bsr_rts_7`: Short code fragment that calls another routine, then returns.
- `display_intuition_request`: Calls the intuition library's AutoRequest function with window and text parameters, then returns the result as a floating-point value.

### editor4

- `initialize_editor_6`: Initializes editor data structures and processes system messages, setting up global variables and handling file operations based on message content.
- `cleanup_and_exit_4`: Executes a cleanup routine if one is registered, closes a library, handles message reply and exit interrupts, and performs memory deallocation before returning to the caller.
- `frag_lea_moveq_jsr_move_beq_rts_8`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `initialize_editor_system_2`: Initializes editor resources by opening required libraries, allocating memory, and setting up data structures for file operations and display management.
- `frag_bra_4`: Short code fragment that jumps to another point in the code.
- `frag_bra_5`: Short code fragment that jumps to another point in the code.
- `frag_bra_6`: Short code fragment that jumps to another point in the code.
- `frag_bra_7`: Short code fragment that jumps to another point in the code.
- `frag_bra_8`: Short code fragment that jumps to another point in the code.
- `frag_bra_9`: Short code fragment that jumps to another point in the code.
- `frag_move_ext_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then sign-extends d0 (2 times in a row), then copies d0 to the stack, then copies the memory at an offset from a4 to the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_ext_pea_bsr_addq_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then sign-extends d0 (2 times in a row), then copies d0 to the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 8 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_2`: Short code fragment that copies d5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_neg_bsr_addq_bra`: Short code fragment that copies d5 to d0, then negates d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `initialize_editor_system`: Initializes editor components by setting up audio and display systems, then enters a message handling loop that processes input events and updates screen buffers accordingly.
- `initialize_audio_system_2`: Initializes audio system components by opening required libraries, setting up message ports, and configuring hardware registers for sound processing.
- `initialize_screen`: Opens a screen using a screen configuration structure and stores the resulting screen pointer in a global variable at offset 1300.
- `initialize_editor_display`: Sets up display buffers and screen elements for the editor interface by configuring graphics operations and calling rendering routines with specific coordinates and dimensions.
- `initialize_file_operations`: Initializes file-related display buffers and performs conditional setup based on a status byte, then calls routines to process file operations and handle pixel data.
- `update_entry_data`: Updates entry data by processing bytes from a table based on a counter, then calls another routine with processed values before returning.
- `process_file_operations_3`: Processes file-related operations using DOS library calls, manipulates string data through pointer arithmetic, and performs conditional logic based on stack pointer comparison.
- `setup_pixel_buffers`: Calculates pixel buffer addresses using fixed-point arithmetic and sets up pointers for graphic operations.
- `setup_display_buffers`: Initializes display buffer parameters by performing arithmetic operations on coordinates and storing results in memory locations.
- `setup_display_parameters`: Initializes display buffer parameters by performing arithmetic operations on coordinates and storing results in memory locations.
- `render_screen_elements`: Processes screen rendering by calling DOS library functions with various parameters for drawing operations.
- `setup_render_parameters_2`: Performs arithmetic calculations on input parameters and stores the results in a global variable.
- `process_file_dimensions`: Processes file dimensions by calculating size values based on input parameters and calling a function with calculated coordinates.
- `initialize_entry_data`: Initializes entry data by setting up pointers and performing fixed-point arithmetic operations on entry values.
- `process_pixel_data`: Processes pixel data from two sources using bitwise AND operation and stores the result in a destination buffer while updating pointers and counters.
- `write_file_header`: Writes file header information to a buffer, including numeric values converted to character representations and performs several DOS library calls for file operations.
- `handle_pixel_operations`: Handles pixel data operations by processing data from two sources using bitwise AND operation and storing results in a destination buffer.
- `process_entry_operations`: Processes entry operations by performing arithmetic calculations on input values and calling functions with updated parameters.
- `update_display_state`: Updates a global byte value by adding an input parameter and applying a bitwise AND operation with 255.
- `adjust_memory_pointer`: Adjusts a memory pointer value by adding a global counter and masking with 255, then calls routines to process file data and update entry information.
- `initialize_clip_bounds`: Initializes clipping boundary values based on input flags and prepares for subsequent graphics operations by setting up register values and performing conditional jumps.
- `frag_addq_bra_8`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_28`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `setup_render_parameters`: Sets up rendering parameters for display operations, initializes boundary conditions based on input flags, and prepares for graphics rendering loops with DOS library calls.
- `frag_addq_bra_9`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `function_epilogue_29`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `update_tile_grid_2`: Processes a two-dimensional grid of tile elements, checking neighboring cells and updating their values based on specific conditions.
- `frag_addq_bra_10`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `update_tile_grid`: Processes a 2D grid of tile elements, checking neighboring cells and updating their values based on specific conditions.
- `frag_addq_bra_11`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `execute_rendering_loop`: Executes nested loops to process rendering operations for a 2D grid of elements, calling two library functions with calculated coordinates and incrementing loop counters.
- `frag_addq_bra_12`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_30`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `initialize_render_params`: Sets up rendering parameters based on bit flags in a byte value, initializes counters for nested loops, and prepares coordinates for a graphics operation.
- `frag_addq_bra_13`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `execute_rendering_loop_2`: Executes nested loops to process rendering operations for a 2D grid of elements, calling two library functions with calculated coordinates and incrementing loop counters.
- `frag_addq_bra_14`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_31`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_render_coordinates`: Calculates and processes coordinate values for rendering operations, performs boundary checks, and calls library functions to handle different rendering stages based on calculated values.
- `frag_addq_bra_15`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_32`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_grid_cell`: Processes grid cells by calculating offsets based on input parameters and a global structure, then calls a global function with the calculated address and stores the result back to the grid cell.
- `frag_addq_bra_16`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `iterate_grid_cells`: Iterates through a grid structure using nested loops, accessing elements at calculated offsets and calling functions with parameters derived from loop counters.
- `frag_addq_bra_17`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `function_epilogue_33`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `load_and_process_entries`: Reads data from multiple files into buffers using file operations, processes entry data from a linked list, and updates screen display settings.
- `write_entry_files`: Writes data to two sequential files using a global buffer, with the first file size set to 4096 bytes and the second to 3840 bytes, then clears the buffer and returns.
- `close_display_resources`: Closes intuition window and screen resources, and frees memory blocks allocated for display-related data structures.
- `empty_stub_15`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_16`: Empty routine: returns to the caller immediately without doing anything.
- `handle_file_operation_2`: Processes a file operation by validating input parameters and performing file access operations, returning an error code if a global flag indicates failure.
- `parse_command_line_2`: Parses command line arguments from a string, separating them by whitespace and handling quoted strings, then initializes audio system components based on the parsed arguments.
- `process_entries_loop`: Iterates through a linked list of entries using a counter, checks specific bit flags in each entry, and calls another routine with data from the entry when conditions are met.
- `append_bounded_string_6`: Appends characters from a source string to a destination string up to a specified limit, then writes a null terminator at the end of the result.
- `free_memory_blocks_4`: Frees a linked list of memory blocks starting at a global variable, clears the global pointers, and returns zero.
- `process_file_operation_2`: Performs file position adjustment and validation, then executes a file access operation based on the results, returning an error code or a valid address.
- `validate_and_process_entries`: Iterates through a linked list of entries, validates conditions based on bit flags, calculates differences between values, and calls another routine with the results.
- `write_with_error_check`: Writes data using a file handle and buffer, clears a global flag before the write operation, and stores the I/O error code in a global variable if the write fails.
- `update_file_position`: Adjusts a file position based on input parameters and updates a global error flag if the operation fails, then returns the calculated position.
- `close_file_handle_2_2`: Closes a file handle using the dos.Close function and returns zero upon completion.
- `load_library_and_copy_string`: Loads a library if not already loaded, then copies a string from a global buffer to a local buffer and null-terminates it.
- `compute_fixed_point_product_6`: Multiplies two 32-bit fixed-point values and returns the 32-bit result in fixed-point format using cross multiplication of high and low parts.
- `signed_divide_fixed_point`: Performs fixed-point division of two signed 32-bit integers with proper sign handling and returns a 64-bit result.
- `normalize_fixed_point_divide_5`: Divides a 32-bit dividend by a 32-bit divisor using normalized fixed-point method and returns a 64-bit result with quotient in high 32 bits and remainder in low 32 bits.
- `check_buffer_limit_2`: Loads a byte from a memory location, compares it with a constant value, and updates the byte if the comparison fails.
- `copy_and_write`: Copies bytes from a source buffer to a destination while decrementing a counter, then writes data to a file descriptor obtained from the system task structure, and finally calls another routine with specific parameters.
- `request_dialog_with_library`: Initializes an intuition library request dialog, stores the buffer address in a global variable, and calls the request function with multiple parameters.
- `function_epilogue_34`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_access_table_entry_2`: Validates an index against bounds, checks if a table entry is non-zero, and returns the address of the table entry or sets a global variable to nine.
- `check_signal_and_execute_4`: Checks for specific signal bits, executes a function pointer if conditions are met, and returns the result of that execution or zero.
- `frag_bsr_rts_8`: Short code fragment that calls another routine, then returns.
- `display_intuition_request_2`: Calls the intuition library's AutoRequest function with eight parameters and returns the result as a floating-point value.

### editor

- `initialize_editor_7`: Initializes editor data structures and sets up system resources including signal handling and message port processing, then performs conditional operations based on input parameters.
- `cleanup_and_exit_5`: Handles cleanup operations including calling a function pointer, closing a library, replying to a message, and performing system calls for interrupt handling.
- `frag_lea_moveq_jsr_move_beq_rts_9`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `initialize_editor_subsystem`: Initializes editor subsystem by opening required libraries, allocating memory blocks, and setting up data structures for tile editing operations.
- `frag_bra_10`: Short code fragment that jumps to another point in the code.
- `frag_bra_11`: Short code fragment that jumps to another point in the code.
- `frag_bra_12`: Short code fragment that jumps to another point in the code.
- `frag_bra_13`: Short code fragment that jumps to another point in the code.
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_2`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_3`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_4`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_5`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_6`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `jump_to_frag_bsr_bra`: Jump stub: passes control straight on to frag_bsr_bra.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem_7`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_8`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_9`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_10`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_frag_move_pea_bsr_lea_bra`: Jump stub: passes control straight on to frag_move_pea_bsr_lea_bra.
- `jump_to_copy_tile_data_4`: Jump stub: passes control straight on to copy_tile_data_4.
- `jump_to_initialize_editor_subsystem_11`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_frag_pea_bsr_lea_bra`: Jump stub: passes control straight on to frag_pea_bsr_lea_bra.
- `jump_to_setup_audio_call_2`: Jump stub: passes control straight on to setup_audio_call_2.
- `jump_to_frag_moveq_move_bsr_pea_lea_br`: Jump stub: passes control straight on to frag_moveq_move_bsr_pea_lea_bra_2.
- `jump_to_initialize_editor_subsystem_12`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_13`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_46`: Short code fragment that jumps to another point in the code.
- `frag_bra_47`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem_14`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_15`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_16`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_17`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_48`: Short code fragment that jumps to another point in the code.
- `frag_bra_49`: Short code fragment that jumps to another point in the code.
- `frag_bra_50`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem_18`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_19`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_frag_clr_pea_bsr_lea_bra`: Jump stub: passes control straight on to frag_clr_pea_bsr_lea_bra.
- `jump_to_initialize_editor_subsystem_20`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_setup_audio_call`: Jump stub: passes control straight on to setup_audio_call.
- `jump_to_initialize_editor_subsystem_21`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_51`: Short code fragment that jumps to another point in the code.
- `frag_bra_52`: Short code fragment that jumps to another point in the code.
- `frag_bra_53`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem_22`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_23`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_54`: Short code fragment that jumps to another point in the code.
- `frag_bra_55`: Short code fragment that jumps to another point in the code.
- `frag_bra_56`: Short code fragment that jumps to another point in the code.
- `frag_bra_57`: Short code fragment that jumps to another point in the code.
- `jump_to_process_audio_data_2`: Jump stub: passes control straight on to process_audio_data_2.
- `jump_to_initialize_editor_subsystem_24`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_25`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_frag_moveq_move_bsr_pea_lea_br_2`: Jump stub: passes control straight on to frag_moveq_move_bsr_pea_lea_bra.
- `jump_to_frag_pea_clr_bsr_lea_bra`: Jump stub: passes control straight on to frag_pea_clr_bsr_lea_bra.
- `jump_to_setup_audio_call_3`: Jump stub: passes control straight on to setup_audio_call_3.
- `jump_to_initialize_editor_subsystem_26`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_27`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_frag_move_addq_moveq_and_bsr_b`: Jump stub: passes control straight on to frag_move_addq_moveq_and_bsr_bra.
- `jump_to_update_tile_attributes_2`: Jump stub: passes control straight on to update_tile_attributes_2.
- `jump_to_initialize_editor_subsystem_28`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_58`: Short code fragment that jumps to another point in the code.
- `frag_bra_59`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem_29`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_30`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_31`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_32`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_33`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `frag_bra_60`: Short code fragment that jumps to another point in the code.
- `frag_bra_61`: Short code fragment that jumps to another point in the code.
- `frag_bra_62`: Short code fragment that jumps to another point in the code.
- `frag_bra_63`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_editor_subsystem_34`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_35`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_36`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_initialize_editor_subsystem_37`: Jump stub: passes control straight on to initialize_editor_subsystem.
- `jump_to_frag_move_moveq_jsr_lea_bsr_br`: Jump stub: passes control straight on to frag_move_moveq_jsr_lea_bsr_bra_3.
- `frag_bra_64`: Short code fragment that jumps to another point in the code.
- `frag_bra_65`: Short code fragment that jumps to another point in the code.
- `frag_bra_66`: Short code fragment that jumps to another point in the code.
- `frag_bra_67`: Short code fragment that jumps to another point in the code.
- `frag_bra_68`: Short code fragment that jumps to another point in the code.
- `frag_move_bsr_pea_lea_bra`: Short code fragment that copies the memory at an offset from a4 to the stack, then calls copy_tile_data_3, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls initialize_editor_subsystem, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_pea_bsr_lea_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls copy_tile_data_3, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls initialize_editor_subsystem, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_5`: Short code fragment that copies d5 to the stack, then calls initialize_editor_subsystem, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_neg_bsr_addq_bra_2`: Short code fragment that copies d5 to d0, then negates d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_bsr_bra_5`: Short code fragment that calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_move_add_moveq_not_and_bsr_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then adds d5 to d0, then loads 0 into d1, then inverts d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_move_sub_moveq_not_and_bsr_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then subtracts d5 from d0, then loads 0 into d1, then inverts d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_move_sub_moveq_not_and_bsr_bra_2`: Short code fragment that copies the memory at an offset from a4 to d0, then subtracts d5 from d0, then loads 0 into d1, then inverts d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_move_add_moveq_not_and_bsr_bra_2`: Short code fragment that copies the memory at an offset from a4 to d0, then adds d5 to d0, then loads 0 into d1, then inverts d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_clr_bsr_addq_bra`: Short code fragment that clears the stack, then calls copy_entry_to_buffer, then calls initialize_editor_subsystem, then adds 4 to a7, then jumps to another point in the code.
- `frag_bsr_bra_6`: Short code fragment that calls initialize_editor_4, then jumps to another point in the code.
- `frag_move_bra_7`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_bsr_pea_addq_bra_3`: Short code fragment that calls copy_tile_data_3, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls initialize_editor_subsystem, then calls process_grid_elements_2, then adds 8 to a7, then jumps to another point in the code.
- `frag_bsr_pea_addq_bra_4`: Short code fragment that calls copy_tile_data_3, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls initialize_editor_subsystem, then calls process_table_entries_2, then adds 8 to a7, then jumps to another point in the code.
- `frag_bsr_pea_addq_bra_5`: Short code fragment that calls copy_tile_data_3, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls initialize_editor_subsystem, then calls process_table_entries_2, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bsr_addq_bra_2`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls copy_tile_data_2, then adds 8 to a7, then jumps to another point in the code.
- `frag_pea_bsr_lea_bra_3`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls copy_tile_data_2, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls copy_tile_data_3, then calls initialize_editor_subsystem, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_bsr_bra_7`: Short code fragment that calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_move_add_moveq_not_and_bsr_bra_3`: Short code fragment that copies the memory at an offset from a4 to d0, then adds d5 to d0, then loads 0 into d1, then inverts d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_move_sub_moveq_not_and_bsr_bra_3`: Short code fragment that copies the memory at an offset from a4 to d0, then subtracts d5 from d0, then loads 0 into d1, then inverts d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls initialize_editor_subsystem, then jumps to another point in the code.
- `frag_moveq_bra_6`: Short code fragment that loads 1 into d5, then jumps to another point in the code.
- `frag_moveq_bra_7`: Short code fragment that loads 4 into d5, then jumps to another point in the code.
- `frag_moveq_bra_8`: Short code fragment that loads 16 into d5, then jumps to another point in the code.
- `frag_moveq_bra_9`: Short code fragment that loads 32 into d5, then jumps to another point in the code.
- `frag_moveq_bra_10`: Short code fragment that loads 64 into d5, then jumps to another point in the code.
- `frag_move_moveq_jsr_lea_bsr_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 22 into d1, then calls another routine, then copies the memory at an offset from a4 to d1, then loads the address of the memory at an offset from a4 into a0, then copies d1 to an indexed entry from a0, then calls another routine, then jumps to another point in the code.
- `store_tile_value`: Reads a 32-bit value from a global variable at offset 4a6 of the structure in a4, uses it as an index to access a table, reads another 32-bit value from a global variable at offset 49a of the same structure, and stores this value as a 16-bit word at offset 12 of the table entry pointed to by a0.
- `store_tile_value_2`: Reads a 32-bit value from a global variable at offset 4a6 of the structure in a4, uses it as an index to access a table, reads another 32-bit value from a global variable at offset 49a of the same structure, and stores this value as a 16-bit word at offset 14 of the table entry pointed to by a0.
- `store_tile_value_3`: Reads a 32-bit value from a global variable at offset 4a6 of the structure in a4, uses it as an index to access a table, reads another 32-bit value from a global variable at offset 49a of the same structure, and stores this value as a 16-bit word at offset 16 of the table entry pointed to by a0.
- `frag_move_moveq_jsr_lea_bsr_bra_2`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 22 into d1, then calls another routine, then copies the memory at an offset from a4 to d1, then loads the address of the memory at an offset from a4 into a0, then copies d1 to an indexed entry from a0, then calls another routine, then jumps to another point in the code.
- `frag_move_moveq_jsr_lea_bsr_bra_3`: Short code fragment that copies the memory at an offset from a4 to d0, then loads 22 into d1, then calls another routine, then loads the address of the memory at an offset from a4 into a0, then copies 255 to an indexed entry from a0, then calls another routine, then jumps to another point in the code.
- `frag_move_pea_bsr_lea_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then copies d0 to the memory at an offset from a4, then copies d0 to the stack, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `copy_tile_data_4`: Copies tile data from one memory location to another, handling both longword and word-sized transfers with a loop counter.
- `frag_move_addq_moveq_and_bsr_bra`: Short code fragment that copies the memory at an offset from a4 to d0, then adds 1 to d0, then loads 3 into d1, then masks d0 with d1, then copies d0 to the memory at an offset from a4, then calls another routine, then jumps to another point in the code.
- `frag_tst_beq_clr_bra`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was zero, then clears the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_5`: Short code fragment that copies 1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_clr_pea_bsr_lea_bra`: Short code fragment that clears the stack, then pushes the address of a fixed memory address onto the stack, then calls another routine, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (2 times in a row), then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `setup_audio_call`: Pushes several values onto the stack, calls a routine with specific parameters, and then cleans up the stack by adjusting the stack pointer.
- `frag_pea_clr_bsr_lea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then clears the stack, then calls another routine, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (2 times in a row), then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `setup_audio_call_2`: Pushes several values onto the stack in a different order, calls a routine with specific parameters, and then cleans up the stack by adjusting the stack pointer.
- `frag_moveq_move_bsr_pea_lea_bra`: Short code fragment that loads 255 into d0, then copies d0 to the stack (2 times in a row), then calls another routine, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (2 times in a row), then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_pea_bsr_lea_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (2 times in a row), then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `update_tile_attributes_2`: Reads a 16-bit value from a table, masks it with 50175, stores it in a local variable, combines it with another value from a global structure using bit shifts, and writes the result back to the same table location.
- `setup_audio_call_3`: Prepares two parameters on the stack and calls a routine with a specific value, then pushes another value and calls a second routine before cleaning up the stack and branching to a fixed location.
- `frag_moveq_move_bsr_pea_lea_bra_2`: Short code fragment that loads 1 into d0, then copies d0 to the stack (2 times in a row), then calls another routine, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (2 times in a row), then loads the address of the memory at an offset from a7 into a7, then jumps to another point in the code.
- `frag_bsr_bra`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `process_audio_data_2`: Loads a word value from memory, performs bit shifting and masking operations on it, compares the result with a constant, and if the condition is met, jumps to an address calculated from a table.
- `frag_bsr_bra_8`: Short code fragment that calls initialize_editor_subsystem, then jumps to another point in the code.
- `dispatch_editor_event`: Calls calculate_grid_coordinates and then performs a bounds check on a value from a global structure to select an entry from a jump table via an indirect jump.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `jump_to_process_audio_data`: Jump stub: passes control straight on to process_audio_data.
- `frag_bsr_pea_addq_bra`: Short code fragment that calls another routine (2 times in a row), then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (3 times in a row), then adds 8 to a7, then jumps to another point in the code.
- `frag_bsr_bra_2`: Short code fragment that calls another routine, then jumps to another point in the code.
- `frag_bsr_bra_3`: Short code fragment that calls another routine (2 times in a row), then jumps to another point in the code.
- `frag_bsr_bra_4`: Short code fragment that calls another routine, then jumps to another point in the code.
- `process_audio_data`: Loads a word value from memory, performs bit shifting and masking operations on it, compares the result with a constant, and if the condition is met, uses the processed value as an index to jump to another location in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `jump_to_initialize_audio_components`: Jump stub: passes control straight on to initialize_audio_components.
- `frag_move_bsr_addq_bra_3`: Short code fragment that copies the memory at an offset from a4 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_pea_bsr_addq_bra`: Short code fragment that pushes the address of a fixed memory address onto the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_bsr_addq_bra_4`: Short code fragment that copies d5 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_move_neg_bsr_addq_bra_3`: Short code fragment that copies d5 to d0, then negates d0, then copies d0 to the stack, then calls another routine, then adds 4 to a7, then jumps to another point in the code.
- `frag_bsr_pea_addq_bra_2`: Short code fragment that calls another routine, then pushes the address of a fixed memory address onto the stack (2 times in a row), then calls another routine (2 times in a row), then adds 8 to a7, then jumps to another point in the code.
- `initialize_audio_components`: Calls a routine, pushes two values onto the stack, calls another routine with those values, then calls a third routine before restoring registers from the stack and returning.
- `initialize_screen_window`: Initializes screen and window structures by calling intuition library functions and storing their return values in global variables, then sets up menu strip for the window.
- `initialize_editor_system_3`: Initializes editor system components by setting up screen elements, processing file operations, and managing DOS library calls for file handle management and screen display updates.
- `process_file_operations_4`: Processes file handle operations by calling DOS library routines with parameters loaded from stack offsets, and performs string manipulations using a global table entry counter and data pointers.
- `calculate_tile_coordinates`: Calculates tile coordinates by processing row and column data, then performs memory operations to copy tile information between buffers using calculated offsets.
- `process_table_entries_2`: Iterates through a table using a counter from a global variable, processes entries at specific offsets, and calls another routine with data.
- `validate_and_copy_string`: Checks stack pointer against a global limit, copies string data from table entries using process_table_entries routine, and returns a pointer to the result.
- `update_tile_attributes`: Updates tile attribute bits based on coordinate differences and table indices, then calls another routine to process screen elements.
- `update_screen_elements`: Updates screen elements by processing table entries and performing bit manipulation on coordinates, then copies data from a source buffer to a destination buffer using string operations.
- `calculate_coordinates_2`: Computes and stores coordinate values by performing bit shifts, additions, and subtractions on input data, then updates a global variable with the calculated result.
- `calculate_render_bounds`: Calculates rendering boundaries based on global parameters and stores the result in a local structure, then calls another routine with computed dimensions and returns a pointer to the result.
- `copy_tile_data_2`: Copies tile data from a source table to a destination buffer, processing multiple tiles and updating pointers accordingly.
- `copy_tile_data_3`: Copies tile data from a source buffer to a destination table, processing multiple rows and columns of tile information.
- `update_tile_data_3`: Processes tile data entries in a grid structure, updating tile information and calling routines to handle tile rendering or storage.
- `format_integer_string_2`: Converts a signed integer into a decimal string representation, storing the result in a local buffer.
- `update_tile_offset`: Updates a tile offset value in a global variable by adding a parameter and masking with 255, then calls multiple routines to process tile data and formatting.
- `update_tile_data_4`: Calculates tile coordinates and updates a tile value in a grid structure using fixed-point arithmetic and bit manipulation.
- `copy_entry_to_buffer`: Reads a value from a global variable, writes it to a buffer pointed to by another global variable, and increments a counter until it reaches 65536.
- `function_epilogue_35`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_editor_4`: Initializes editor data structures by setting up pointers and calling library routines to prepare for level editing operations.
- `frag_addq_bra_18`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_36`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `initialize_tile_processing`: Initializes tile data processing by setting up loop counters and calculating table offsets based on coordinates, then reads byte values from a table, extends them to words, multiplies by sixteen, and adds a value to a global variable.
- `frag_addq_bra_19`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `process_tile_data`: Processes tile data by calculating addresses and performing memory operations on a grid of tiles, updating counters and returning when complete.
- `frag_addq_bra_20`: Short code fragment that adds 1 to d4, then jumps to another point in the code.
- `function_epilogue_37`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `calculate_grid_coordinates`: Calculates grid coordinates using bit manipulation and stores intermediate values in local stack space, then calls DOS library functions to perform file operations.
- `frag_move_addq_moveq_not_and_bra`: Short code fragment that copies d6 to d0, then adds 1 to d0, then copies d0 to d6, then loads 0 into d1, then inverts d1, then masks d6 with d1, then adds 1 to d4, then jumps to another point in the code.
- `function_epilogue_38`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `process_grid_elements_2`: Iterates through a grid of elements using nested loops with counters in d7 and d6, performs calculations on coordinates, and calls DOS library functions for file I/O operations.
- `frag_addq_bra_21`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `function_epilogue_39`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `process_tile_grid`: Iterates through a two-dimensional grid of tile elements, processing neighboring cells and updating their values based on specific conditions.
- `frag_addq_bra_22`: Short code fragment that adds 1 to d6, then jumps to another point in the code.
- `function_epilogue_40`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `store_tile_data`: Processes tile data by calculating memory addresses based on grid coordinates, stores calculated values into memory locations, and calls DOS library functions to read from files.
- `frag_addq_bra_23`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `process_grid_elements`: Processes a grid of elements by iterating through rows and columns, calling two functions for each element, and updating counters.
- `frag_addq_bra_24`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `function_epilogue_41`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `update_tile_map`: Updates tile map elements by iterating through rows and columns with counters in d7 and d6, performs calculations on coordinates, and calls DOS library functions for file operations.
- `frag_addq_bra_25`: Short code fragment that adds 1 to d7, then jumps to another point in the code.
- `function_epilogue_42`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `read_tile_data`: Reads tile data from a file using DOS library calls, processes the data based on grid coordinates, and stores results in memory locations calculated from input parameters.
- `frag_addq_bra_26`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `iterate_tile_map`: Iterates through a tile map structure using nested loops with counters in d4 and d5, performing operations on tile data at calculated addresses.
- `frag_addq_bra_27`: Short code fragment that adds 1 to d5, then jumps to another point in the code.
- `function_epilogue_43`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `open_and_read_file`: Opens a file with specific permissions, reads data into memory, closes the file handle, and returns the file handle value or zero if operation failed.
- `load_resource_files`: Loads three different resource files by opening them with specific names and reading data into designated memory locations.
- `frag_movea_jsr_bsr_lea_clr_movem_rts`: Short code fragment that copies the memory at an offset from a4 to a0, then copies the memory at an offset from a4 to a6, then calls another routine (3 times in a row), then loads the address of the memory at an offset from a4 into a0, then clears an indexed entry from a0, then restores saved registers from the stack, then returns.
- `write_file_entry`: Writes a filename extension to a buffer at an offset determined by a word value from global data, then opens a file with specific access mode, writes data to it, and closes the file handle.
- `write_file_entries`: Writes filename extensions to a buffer at an offset determined by a word value from global data, then opens and writes file contents using OS library calls.
- `compute_render_parameters`: Processes a byte value from a table using bit manipulation and performs multiple fixed-point arithmetic operations with various constants before calling hardware rendering routines.
- `compute_and_store_value`: Processes a byte value from a table using bit manipulation and performs multiple fixed-point arithmetic operations with various constants.
- `process_tile_data_loop`: Iterates through a series of tile entries using a counter, processes each entry by reading specific values from memory locations, performs fixed-point arithmetic operations, and calls another routine to handle the processed data.
- `manage_dos_operations`: Compares a stack pointer with a memory value, performs several DOS library calls with different parameters, and returns after setting up various data pointers and performing arithmetic operations.
- `fill_buffer_with_data`: Copies bytes from a source buffer to a destination buffer at an offset calculated from a global variable, repeating this process for a fixed count of iterations.
- `fill_character_buffer`: Fills a character buffer with spaces starting at a calculated address, iterating up to nine times based on a global variable's value.
- `frag_bsr_movem_rts`: Short code fragment that calls another routine, then restores saved registers from the stack, then returns.
- `close_editor_resources_2`: Closes editor-related system resources including a window, screen, and multiple memory blocks, then closes several executable libraries.
- `empty_stub_17`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_18`: Empty routine: returns to the caller immediately without doing anything.
- `validate_and_access_entry`: Validates table entry access and performs file operations on the validated entry, returning an error code if a global flag indicates failure.
- `parse_command_line_3`: Parses command line arguments into a table of string pointers, handling quoted strings and whitespace separation.
- `process_table_entries`: Iterates through a table using a counter from a global variable, processes entries at specific offsets, and calls another routine with data from the table.
- `append_bounded_string_7`: Appends characters from a source string to a destination string up to a specified limit, then writes a terminating zero byte.
- `free_memory_blocks_v2`: Frees a linked list of memory blocks starting at another global variable, clears the global pointers, and returns zero.
- `process_file_operation_3`: Processes a file operation by validating input parameters, calling a file position update routine, and then performing a lookup operation on a table using the updated position.
- `validate_and_process_entry_2`: Checks entry conditions in a table, calculates a difference, and passes the result to another routine if the conditions are met.
- `write_file_data_5`: Writes data to a file handle using a global variable as the buffer pointer, clears a status flag, and updates an error code if the write operation fails.
- `update_file_position_2`: Adjusts a file position based on input parameters and updates a global variable with the result.
- `close_file_and_return`: Checks a global variable for zero, and if non-zero, calls another routine before closing a file handle and returning zero.
- `load_and_copy_string`: Loads a library handle if not already loaded, copies a string from a global buffer to a local buffer, null-terminates the string in the local buffer, and stores the address of the local buffer in another global variable.
- `compute_fixed_point_product_v2`: Multiplies two 32-bit fixed-point values and returns the 32-bit result in fixed-point format using cross multiplication of high and low parts.
- `normalize_fixed_point_divide_6_2`: Processes two signed 32-bit values in registers d0 and d1 to perform fixed-point division, handling negative inputs by negating them before calling another routine, then returns the result.
- `normalize_fixed_point_divide_6`: Performs 32-bit division with fixed-point normalization and returns a 64-bit result with quotient in high 32 bits and remainder in low 32 bits.
- `validate_and_store_value`: Reads a byte from a global variable, compares it with 79, and stores 79 in the global variable if the read value is less than 79.
- `copy_and_write_data`: Copies data from one memory location to another in a loop, clears a byte at a specific offset, and writes debug information to a file descriptor when a task is found.
- `open_intuition_library_4`: Checks if a global variable is null, and if so, calls exec.OpenLibrary with a string reference to intuition.library.
- `function_epilogue_44`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `validate_and_lookup_entry`: Validates an index against bounds, checks if a table entry exists, and returns the address of that entry or zero if invalid.
- `check_signal_and_call`: Checks for a specific signal bit pattern and calls another routine if the condition is met, returning a value based on the signal status.
- `frag_bsr_rts_9`: Short code fragment that calls another routine, then returns.
- `call_intuition_request`: Calls the intuition library's AutoRequest function with parameters from the stack and returns its result.

### peek

- `initialize_and_process_4`: Initializes a global data structure, sets up signal handling, processes system messages, and handles file operations including opening and reading from a file specified in the message.
- `cleanup_and_exit_6`: Performs cleanup operations including closing libraries, handling interrupts, and replying messages before returning to the caller.
- `frag_lea_moveq_jsr_move_beq_rts_10`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to the memory at an offset from a4, then branches if the last result was zero, then returns.
- `copy_string_with_padding`: Copies a string from a source buffer to a destination, padding the result with null bytes up to a specified length.
- `empty_stub_19`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_20`: Empty routine: returns to the caller immediately without doing anything.
- `execute_file_operation`: Executes a file operation by validating input parameters and performing file access operations, returning an error code if a global flag indicates failure.
- `fall_through_entry_3`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `process_string_characters`: Processes characters from a string, decrements a counter, and writes characters to a buffer or calls another routine based on the counter value.
- `parse_string_characters_2`: Processes characters from a string buffer, handles special character sequences like percent signs, and appends processed bytes to a managed output buffer.
- `frag_ori_bra_4`: Short code fragment that merges 24576 into the memory just below a4 (moving a4 down), then merges 120 into the memory at a0, then jumps to another point in the code.
- `frag_ori_movea_move_bra_3`: Short code fragment that merges 24576 into an indexed entry from a0, then merges 24576 into an indexed entry from a3, then copies the memory at an offset from a5 to a0, then copies the memory at a0 (advancing a0) to a2, then copies a0 to the memory at an offset from a5, then jumps to another point in the code.
- `decode_hex_digits`: Extracts and decodes four-bit values from a data stream, storing them as hexadecimal characters in reverse order starting at a local stack location.
- `frag_clr_bra_3`: Short code fragment that clears the memory at an offset from a5, then jumps to another point in the code.
- `parse_command_line_4`: Parses command line arguments from a string, storing pointers to each argument in a table and null-terminating them.
- `initialize_and_update_structure_fields`: Initializes structure fields based on a memory allocation result, updates flags and counters, and returns zero or negative one.
- `append_byte_to_buffer_2`: Appends a byte value to a managed buffer structure, updating the buffer's pointer and capacity while handling overflow conditions and specialized character processing.
- `process_file_entries_loop`: Iterates through a linked list of file entry structures using a counter, checks specific bit flags in each entry, and calls another routine with data from the entry when conditions are met.
- `append_bounded_string_8`: Appends characters from a source string to a destination string up to a specified limit, writes a null terminator, and returns the destination pointer.
- `skip_characters_with_flag`: Skips characters in a string while a specific bit flag is set in a lookup table, and returns the final character pointer.
- `format_integer_string`: Formats a signed 32-bit integer into a decimal string representation, handling negative numbers by prepending a minus sign, and returns the length of the resulting string.
- `convert_negative_to_ascii`: Converts a negative number in register d0 to ASCII representation starting at address in a0, setting a hyphen byte if the number is negative and calling another routine to store digits.
- `parse_decimal_string_to_long_2`: Scans the string argument for an optional sign and decimal digits, accumulates the value in d1, stores the long through the second pointer and returns the number of characters consumed.
- `allocate_and_link_memory_block`: Allocates memory based on size parameter, links it into a memory pool structure, updates counters, and returns zero or negative one.
- `read_file_data_3`: Reads data from a file descriptor using a function pointer, checks for errors, and returns an error code when operations fail.
- `free_memory_chain`: Frees all memory blocks in a linked list starting from a global pointer, clears the pointers, and returns zero.
- `read_file_data_4`: Reads file data at a specified position and returns the result or an error value.
- `allocate_memory_block`: Allocates a memory block using the system allocator and initializes its header fields with pointer values from a global structure, then returns a pointer to the allocated block's data area.
- `allocate_memory_block_6`: Allocates a memory block of specified size, manages memory pool structures, and returns a pointer to the allocated block or zero on failure.
- `frag_move_jsr_addq_rts_4`: Short code fragment that copies d7 to the stack, then copies the memory at an offset from a7 to d7, then copies d7 to the stack, then calls another routine, then adds 4 to a7, then copies the top of the stack to d7, then returns.
- `process_file_entries`: Iterates through a linked list of file entry structures, checking specific bit flags and calculating a length difference before calling another routine with the calculated values.
- `write_file_data_6`: Writes data to a file descriptor, checks for errors using an I/O error function, and updates error status variables if the write fails.
- `seek_file_position_5`: Seeks a file position based on parameters, handles different seek modes, and returns the calculated position or an error value.
- `read_file_data_2`: Reads data from a file descriptor, checks for errors using an I/O error function, and updates error status variables if the read fails.
- `close_file_handle_5`: Checks a global variable for zero, and if non-zero, calls another routine before closing a file handle and returning zero.
- `open_intuition_library_5`: Opens the intuition library if not already open, copies a string from a global pointer to a local buffer, and calls another routine with specific parameters.
- `compute_fixed_point_product_7`: Multiplies two 32-bit fixed-point values and returns their product as a 32-bit fixed-point value by combining cross terms from the high and low parts of both inputs.
- `perform_fixed_point_division`: Performs fixed-point division of two 32-bit values using normalization techniques and returns the 64-bit result in the high word.
- `normalize_fixed_point_divide_7`: Performs fixed-point division of a 32-bit dividend by a 32-bit divisor using normalization, returning a 64-bit result with quotient in high 32 bits and remainder in low 32 bits.
- `process_character_data`: Initializes a counter, reads a byte from a memory location, compares it with a constant, and copies data to another location in a loop.
- `write_debug_output`: Copies characters from one memory location to another, writes debug information to a file descriptor, and calls another routine for additional processing.
- `open_intuition_library`: Opens the intuition library if not already open, stores its handle in a global variable, sets up a window position, and calls another routine to display a dialog box.
- `function_epilogue_45`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `lookup_memory_entry`: Validates an index against array bounds, checks if a memory entry exists at that index, and returns a pointer to the entry or sets an error code if validation fails.
- `check_signal_and_execute_5`: Checks for a specific signal bit pattern and executes a function pointer if the condition is met, returning a value based on the signal status.
- `frag_bsr_rts_10`: Short code fragment that calls another routine, then returns.
- `display_auto_request`: Calls the intuition library's AutoRequest function with window and text parameters from the stack, then returns the result of that call.
- `load_and_process_value`: Loads a value from a global variable, processes it through another routine, and stores the result in memory before returning it.

### 8

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.

### 8

- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.

### diskfont.library

- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `check_and_set_font_handle`: This library routine calls a routine via a table entry using a library base.
- `initialize_diskfont_library`: Initializes the diskfont library by opening dos.library and graphics.library, allocating memory for a structure, and setting up its internal pointers and fields.
- `cleanup_font_resources`: Cleans up font resources by checking flags, performing cleanup operations on font structures, updating linked list pointers, and unloading segments before returning a value.
- `cleanup_font_structure`: Checks if certain flags are clear, performs cleanup operations on font structures, and updates linked list pointers before returning a value or setting an error flag.
- `fall_through_entry_4`: Entry point part-way through straight-line code: runs two instructions (bset.b, moveq) and then falls through into the code that follows, with no return of its own.
- `empty_stub_21`: Empty routine: returns to the caller immediately without doing anything.
- `clear_flag_and_increment_counter`: Library code that clears the most significant bit of a byte at a fixed offset and increments a short integer at another fixed offset.
- `frag_subq_bne_btst_beq_jmp`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 7 of the memory at an offset from a6, then branches if the last result was zero, then jumps to another point in the code.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `compute_scaled_offset`: Computes a signed integer from two structures: a scaled difference between one 16-bit field in each, then for each of seven bit positions in two flag bytes where the bits differ it subtracts a weight from a global table.
- `load_and_install_disk_font`: Searches the FONTS: location for a font file, reads and checks its header, allocates a table of candidate entries and selects the highest-scoring one.
- `call_open_font`: Library stub: loads its arguments and the graphics library base, calls OpenFont and returns its result to the caller.
- `call_close_font`: Library stub: loads its arguments and the graphics library base, calls CloseFont and returns its result to the caller.
- `call_add_font`: Library stub: loads its arguments and the graphics library base, calls AddFont and returns its result to the caller.
- `call_open`: Library stub: loads its arguments and the dos library base, calls Open and returns its result to the caller.
- `call_close`: Library stub: loads its arguments and the dos library base, calls Close and returns its result to the caller.
- `call_read`: Library stub: loads its arguments and the dos library base, calls Read and returns its result to the caller.
- `call_lock`: Library stub: loads its arguments and the dos library base, calls Lock and returns its result to the caller.
- `call_un_lock`: Library stub: loads its arguments and the dos library base, calls UnLock and returns its result to the caller.
- `call_examine`: Library stub: loads its arguments and the dos library base, calls Examine and returns its result to the caller.
- `call_ex_next`: Library stub: loads its arguments and the dos library base, calls ExNext and returns its result to the caller.
- `call_current_dir`: Library stub: loads its arguments and the dos library base, calls CurrentDir and returns its result to the caller.
- `call_io_err`: Library stub: loads its arguments and the dos library base, calls IoErr and returns its result to the caller.
- `call_load_seg`: Library stub: loads its arguments and the dos library base, calls LoadSeg and returns its result to the caller.
- `call_un_load_seg`: Library stub: loads its arguments and the dos library base, calls UnLoadSeg and returns its result to the caller.
- `call_parent_dir`: Library stub: loads its arguments and the dos library base, calls ParentDir and returns its result to the caller.
- `call_forbid`: Library stub: loads its arguments and the exec library base, calls Forbid and returns its result to the caller.
- `call_permit`: Library stub: loads its arguments and the exec library base, calls Permit and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_add_tail`: Library stub: loads its arguments and the exec library base, calls AddTail and returns its result to the caller.
- `copy_null_terminated_string`: As part of library code, this routine copies bytes from a source pointer to a destination pointer until a null terminator is encountered.
- `frag_movea_move_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `skip_to_string_terminator_and_call`: The routine increments a pointer until it reaches the terminating zero byte of a zero-terminated string and then calls another routine with the pointer to that terminator.
- `frag_movea_moveq_bra`: Short code fragment that copies the memory at an offset from a7 to a0, then loads 0 into d0, then jumps to another point in the code.
- `frag_movea_bra`: Short code fragment that copies the memory at an offset from a7 to a1, then copies the memory at an offset from a7 to a0, then jumps to another point in the code.
- `frag_movea_move_bra_2`: Short code fragment that copies the memory at an offset from a7 to a0, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `frag_cmp_bne_move_bra`: Short code fragment that compares d1 with d0, then branches if the last result was not zero, then copies a0 to d0, then jumps to another point in the code.
- `frag_addq_move_bne_moveq_rts`: Short code fragment that adds 1 to a0, then copies the memory at a0 to d1, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `find_last_character_in_string`: Scans a string backward from its end for the given character and returns a pointer to its last occurrence, or zero when it is absent.
- `skip_past_path_separator`: Looks for the slash or colon character in the string and returns a pointer just past the first one found, or the original pointer when neither occurs.
- `process_font_data`: Processes font character data by copying bytes from a source buffer to a destination, updating counters and structure fields based on comparisons.
- `load_disk_font`: Initializes a disk font table by allocating memory, copying font data, and setting up character mappings based on directory entries.
- `load_disk_font_table`: As library code, this routine builds a table for a disk font.
- `dispatch_font_request`: As part of library code, this routine reads a pointer and an argument from the stack and passes them to another routine.
- `call_unknown_handler`: The routine invokes another unnamed function and returns.
- `call_external_handler`: The routine calls another unnamed routine and returns.
- `frag_movem_jsr_addq_rts`: Short code fragment that saves registers on the stack, then calls another routine, then adds 8 to a7, then returns.
- `call_another_routine`: This library routine is library code that acts as a thin wrapper which immediately invokes another routine and then returns without performing any additional operations.

### Magelore (1990)(J. Podesta)[cr PNS].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### ml.combat.o (raw code file, load address unknown)

- `frag_move_movem_unlk_rts_2`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a3 (2 times in a row), then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `function_epilogue_46`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `function_epilogue_47`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.

### ml.inter.o (raw code file, load address unknown)

- `initialize_audio_channels`: Initializes audio channel registers by copying values from memory locations, clears several DMA control registers, and sets up sound buffer pointers for audio playback.
- `frag_addq_cmpi_bne_clr_bra`: Short code fragment that adds 1 to a fixed memory address, then compares a fixed memory address with 6, then branches if the last result was not zero, then clears a fixed memory address, then jumps to another point in the code.
- `update_audio_channels_2`: Updates audio channel settings by calling another routine multiple times for different channels, then calls a routine to process audio data and returns immediately.
- `empty_stub_22`: Empty routine: returns to the caller immediately without doing anything.
- `update_position_bounds`: Updates a position value based on input parameters, clamps it within specific bounds, and stores the result in memory locations related to movement control.
- `manage_audio_playback`: Manages audio playback by setting up channel pointers, performing loop operations to initialize registers, and updating counters for audio sample processing.
- `empty_stub_23`: Empty routine: returns to the caller immediately without doing anything.
- `process_audio_sample_data`: Processes audio sample data by loading values from tables, performing calculations with multipliers, and storing results into audio channel registers for playback.

### ml.people.o (raw code file, load address unknown)

- `function_epilogue_48`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_movem_unlk_rts_move_beq_cmp_movea`: Short code fragment that restores saved registers from the stack, then removes the stack frame held in a5, then returns, then copies a2 to d0, then branches if the last result was zero, then copies the memory at a2 to d0, then compares d0 with d7, then branches if the last result was zero, then copies the memory at an offset from a2 to a2, then jumps to another point in the code.
- `function_epilogue_49`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `function_epilogue_50`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
