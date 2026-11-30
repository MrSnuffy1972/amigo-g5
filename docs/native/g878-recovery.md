# Game 878 (holiday lemmings 1994 (1994)(dma design)[cr pdx]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/00878). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901234 top-level bytes in 91 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 14 of 14 units identical (bytes and relocations), 7 raw-word lines |
| Functions named and described | pass, 431 of 431 named (0 author symbols), 431 of 431 described (110 by rule, 43 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 1739 of 1739 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 5271 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 11610 of 11611 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| asset | 175578 |
| code | 40278 |
| data | 287722 |
| padding | 15704 |
| unused | 381952 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| run | 2 | 458 | 12 |
| type | 2 | 363 | 12 |
| why | 2 | 148 | 4 |
| echo | 2 | 241 | 10 |
| failat | 2 | 297 | 11 |
| cd | 2 | 282 | 5 |
| IconX | 12 | 806 | 37 |
| HolidayLemmings1994 | 4 | 8067 | 295 |
| Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:PARADOX | 5 | 921 | 41 |
| Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |
| tune1#unpacked (raw code file, load address unknown) | 1 | 0 | 0 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 4 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 5 | 1 |

## Cases handled

- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level000: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1196 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level001: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1152 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level002: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1208 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level003: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1344 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level004: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1952 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level005: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1404 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level006: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1744 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level007: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1572 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level008: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1360 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level009: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1380 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level010: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1428 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level011: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1464 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/tune1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3164 -> 5271 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level012: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1836 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/tune2: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1396 -> 5415 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level013: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1116 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/tune3: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1700 -> 5211 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level014: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1244 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/level015: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (1636 -> 8192 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/ground1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (4708 -> 15088 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/ground3: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (22720 -> 35560 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/leveldata: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3956 -> 7792 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/objects1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (13396 -> 52690 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/Objects3: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (10508 -> 40650 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/panel1: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (3064 -> 12800 bytes)
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/icons: ByteKiller EOF Data (xfd)-packed, unpacked with ancient (51252 -> 89178 bytes)
- runtime segment an address: 1 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- holiday lemmings 1994 (1994)(dma design)[cr pdx]/Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:HolidayLemmings1994/tune1#unpacked: raw code file no run loaded verbatim: recovered position-independently (load address unknown)
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 2 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 1 immediate+address, 1 immediate+displacement
- RAMSCAN: 2 confirmed routine segment(s) from the run-end RAM image, 50 bytes, added as run-time units
- 1 never-loaded region(s), 5271 bytes, recorded as UNVERIFIED DATA (under 5% of bytes decode as instruction flows; Karl 4 Nov 2026, 5% from 5 Nov)

## Cracktros (kept, not protection)

- none

## Copy protection found

- `restore_chip_state_from_block` (HolidayLemmings1994): Writes the saved chip state back to the DMA, interrupt and audio control registers, with interrupts disabled first and the enable bits set afterwards. Kind: loader/sabotage path (hardware-specific register/register-state check). Pass path: The routine restores or sets specific hardware register states (like custom chip registers or DMA/bus-related registers) or checks certain memory-mapped I/O values, suggesting it is part of a protection-check routine that validates the disk.
- `initialize_custom_chip_state` (PARADOX): Clears two global blocks and records the status of the chip's interrupt, DMA and display control registers, then calls routines that set up the hardware. Kind: loader-based protection/sabotage path. Pass path: The routine initializes a state where certain pointers and registers (like `_DAT_00dff09a` and `_DAT_00dff096`) or branch targets (`_DAT_00000068`, `_DAT_0000006c`) are set to specific or masked values, likely preparing the environment for .

## Functions


### run

- `find_max_and_prepare_buffer`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_sixteen_longwords_to_pointer`: When the output pointer is non-null, copies sixteen longwords from a fixed offset in the base record into it.
- `initialize_entity_structure`: Initializes a structure by clearing several fields, setting a byte at offset 28 from a table using an index at offset 20, and copying a sequence of bytes from a source buffer to a destination buffer via a loop.
- `update_entity_state_and_index`: Fetches a byte from a table using an index stored at offset 0 of a structure, stores it at offset 20 of the same structure, and calculates a new index at offset 24.
- `copy_byte_to_array_with_offset`: Calculates a destination index by adding a value from offset 12 of a structure to 11, then uses this index to copy a byte from a source array at offset 24 of the same structure into a target array at offset 84 of the structure, scaled by 4.
- `update_entity_state_and_call_handler`: Updates several fields in a structure pointed to by a0 using values from a structure in a1, including setting a byte at a calculated offset to 10 and copying longwords between structures.
- `frag_moveq_add_bra`: Short code fragment that loads 1 into d1, then adds the memory at an offset from a1 to d1, then jumps to another point in the code.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `modify_attribute_byte`: Performs a bitwise AND on a byte at offset 48 of a structure in a1 with 128, and if the result is zero, sets bits 24 through 31 of that same byte and branches.
- `update_entity_attribute_and_call_handler`: Copies a longword from offset 64 to offset 108 of a structure in a1, then calls a routine using parameters loaded from a2 and a4, finally storing the result from d1 into offset 28 of the structure in a1 and branching based on whether that result is zero.
- `reset_entity_state`: Clears several fields in an entity structure at an offset calculated from values in a structure in a1, updates a pointer and several longwords in the same structure, and calls two other routines before performing conditional data updates and an indirect jump.
- `process_game_state`: Calls several subroutines using values from a structure in a2, updates a longword at offset 128 of a structure in a1, and conditionally decrements a value at an offset within a structure in a0 before jumping to a location in a6.

### type

- `find_max_and_prepare_buffer_2`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_fixed_size_block`: copies a fixed number of words from a memory location or table into a stack-based or local buffer.
- `update_lemming_state_and_process_actions`: Increments a longword in a structure and performs a series of lookups in a table to update various status offsets in a second structure.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_moveq_move_bra`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a2, then jumps to another point in the code.
- `frag_moveq_move_bra_2`: Short code fragment that loads 255 into d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `calculate_and_call_routine`: Calculates an offset by shifting a value from a structure in a1 and adding a value from a structure in a1, reads a byte from a table using this offset, and calls another routine before branching to another routine.
- `fetch_and_dispatch_table_value`: Calculates an offset by shifting a longword from a structure in a1 and adding another longword from a1, reads a byte from a table at that offset into d2, calls another routine with d0 set to 240 and a4 pointing to a value from a structure in a2, then branches to another routine based on whether d1 matches 72 or 78.
- `update_and_call_subroutines`: Increments a longword at offset 224 of a structure in a1, then performs several lookups in a table using values from a1 and a0 to update offsets 212 of a1 and 612 of a2, and finally calls three subroutines using values from a2 and a5.
- `update_state_and_call_subroutines`: Stores 1 in a global variable at offset 616 of a2, calls another routine with d0 set to 232 and a4 pointing to a value from a2, then performs several conditional calls to other routines using various values from a2 and a4, and finally stores 5 in a global variable at offset 632 of a2 before branching to another routine.
- `frag_bra_2`: Short code fragment that jumps to another point in the code.
- `frag_move_movea_jsr_jmp`: Short code fragment that copies 232 to d0, then copies the memory at an offset from a2 to a4, then calls the routine whose address is in a5, then jumps to the address in a6.

### why

- `find_max_and_prepare_buffer_3`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_buffer_block`: copies a fixed number of words from a memory location to a stack-based or temporary buffer.
- `execute_conditional_calls`: Sets a bit in a byte at a calculated address, performs a series of calls to a routine using a pointer in a5, and finishes with an indirect jump.
- `execute_multiple_calls`: Calls a routine using a pointer from a5 twice with d0 set to 24 and d1 set to a third of the value at offset 156 of a4, then performs an indirect jump.

### echo

- `find_max_and_prepare_buffer_4`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_data_to_stack`: copies a fixed number of words from a memory location or structure offset to the current stack pointer.
- `update_entity_range_and_loop`: Updates a value in a structure via a pointer in a1 and calls another routine to fetch data from a table.
- `update_entity_state_and_range`: Fetches an index from a structure in a1 to access a table in a0, then calls another routine twice to retrieve values that are stored in offsets 328 and 332 of the structure in a1.
- `frag_move_bra`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `update_structure_counters_2`: Stores 1 in offset 328 of a structure in a1, calculates an index using a value from a0 and a longword from a1, and then performs arithmetic on longwords at offsets 328, 332, and 336 of the structure in a1.
- `frag_move_bra_2`: Short code fragment that copies the memory at an offset from a1 to d1, then copies d1 to the memory at an offset from a1, then jumps to another point in the code.
- `process_list_and_call`: Shifts values within a structure, compares a longword at offset 332 with a longword at offset 340, and if the comparison passes, calls a routine using a pointer in a5 after performing table lookups and pointer arithmetic.
- `call_routine_on_condition`: Shifts a longword in d1, checks a value at an offset in a structure, and if that value is zero, calls a routine using a pointer in a5 with d0 set to 384.
- `conditional_execute_calls`: If the longword at offset 1384 of a2 is non-zero, calls a routine using a5 twice with d0 set to 460 and 384 respectively; if the result in d1 is non-zero, calls it again with d0 set to 384 and d1 set to 0, then performs an indirect jump.

### failat

- `find_max_and_prepare_buffer_5`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_list_header_elements`: copies a fixed number of dwords from a memory-resident structure to a stack-allocated buffer.
- `initialize_parsing_parameters`: Sets a bit in a value on the stack, copies a byte from a table in a0 using an index in d2 to offset 12 of a structure in a1, clears offsets 4 and 16, sets offset 8 to 1, and calls another routine.
- `parse_input_string`: Increments a longword at offset 8 of a structure in a1, enters a loop that fetches bytes from a table in a0 using an index derived from a1, performs several comparisons and conditional branches, and calls a routine using a pointer in a5.
- `loop_and_update_index`: Calls a routine using a pointer in a5, then enters a loop that fetches bytes from a table using an index from a structure, updates a longword at offset 4 of a structure, and increments a value at offset 8 of a structure until a condition is met.
- `jump_to_negated_address`: Calls a routine using a pointer in a5, then checks a longword at offset 16 of a structure; if non-zero, it loads a longword from offset 4 of a structure, negates it, and branches.
- `frag_move_jmp`: Short code fragment that copies the memory at an offset from a1 to d1, then jumps to the address in a6.
- `execute_sequence_of_calls`: Calculates a value based on a1, stores it at offset 4 of a1, calls a routine using a pointer in a5, then performs a second call using a pointer in a5 with a different address in a4, and if d1 is zero, performs a third call using a pointer in a5 with a third address in a4 before branching.
- `check_table_and_call`: Checks a longword at an offset in a structure, and if it is zero, calls a routine using a pointer in a5 with d0 set to 224 and a4 pointing to a structure at offset 296 of a2.
- `update_entity_state_and_check_bounds`: Fetches a value from a table using an index scaled by four, calls a routine with a specific command, and stores the result back into a structure.
- `copy_and_call_routine`: Copies a longword from offset 212 of a1 to offset 556 of a2, calls a routine using a5 with d0 set to 228 and a4 pointing to offset 40 of a2, then performs an indirect jump.

### cd

- `find_max_and_prepare_buffer_6`: The routine walks a linked list of entries to find the maximum value stored in a field and then, if a condition is met, writes a small header, fills a buffer with sequential words, and sets up a stack frame for a call.
- `copy_data_block`: Copies a fixed number of words from a source address to a destination address if a pointer is non-null.
- `initialize_and_update_object_structure`: Updates a bit in a byte via a pointer, calculates and stores several word-aligned offsets within a structure pointed to by a1, and performs a series of conditional calls to another routine to update various fields in a structure pointed to by a2 based on values retrieved from a1 and a0.
- `process_conditional_data_shift`: Shifts a longword in d1, calls a routine using a pointer in a5 with d0 set to 720 twice, then accesses a table using a value from a1 to conditionally call another routine and update a longword in a structure in a2.
- `process_complex_sequence`: Performs a series of calls to a routine using a5 with d0 set to 720 and various a4 pointers, updates a longword at offset 440 of a1, and conditionally executes further calls and an indirect jump based on values in a0 and a2.

### IconX

- `parse_startup_command_arguments`: Program entry that allocates a process record and parses its argument text into words, unescaping quoted text and the star-N and star-E escape codes.
- `restore_patch_state`: Retrieves a pointer from a global structure and saves a parameter into a slot within a structure pointed to by that pointer.
- `dispatch_cli_or_workbench_start`: Chooses between a command-line start and a Workbench start by checking a parameter and a byte in a structure, then proceeds to allocate memory, parse decimal values, and perform various library calls including icon and exec functions.
- `build_wait_and_endcli_command`: Builds a command string from a template and the given name, including a wait command with a long timeout and an endcli redirected to NIL, after checking whether the name starts with a dot.
- `install_library_functions`: Creates and installs a library from a descriptor: it makes the library structure, sets up its function table, and returns the result.
- `scan_ram_entries_for_names`: Allocates a buffer, walks a linked list of entries, copies entries with name bytes above 31 into the buffer using various helper routines, performs string replacements, and returns a value.
- `concatenate_strings_and_call_helper`: Copies a null-terminated string into a destination buffer, appends a second null-terminated string to that buffer, and then calls another routine with the buffer pointer and the total length of the combined strings.
- `count_string_length`: Counts the bytes before the zero terminator and returns that count.
- `copy_null_terminated_string`: Copies bytes from the source to the destination one at a time, up to and including the zero terminator.
- `call_helper_at_string_end`: Advances to the zero terminator of the string and passes that end pointer and the second argument to a routine.
- `parse_signed_decimal`: Parses a signed decimal integer from a null-terminated character string, handling an optional leading sign.
- `call_supervisor`: Library stub: loads its arguments and the exec library base, calls Supervisor and returns its result to the caller.
- `call_exit_intr`: Library stub: loads its arguments and the exec library base, calls ExitIntr and returns its result to the caller.
- `call_schedule`: Library stub: loads its arguments and the exec library base, calls Schedule and returns its result to the caller.
- `call_reschedule`: Library stub: loads its arguments and the exec library base, calls Reschedule and returns its result to the caller.
- `call_dispatch`: Library stub: loads its arguments and the exec library base, calls Dispatch and returns its result to the caller.
- `call_exception`: Library stub: loads its arguments and the exec library base, calls Exception and returns its result to the caller.
- `call_make_library`: Library stub: loads its arguments and the exec library base, calls MakeLibrary and returns its result to the caller.
- `call_make_functions`: Library stub: loads its arguments and the exec library base, calls MakeFunctions and returns its result to the caller.
- `call_init_resident`: Library stub: loads its arguments and the exec library base, calls InitResident and returns its result to the caller.
- `call_enable`: Library stub: loads its arguments and the exec library base, calls Enable and returns its result to the caller.
- `call_alloc_mem`: Library stub: loads its arguments and the exec library base, calls AllocMem and returns its result to the caller.
- `call_free_mem`: Library stub: loads its arguments and the exec library base, calls FreeMem and returns its result to the caller.
- `call_alloc_entry`: Library stub: loads its arguments and the exec library base, calls AllocEntry and returns its result to the caller.
- `call_with_stack_slot_argument`: Calls another routine with its two arguments and a pointer to a stack slot as a third argument, then returns.
- `call_library_vector_198`: Library stub: loads a library base from a global variable and calls the library function at offset minus 198 of that base, returning its result to the caller.
- `call_library_vector_210`: Library stub: loads a library base from a global variable and calls the library function at offset minus 210 of that base, returning its result to the caller.
- `call_library_vector_318`: Library stub: loads a library base from a global variable and calls the library function at offset minus 318 of that base, returning its result to the caller.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `call_library_vector_552`: Library stub: loads a library base from a global variable and calls the library function at offset minus 552 of that base, returning its result to the caller.
- `call_library_vector_78`: Library stub: loads a library base from a global variable and calls the library function at offset minus 78 of that base, returning its result to the caller.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `call_library_vector_96`: Library stub: loads a library base from a global variable and calls the library function at offset minus 96 of that base, returning its result to the caller.
- `call_global_and_checksum_buffer`: Invokes a function pointer stored in a global variable, then computes a rolling checksum over a stack buffer until a null terminator is found.
- `tiny_move_rts`: Small routine of 2 instructions that copies d0 to (a3)+, then returns.
- `call_raw_format_vector`: Jumps through the exec library's RawDoFmt vector using the stored base, passing the caller's arguments unchanged.
- `store_byte_at_output_pointer`: Stores the low byte of the data register at the address held in the address register and returns.

### HolidayLemmings1994

- `run_main_frame_loop`: Program entry that sets a colour register and the DMA enable bits, then runs a frame loop.
- `save_and_reset_chip_interrupts`: Saves the DMA, interrupt and audio-control register values into the state block, then disables all interrupts.
- `restore_chip_state_from_block`: Writes the saved chip state back to the DMA, interrupt and audio control registers, with interrupts disabled first and the enable bits set afterwards.
- `copy_state_then_call_libraries`: Copies two saved values into a structure and calls a chain of library functions through a stored library base, recording the first result.
- `tail_call_exec_free_mem`: Jumps through the exec library's FreeMem vector using the stored base, passing the caller's arguments unchanged.
- `drive_port_around_helper_calls`: Writes a port value, calls a routine, writes a second value and calls the routine again, then writes the first value back.
- `call_close_library`: Wrapper that calls the exec library function CloseLibrary and returns its result to the caller.
- `load_assets_run_frame_loop`: Opens graphics.library, reads resource data through DOS and allocates memory, then runs the frame loop.
- `draw_text_glyphs_to_bitplanes_2`: Calculates a value based on two 16-bit words from a structure, performs several comparisons and arithmetic operations, and then calls another routine with a calculated address.
- `advance_timed_sequence_step`: Advances a step counter unless the disable flag is set.
- `find_entry_near_point`: Scans a table of 22-byte entries and counts those whose position falls inside a small window around a reference point.
- `update_flag_from_bit_two`: Stores a fixed word in the record and sets a global flag to all ones when bit two of a status byte is clear, otherwise zero.
- `process_position_input_state`: Handles one input event for a position record, using horizontal and vertical limits and a state code from zero to three to decide what to update.
- `increase_value_to_limit`: Raises a 16-bit value at offset four by four, or by sixteen when a flag is set, stopping before 1280.
- `decrease_value_to_zero`: Lowers a 16-bit value at offset four by four, or by sixteen when a flag is set, without going below zero.
- `empty_routine`: the routine is empty and performs no instructions or data manipulations.
- `set_fixed_word_and_call`: Sets a screen-related word in the record to a fixed value and calls a routine.
- `store_fixed_word_then_call`: Stores a fixed word at offset 94 of the record and calls a routine.
- `compute_row_byte_offset`: Returns the byte offset of a row, computed as the index minus one multiplied by 44.
- `pack_position_into_word_pair`: Adds 44 to the column in d2 and shifts it left by eight bits, then adds 128 to the row in d1 and shifts it right by one bit before OR-ing the two values into the first returned word.
- `pack_position_into_word_pair_2`: Packs the row and column into the first word using the same offset and shift as the previous routine, then adds 4096 to the shifted column and ORs the low bit of the row into the second word.
- `pack_position_into_word_pair_3`: Packs the row and column into the first word as before, then adds 47776 to the shifted column and ORs the low bit of the row into the second word.
- `pack_position_with_offset`: Packs the row and column into the first word, then copies the result to d1 and adds an address to it before returning.
- `update_global_value`: Writes the return value of a routine to a global variable and then sets another global variable to that value plus a large constant.
- `tick_flag_countdown`: Counts down a timer word while a toggle byte is clear.
- `handle_input_event_code`: Dispatches a character event code: digit characters set a selector and call a routine, z and x step the selector cyclically, and p or return toggles a flag.
- `draw_text_glyphs_to_bitplanes`: Renders a byte string of glyphs into four bitplanes until the end marker of 255.
- `acknowledge_pending_interrupt_event`: Reads a shared status byte and, when its low bit is set, calls through a stored routine pointer, then resets the byte to a fixed value.
- `decode_keyboard_serial_keycode`: Reads a raw key byte from the keyboard serial data register, handshakes through the CIA control register, and stores the decoded key state in a table, using a keyboard layout string to map each code.
- `split_value_at_ten_thousand`: Divides the 32-bit value in D0 by ten thousand and packs the quotient and remainder into one word, passes it to a routine, then calls a second routine.
- `format_high_word_four_digits`: Copies the upper 16 bits of the value in d2 into d0, then loops four times dividing by 10 and storing each resulting digit as an ASCII character, packing the digits most significant first into the low half of the result, and returns that value.
- `set_bitplane_pointers_for_frame`: Toggles bit 0 of the byte at offset 1 of the structure in a5 and stores the result into the pointer pair at offsets 194 and 198, then loops four times writing successive pointer pairs into a table starting at offset 2, each stepping by 8448 bytes, and returns.
- `wait_for_fire_button_press`: Loops calling a routine and reads the CIA port A data register until one of the fire-button bits goes low.
- `decrement_countdown_clock_fields`: Increments one counter, calls two routines, then decrements a three-field countdown.
- `clear_flag_then_wait`: Clears the byte at the address held in the A5 register, then spins until another path sets that byte to a nonzero value.
- `wait_for_flag_nonzero`: Repeatedly calls a routine until its return value is zero.
- `decrement_pending_count_and_fill`: When a pending count is nonzero, decrements it and writes three runs of words through a routine call, of thirty-two, eight and sixteen entries.
- `fill_grid_cells_from_routine`: Runs a nested loop that fills sixteen rows of sixteen cells, calling a routine to compute a value for each cell and storing it at offset 2 of the structure in a1.
- `fill_rows_from_routine_values`: Runs an outer loop of sixteen iterations that calls two other routines, then an inner loop of thirty-two iterations that stores another routine-supplied value at offset 2 of the structure in a1.
- `step_packed_nibbles_toward_target`: Compares the low and middle fields of two packed words and moves the second value one step toward the first in each.
- `store_global_pointer_after_call`: Calls a routine, then stores the address of the global block into two pointer fields, one addressed through the A6 register and one through the A5 register.
- `set_global_pointers`: Calls another routine and then stores the address of a global variable into two different memory locations relative to registers.
- `write_to_pointer_offsets`: Stores the address of a global variable into two different offsets within memory structures pointed to by registers.
- `initialize_table_of_address_words`: Stores a series of fixed word constants into consecutive global table entries, several of them as pairs sharing an upper word, and zeroes the remaining slots.
- `build_stepped_pointer_tables`: Fills one table with four low and high word pointer pairs spaced by a large fixed step, then a second set of four pairs with a smaller step.
- `set_fixed_pointer_pairs`: Stores four pointer pairs into a table at offset 504, each stepping by 136 bytes, then returns the value it received in d0 unchanged.
- `set_alternate_fixed_pointer_pairs`: Writes four different fixed low word and high word pairs into the same global pointer slots and returns the input value in D0 unchanged.
- `write_four_stepped_pointer_pairs`: Writes four low and high word pointer pairs into a table, each pointer advanced by a fixed step from the previous one.
- `copy_bitmap_planes_and_clear`: Copies planar bitmap data from a source block into interleaved bitplane memory, writing each source word into several destination rows.
- `copy_bitmap_block_into_planes`: Copies ten longwords from a source table into a destination table, writing each source longword both into consecutive words and into a word 40 bytes later, then repeats this for two outer iterations, and returns.
- `zero_global_long_block`: Zeroes a large block of the global area, clearing two longs on each loop pass until the counter underflows.
- `update_timer_state`: Saves the current values of two 16-bit fields into backup memory slots and updates those fields with the results of two other routine calls.
- `store_computed_table_entries`: Copies two 16-bit fields from a structure into a backup pair, then calls routines to compute packed position values and stores each result in several table entries.
- `adjust_structure_values`: Loads two words from offset 10 of a structure in a3, calculates the difference between their low bytes, and then modifies the 16-bit value at offset 6 of the structure in a3 based on the sign of that difference.
- `update_progress_percentage`: calculates a ratio or percentage-based value and updates a status flag or record field.
- `update_percentage_and_status_flag`: Calls a series of routines, computes a percentage of one field divided by another and stores it in a record field.
- `write_status_label_for_state`: Reads a status value from offset 16 of the structure in a3 and, when it is zero, writes three colon bytes to the buffer in a1.
- `format_three_digit_counter_text`: Writes three decimal digit characters packed in a 32-bit value into a text buffer.
- `format_two_digit_counter_text`: Writes two decimal digit characters from a 16-bit value into a text buffer.
- `format_word_as_four_digits`: Converts the 16-bit value in d0 into four decimal digit characters and packs them into one 32-bit result with the most significant digit first, then returns that packed value.
- `render_two_digit_glyphs`: For a nonzero value, splits it into tens and units and copies each digit's seven glyph rows from a table into the output at a fixed row spacing.
- `advance_record_counters_with_limits`: Loops over thirty-two records, skipping inactive ones and returning early when a control byte is set.
- `call_routine_for_active_records`: Walks thirty-two records and calls a routine for each one whose first word is nonzero.
- `zero_global_word_block`: Clears a large block of words in the global area, one word per loop pass, until the counter underflows.
- `fill_entry_rectangles_by_index`: For each of sixteen entries with a nonzero first word, computes a destination from its packed coordinates and an offset table.
- `fill_record_rectangles_with_constant`: Loops over thirty-two records and, for each nonzero one, fills a rectangle of bytes with the constant nine.
- `reload_timer_and_claim_slot`: Counts down a timer and, when it expires, reloads it and claims the next slot from a four-entry pointer list.
- `refresh_display_fields_on_change`: When a level counter differs from its last value, it recomputes the display field and writes a digit character into a text buffer, then calls routines to redraw it.
- `load_palette_from_colour_chunk`: When a flag is set, searches memory for the four-character colour map chunk identifier, then converts its three-byte colour entries into packed four-bit colour words.
- `copy_selected_frame_block`: Copies 512 longs from one of four stored blocks into the global area, choosing the block from a table index minus one, modulo four.
- `set_pointer_to_indexed_block`: Stores into a record field a pointer to a block in the global area, offset by a stored index times a fixed block size.
- `initialize_record_fields_from_globals`: Calls routines, then copies several global values into record fields, derives one field from a subtraction of halved offsets, and sets a long from a routine result.
- `copy_input_record_into_state`: Copies nine values from an input record into fixed fields of a structure, then clears four counter fields and a flag byte.
- `walk_list_then_call_records`: Calls setup routines, then either walks a minus-one terminated list calling a routine for each entry or makes a single call.
- `walk_terminated_list_then_setup`: Calls two routines, then either walks a minus-one terminated list calling a routine for each entry or makes a single call.
- `copy_active_entry_rows`: For each of thirty-two entries that is active, copies a 33-byte row from a source table into a buffer at that entry's row position, skipping inactive entries.
- `compute_table_index`: Splits a 16-bit value in d0 into high and low bytes, derives a scaled index from them, computes a pointer into a table, reads three fields from that table, and calls another routine with them before returning.
- `start_blit_after_busy_wait`: Sets a pointer and several fields to fixed values, then writes the same blit size word four times, waiting for the busy flag to clear before each write.
- `fill_scaled_index_table`: Fills a table of 184 words with each index multiplied by a fixed scale, then zeroes forty-eight words at a fixed absolute address.
- `format_percentage_saved_status`: Computes a percentage from two counters and writes it into a status line, with a plural suffix character chosen by whether a count is one.
- `copy_long_run_until_wrap`: Copies a large block of words from a pointer stored in a record into the global area, running until a 16-bit counter wraps around to minus one.
- `call_two_routines_in_sequence`: Calls two routines one after the other and returns, with no other work.
- `call_subroutines_with_calculated_offset`: Sets two registers to fixed values and calls another routine, then calculates an offset by multiplying a word at offset 126 of the structure in a5 by 4416, adds this to a base pointer, and calls another routine with several registers initialized to specific values.
- `collect_active_record_positions`: Collects the positions of records whose flag is one, packing each as a pair of words.
- `find_first_marked_record_value`: Searches thirty-two records for the first one whose marker field equals two, then copies its stored value into two words of the calling record and returns.
- `scramble_and_checksum_code_bytes`: Packs bits from several record fields into a sequence of bytes and adds a checksum nibble derived from their sum.
- `wait_for_raster_lines`: Waits until the high byte of the video beam's vertical position changes the given number of times, which counts that many scanlines of raster time.
- `latch_fire_button_state`: Updates a latch byte from the fire-button input bit: it clears the latch when that bit is low, and sets it to all ones when the latch was empty and the bit is high.
- `blink_text_cursor_character`: Reads a character from a table at a stored offset.
- `read_file_or_report_error`: Calls DOS library routines to open and read a named file, and writes an error message with the file name through the output routines when the read fails.
- `copy_counted_byte_run`: Copies a counted run of bytes one at a time from the source pointer to the destination pointer.
- `run_code_entry_with_checksum`: Runs a nine-character text entry loop with dash fillers, handling delete, backspace and cursor keys.
- `configure_window_and_draw_calls`: Sets a window width of eighty and a height of two hundred eight, stores a pointer to the global buffer and marks a flag byte, then calls sixteen routines.
- `set_panel_marker_character`: Writes the character one into a global text slot, clears a flag byte in the record, and calls two routines.
- `select_panel_two`: Writes the character for two into a panel selection byte, sets a flag in the structure, and calls two other routines.
- `advance_four_bit_frame_timers`: Loops over seven eight-byte records.
- `step_animation_records_with_delay`: Advances a four-bit frame counter on one record, reloading its delay on wrap, then walks the following records and decrements each nonzero delay until the count held in a register runs out.
- `initialize_string_input_buffer`: Sets up a global buffer with a default sequence of dash characters and initializes a checksum-related string entry routine.
- `initialize_text_box_record`: Sets two window size fields and a buffer pointer, and a limit of two hundred.
- `pass_through_routine_result`: Calls one routine and returns its result pair unchanged.
- `copy_column_strips_to_output`: Copies a sixteen-word column from the global area into output rows spaced eighty words apart, repeating over four word columns for each of eighty row groups.
- `draw_text_glyphs_into_planes`: Renders a terminator-ended list of text strings into a multi-plane output.
- `render_glyph_bitplanes`: Iterates through a string of glyphs and writes their bitplane patterns into a destination buffer.
- `update_bitmap_bits_from_records`: Zeroes a table of nineteen fixed records, then for each active record clears one bit in a first bitmap and sets it in a second bitmap, with the bit position taken from the record's coordinates.
- `build_pointer_list_from_widths`: Builds a sixteen-entry pointer list from a width table, advancing each pointer by the entry's width or repeating the previous pointer for empty entries.
- `invoke_basic_fx_handler`: Calls one routine and then calls through a stored function pointer, the same pointer used by the neighbouring effects routine.
- `invoke_full_fx_handler`: Calls one routine and then calls through a stored function pointer, the same pointer used by the neighbouring effects routine.
- `toggle_state_byte_and_call`: When a flag at offset 14 of the structure in a5 is set, toggles one of two state bytes depending on whether a stored value lies past a threshold, then calls a routine through a stored pointer before returning.
- `decode_backward_bitstream_runs`: Decodes a compressed stream read backward from its end, using a bit buffer with a sentinel bit to choose between literal bytes and back-reference runs.
- `consume_bits_from_stream`: Shifts a bit buffer right by a counted number of bits and refills it from the preceding stream word, setting a sentinel bit, when the buffer empties.
- `unpack_iff_body_four_planes`: Finds the BODY chunk identifier in memory, then unpacks its byte-run data into four planes of eighty bytes per row.
- `or_three_bitplanes_together`: Combines three source bitplanes into one destination by bitwise OR, one long at a time, across a fixed number of longs.
- `unpack_iff_body_five_planes`: Finds the BODY chunk identifier in memory and unpacks its byte-run data into five planes of forty bytes per row, using the same run rules as its four-plane neighbour.
- `unpack_iff_body_data`: Searches for a specific four-byte identifier in a memory stream, then unpacks byte-run encoded data into a destination buffer using a pointer table.
- `poll_video_position_with_timeout`: Polls a video position value for up to a fixed number of passes, setting a flag when it never passes a threshold.
- `run_shutdown_sequence`: Calls a long sequence of other routines, then invokes two routines through pointers stored in a table, and finishes with more routine calls.
- `unpack_leveldata_bitstream`: Decodes a compressed stream read backward from its end into the output, copying literal and back-reference runs and accumulating a checksum with exclusive-or.
- `step_records_against_terrain_bits`: Advances each active record's horizontal position in steps and tests the terrain bitplane bits at the new position.
- `update_record_state`: The routine is empty and performs no operations.
- `walk_records_with_countdown`: Decrements a countdown on the current record and, when it expires, initialises the record's fields from a flag mask.
- `reset_record_motion_fields`: Sets a flag word from the input value with a fixed bit pattern, sets two signed offset fields to fixed negative values, and clears two counter fields.
- `mask_word_across_four_planes`: ANDs one destination word with a mask and applies the same mask to three words at fixed plane offsets, clearing the bits outside the mask in all four bitplanes.
- `draw_three_by_three_block`: Computes a destination from the record's packed coordinates and copies a three-row block of three bytes each from the record's stored pixel fields, using a fixed row stride.
- `apply_terrain_tile_behaviour`: Looks up a behaviour byte for the record's position in a tile map and stores it in the record.
- `initialize_scroll_bounds_and_sizes`: Stores a global value in a scroll field, sets two offsets to minus two and two size fields to forty, clears two counters, sets a limit of three hundred thirty-six, then calls a routine.
- `tally_and_project_visible_records`: Tallies active records into two counters by the sign of their vertical field.
- `mark_plane_three_then_scan`: Clears the selected bit in three bitplanes and sets it in the third, then walks the record list, tallying records by sign and handling those inside the clipping range.
- `mark_plane_two_then_scan`: Clears the selected bit in three bitplanes and sets it in the second, then walks the record list, tallying records by sign and handling those inside the clipping range.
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
- `frag_bra_14`: Short code fragment that jumps to another point in the code.
- `frag_bra_15`: Short code fragment that jumps to another point in the code.
- `frag_bra_16`: Short code fragment that jumps to another point in the code.
- `update_lemming_visibility_and_bounds`: Updates bitmasks in a global buffer based on a register value and iterates through a list of active records to increment counters or perform indirect calls if certain position or type criteria are met.
- `set_status_bits_one_zero_zero`: Sets bit 0 of a byte at offset 8448 from a pointer in a3, sets bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `update_entity_vertical_positions`: Iterates through a list of active records to update or validate vertical or horizontal position offsets and increments counters based on the sign of a vertical field.
- `set_planes_one_and_three`: Sets the selected bit in the first and third bitplanes and clears it in the second and fourth, then walks the record list, tallying records by sign and handling those inside the clipping range.
- `set_status_bits_zero_one_one`: Clears bit 0 of a byte at offset 8448 from a3, sets bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_one_one_one`: Sets bit 0 of a byte at offset 8448 from a3, sets bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_zero_zero_one`: Clears bit 0 of a byte at offset 8448 from a3, clears bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_one_zero_one`: Sets bit 0 of a byte at offset 8448 from a3, clears bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_zero_one_zero`: Clears bit 0 of a byte at offset 8448 from a3, sets bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_one_one_zero`: Sets bit 0 of a byte at offset 8448 from a3, sets bit 0 of a byte at offset 10496 from a3, clears bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_zero_zero_one_2`: Clears bit 0 of a byte at offset 8448 from a3, clears bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_one_zero_one_2`: Sets bit 0 of a byte at offset 8448 from a3, clears bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_zero_one_one_2`: Clears bit 0 of a byte at offset 8448 from a3, sets bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, sets bit 0 of a byte at offset 10496 from a3, and loops using d0 before branching to another routine.
- `set_status_bits_loop`: Sets bit 0 of a byte at the address in a3, increments a3 by 8192, and repeats this process four times in a loop.
- `setup_blit_for_record`: For a record whose type is not one of three excluded types, clamps its coordinates, computes a destination address and a control word, and writes the blitter parameters into the custom chip block.
- `blit_four_planes_with_wait`: Computes a source offset and bit shift from a value, then starts a blit of four planes with the same size word.
- `draw_character_glyphs_to_screen`: Clears a flag and sets a couple of control words in a structure pointed to by a6, then walks a null-terminated string in a0 and copies the 48-word glyph for each non-space character from a font table into a screen buffer, advancing the destination by 3200 words after every 16 glyphs.
- `process_twenty_five_entries`: Calls one routine for each of twenty-five consecutive table entries, advancing the source by one word and the destination by eight bytes per entry.
- `pack_mask_bits_per_row`: Advances a twenty-five-step counter, then builds one output byte for each of twenty rows by setting a bit for each of eight source bytes whose masked bits are nonzero.
- `pack_source_bits_per_row`: Loops over twenty rows, reading eight source bytes per iteration and OR-ing bit 3 of each into the corresponding bit of one output byte, then storing that byte and advancing both pointers.
- `clear_four_parallel_word_tables`: Clears four parallel word tables in one loop, with three of them at fixed offsets from the second base, for four hundred eight entries.
- `convert_bitplane_words_to_pixels`: Reads each 32-bit word from a source table and expands its bit planes into byte values by weighting selected bit positions, then writes four results into destination rows at fixed offsets.
- `run_blitter_size_passes`: Sets blitter fields to fixed values, then writes the same size word four times, waiting for the busy flag to clear between passes.
- `or_edge_mask_into_planes`: Computes an offset from a record's position and ORs an edge mask into the word at that offset in two or more planes.
- `or_low_mask_into_planes`: ORs a low-byte edge mask into two bitplane words at a register offset.
- `or_high_mask_pair`: ORs a high-byte mask into two bitplane words at a register offset.
- `or_low_mask_plane_pair`: ORs the low-byte edge mask into two fixed bitplane words at a register offset.
- `or_low_mask_mixed_planes`: ORs the low-byte edge mask into a global block word and a second bitplane word at a register offset.
- `or_high_mask_plane_pair`: ORs a high-byte mask into two fixed bitplane words at a register offset.
- `clear_plane_edge_bits_rows`: Loops 159 times, clearing and setting edge bits in the first and last words of four bitplanes each iteration.
- `advance_scroll_and_blit_strip`: Advances a scroll position by four units up to a limit, computes a source pointer and shift from it, then blits a strip of the global buffer and waits for the blitter.
- `advance_frame_index_call_routines`: Increments a 16-bit counter at offset 110 of the structure in a5 by one, wrapping it at 32, then scales the half of that value by 384 to compute a table offset.
- `store_row_geometry_fields`: Stores the first argument in two fields, clears a third, and stores the second argument in a fourth, then computes a row-byte count as the first argument divided by eight and a product of that count with the second argument, storing both in further fields.
- `store_pair_of_globals`: Stores the two 16-bit inputs into two global words.
- `setup_clipped_blit_path`: Computes a row offset and width for an image, then chooses one of several blit paths from flag bits in a register.
- `count_tiles_in_clip_range`: Counts how many sixteen-pixel columns a horizontal span covers within the clip bounds stored in the record and stores the count.
- `call_six_routines_passthrough`: Calls six routines in sequence and returns its input register pair unchanged.
- `store_channel_sample_pointers`: Looks up a channel's table index from its number, stores half of two length fields from the source record, and stores a sample pointer offset by a fixed header size for that channel.
- `jump_to_call_routine_per_string_byte`: Jump stub: passes control straight on to call_routine_per_string_byte.
- `jump_to_store_three_bytes_and_pointers`: Jump stub: passes control straight on to store_three_bytes_and_pointers.
- `jump_to_traverse_linked_list`: Jump stub: passes control straight on to traverse_linked_list.
- `jump_to_call_three_routines_passthroug`: Jump stub: passes control straight on to call_three_routines_passthrough.
- `jump_to_execute_two_subroutines`: Jump stub: passes control straight on to execute_two_subroutines.
- `jump_to_copy_slot_bytes_to_outputs`: Jump stub: passes control straight on to copy_slot_bytes_to_outputs.
- `jump_to_call_five_routines_return`: Jump stub: passes control straight on to call_five_routines_return.
- `start_audio_channels_from_mask`: For each of four channel bits in the input, sets or clears the matching bit in a shadow byte.
- `call_four_routines`: Calls four routines in sequence and returns.
- `frag_bra_17`: Short code fragment that jumps to another point in the code.
- `frag_bra_18`: Short code fragment that jumps to another point in the code.
- `frag_bra_19`: Short code fragment that jumps to another point in the code.
- `frag_bra_20`: Short code fragment that jumps to another point in the code.
- `frag_bra_21`: Short code fragment that jumps to another point in the code.
- `call_routines_when_flag_clear`: Calls three routines, then four more only when a global word is zero.
- `set_global_status_then_return`: Calls one routine, sets a global status byte to one and then to fifteen, and returns the input register unchanged.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `spin_writing_colour_register`: Repeatedly writes a fixed colour value to the colour zero register of the custom chip block, looping forever.
- `verify_words_sum_or_nop`: Adds four stored words and compares the total with a fixed value.
- `start_cia_timer_with_interrupt`: For one of two input codes, sets two pointer fields and programs a CIA timer by writing the interrupt control bits and starting the timer at its maximum count, otherwise it returns.
- `reset_channel_state_block`: Stores a longword from a register into a field of the structure in a5, clears a block of state bytes between two offsets of that structure, then sets four counter words at offsets 94, 180, 212 and 244 to sixty-three.
- `call_three_routines_passthrough`: Calls three routines in sequence and returns its input register unchanged.
- `store_halved_bounds_per_index`: Saves the data and address registers, selects a record from a table using an index in d0, then for two different source regions calls a byte-comparison routine and stores half of two fetched words plus two computed buffer pointers into the record before restoring the registers and returning.
- `search_for_four_byte_pattern`: Scans memory forward from the current pointer up to an end pointer, looking for the four bytes in the input register, and returns at the first match or at the end.
- `execute_nop_instructions`: performs a sequence of no-operation instructions without modifying any registers or memory.
- `call_routine_per_string_byte`: Calls one routine for each byte of a zero-terminated string, then returns the input register unchanged.
- `return_stack_argument`: Returns the value passed on the stack without any other work.
- `store_three_bytes_and_pointers`: Multiplies an index by two to look up a slot in a table, stores three bytes from an input pointer into three fields of that slot, then writes a pointer located nine bytes before that input into four fixed-offset fields.
- `traverse_linked_list`: Iterates through a linked list of pointers, calling another routine for each node, until a null pointer is encountered.
- `return_stack_value`: Returns a value previously stored on the stack.
- `execute_two_subroutines`: Executes two other subroutines in sequence.
- `call_four_routines_2`: Doubles an index register and uses it to fetch a slot address from a table, then calls another routine four times on the slot fields at offsets 0, 14, 28 and 42, and finally restores the registers and returns.
- `reset_record_head_fields`: Copies a word from a fixed slot into the first record word, sets one byte to all ones, and clears two more bytes in the record.
- `copy_slot_bytes_to_outputs`: Looks up a slot by a doubled index, saves its byte at offset 58 into a register, calls another routine four times on the slot fields at offsets 0, 14, 28 and 42, and unless that saved byte is 255 it copies bytes at offsets 57 and 56 into two output locations.
- `reset_fields_and_rotate_byte`: When bit zero of the input byte is set, stores a pointer and clears a word and a byte in the record.
- `call_five_routines_return`: Calls five routines in order and returns the value that was in the data register on entry.
- `store_bytes_into_record`: When bit zero of a register is set, writes the second and third bytes of a data register into fixed record fields, adds the top byte to another field unless a flag is set, and clears a further field.
- `start_audio_channels_from_mask_2`: Uses the input mask to set or clear shadow bits for four audio channels.
- `call_four_routines_then_return`: Calls four routines in sequence and returns.
- `set_record_sample_state`: When bit zero of the second input is set, sets a record flag byte to one, stores the low input byte in two record bytes, and sets a fourth byte to all ones.
- `get_and_clear_byte`: Calculates an offset using a value from a table, reads a byte from that location, sets the sign flag based on that byte, and then clears the byte at that same location.
- `read_table_byte`: Decrements d0, masks it to 8 bits, and reads a byte from a table at an offset determined by the new d0 value.
- `set_table_byte`: Decrements d0, masks it to 8 bits, and stores a byte containing only the high bit set into a table at an offset determined by the new d0 value.
- `check_table_sign`: Decrements d0, masks it to 8 bits, and sets the sign flag based on the byte at the resulting offset in a table.
- `clear_table_words`: Loops four times, clearing a 32-bit word at each increment of a pointer starting at the address in a4.
- `execute_conditional_routine_calls`: Executes a sequence of routine calls if a global variable is zero, otherwise returns a concatenated register value.
- `cycle_countdown_from_five`: Steps a field down by one on each call, wrapping from zero back to five.
- `invoke_routine_four_times`: Loads four destination addresses from offsets of a5 and calls another routine on each one, loading the values 0, 3, 6, and 9 into d0 before each call.
- `copy_table_bytes_into_record`: When a record flag is clear, copies three bytes from a table at the input offset into record fields.
- `decrement_counter_and_advance_pointer`: Decrements a byte-sized counter and, if the counter reaches zero, increments a table pointer by a fixed offset of twelve.
- `advance_table_pointer_every_count`: Counts a byte down, and when it reaches zero advances a stored table pointer by twelve.
- `perform_four_sequential_calls`: Calls four routines one after another and returns.
- `transfer_pending_record_to_dest`: When a pending word at offset 4 of the source record is set, it copies the record's longword and words into the destination, writes the data register to the DMA control register at offset 150, clears the pending word, sets a byte at offset 12 of a linked record to 255, and returns the low byte rotated left by one bit.
- `call_target_four_times`: Loads a base pointer from offset 270 of the structure in a5, then calls a routine four times on records at offsets 140, 172, 204 and 236 using source pointers from offsets 160, 176, 192 and 208 of the structure in a6, then returns.
- `step_value_with_delay_counter`: Calls another routine, then if a byte at offset 29 is nonzero, it decrements a byte at offset 30 and, upon reaching zero, copies the byte from offset 29 into offset 30.
- `emit_record_pointer_or_default`: When a record flag is clear, stores the record's pointer and count into an output slot if the count is nonzero.
- `load_four_dma_blocks`: Calls another routine four times, each time passing a different offset from a5 as the pointer in a2.
- `load_next_table_entry`: When a counter byte at offset 24 of the record is nonzero, it writes the data register to the DMA control register at offset 150, looks up the next table entry from two index bytes, copies its longword and words into the record, clears the counter, and returns the low byte rotated left by one bit.
- `dispatch_indexed_four_times`: Loads a base pointer from a global table, then for four pairs of records in two structures it loads the destination and source offsets and calls a routine that reads a byte index, clears that index field, and jumps into a table using the retrieved value, repeating this four times before returning.
- `dispatch_routine_from_table_byte`: Reads a selector byte from the record, clears it, and calls the routine chosen by that byte from a table.
- `configure_audio_dma`: Sets or clears shadow bits for audio channels and modifies DMA or interrupt controller registers.
- `frag_nop_bra`: Short code fragment that pauses for one no-operation step, then jumps to another point in the code.
- `frag_bra_22`: Short code fragment that jumps to another point in the code.
- `frag_bra_23`: Short code fragment that jumps to another point in the code.
- `frag_bra_24`: Short code fragment that jumps to another point in the code.
- `frag_bra_25`: Short code fragment that jumps to another point in the code.
- `frag_bra_26`: Short code fragment that jumps to another point in the code.
- `frag_bra_27`: Short code fragment that jumps to another point in the code.
- `frag_bra_28`: Short code fragment that jumps to another point in the code.
- `frag_bra_29`: Short code fragment that jumps to another point in the code.
- `frag_bra_30`: Short code fragment that jumps to another point in the code.
- `frag_bra_31`: Short code fragment that jumps to another point in the code.
- `frag_bra_32`: Short code fragment that jumps to another point in the code.
- `frag_bra_33`: Short code fragment that jumps to another point in the code.
- `frag_bra_34`: Short code fragment that jumps to another point in the code.
- `frag_bra_35`: Short code fragment that jumps to another point in the code.
- `frag_bra_36`: Short code fragment that jumps to another point in the code.
- `frag_bra_37`: Short code fragment that jumps to another point in the code.
- `frag_bra_38`: Short code fragment that jumps to another point in the code.
- `frag_bra_39`: Short code fragment that jumps to another point in the code.
- `frag_bra_40`: Short code fragment that jumps to another point in the code.
- `frag_bra_41`: Short code fragment that jumps to another point in the code.
- `frag_bra_42`: Short code fragment that jumps to another point in the code.
- `frag_bra_43`: Short code fragment that jumps to another point in the code.
- `frag_bra_44`: Short code fragment that jumps to another point in the code.
- `frag_bra_45`: Short code fragment that jumps to another point in the code.
- `frag_bset_rts`: Short code fragment that sets bit 1 of a fixed memory address, then returns.
- `frag_bclr_rts`: Short code fragment that clears bit 1 of a fixed memory address, then returns.
- `update_offset_values`: Checks a byte at offset 31 of a structure in a1; if it is zero, it subtracts 3 from d0 and stores the resulting word into offsets 8 of both the structure in a1 and another structure in a3.
- `frag_subi_move_rts`: Short code fragment that subtracts 166 from d0, then copies 0 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_move_rts_2`: Short code fragment that subtracts 176 from d0, then copies 1 to the memory at an offset from a1, then copies d0 to the memory at an offset from a1 (2 times in a row), then returns.
- `frag_subi_andi_lea_st_rts`: Short code fragment that subtracts 187 from d0, then masks d0 with 255, then loads the address of the memory at an offset from a5 into a1, then sets an indexed entry from a1 to all ones, then returns.
- `frag_st_rts`: Short code fragment that sets the memory at an offset from a1 to all ones, then returns.
- `frag_sf_rts`: Short code fragment that clears the memory at an offset from a1, then returns.
- `frag_lea_move_clr_dbra_rts`: Short code fragment that loads the address of the memory at an offset from a5 into a1, then copies 4 to d0, then clears the memory at a1 (advancing a1), then loops back while counting down d0, then returns.
- `process_conditional_update`: Compares a byte at offset 12 of the structure in a2 to 255; if it is not 255, it branches to another routine, otherwise it copies a longword from offset 0 to offset 4 of the structure and stores a modified d0 byte at offset 12.
- `frag_tst_bne_move_rts`: Short code fragment that tests the memory at an offset from a2, then branches if the last result was not zero, then copies 255 to the memory at an offset from a2, then returns.
- `frag_subq_move_rts`: Short code fragment that subtracts 1 from the memory at an offset from a2, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_subi_rts_move`: Short code fragment that subtracts 12 from the memory at an offset from a2, then returns, then copies the memory at an offset from a2 to the memory at an offset from a2, then returns.
- `frag_move_rts`: Short code fragment that copies 32769 to the memory at an offset from a6, then returns.
- `frag_move_rts_2`: Short code fragment that copies 32770 to the memory at an offset from a6, then returns.
- `frag_move_rts_3`: Short code fragment that copies 32772 to the memory at an offset from a6, then returns.
- `frag_move_rts_4`: Short code fragment that copies 32784 to the memory at an offset from a6, then returns.
- `frag_move_rts_5`: Short code fragment that copies 32800 to the memory at an offset from a6, then returns.
- `frag_move_rts_6`: Short code fragment that copies 32832 to the memory at an offset from a6, then returns.
- `clear_table_byte_by_index`: Adds 27 to the low byte of d0, masks the result to 8 bits, and sets the byte at that index within the table at offset 282 from a5 to zero, then returns.
- `frag_move_rts_7`: Short code fragment that copies 1 to the memory at an offset from a6, then returns.
- `frag_move_rts_8`: Short code fragment that copies 2 to the memory at an offset from a6, then returns.
- `frag_move_rts_9`: Short code fragment that copies 4 to the memory at an offset from a6, then returns.
- `frag_move_rts_10`: Short code fragment that copies 16 to the memory at an offset from a6, then returns.
- `frag_move_rts_11`: Short code fragment that copies 32 to the memory at an offset from a6, then returns.
- `frag_move_rts_12`: Short code fragment that copies 64 to the memory at an offset from a6, then returns.
- `update_status_flag`: Compares a1 with four different offsets of a structure in a5 and writes a specific word value to offset 240 of a6 depending on which match is found.
- `update_audio_configuration`: If a byte at offset 13 of a structure in a2 is zero, it subtracts 86 from d0 and stores the result at that offset; otherwise it calls another routine with d0 set to 15, writes 1 to a memory location, writes 15 to offset 240 of a pointer to hardware registers, and returns.
- `set_bit_fields`: Sets bits in a byte at an offset determined by d0 and a0, performs bitwise OR operations on several memory locations using values derived from d0 and a0.

### Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:PARADOX

- `initialize_custom_chip_state`: Clears two global blocks and records the status of the chip's interrupt, DMA and display control registers, then calls routines that set up the hardware.
- `build_display_copper_table`: Sets a block of shared control globals and writes a table of word pairs containing copper wait and move values for color and display registers, choosing between two layouts based on a flag.
- `call_helper_twice_then_return`: Calls a helper routine twice in sequence and then returns.
- `repack_low_word_nibbles`: Rearranges the nibbles of the low word and merges in bits from the high word, returning the result masked to twenty bits.
- `calculate_and_store_nibbles`: Performs multiple arithmetic operations involving masking, subtraction, and multiplication on nibbles and bytes from d0, d1, and d2, stores the results on the stack, and then returns.
- `advance_buffer_fill_state`: Steps a small state machine that fills a buffer.
- `return_without_action_entry`: The routine body contains only a return instruction despite a call to another routine.
- `store_pointer_and_offset_pair`: Writes the low and high words of the input longword into one pair of shared display pointer words, and writes the same longword plus 44 into a second pair.
- `start_copper2_wait_raster`: When a flag bit is set, it programs the copper control register and the second copper list address, starts the copper with a jump strobe, and sets a flag by comparing a stored byte with a fixed character.
- `spin_forever_when_flag_set`: Enters an infinite loop if a specific bit in a global variable is set, otherwise updates that variable and returns.
- `store_table_sum_deltas`: Adds two table values chosen by offset bytes in the record and stores the sum, then fills 255 entries of a word table with the difference between successive sums minus a constant, stepping by 24 or 40 bytes depending on a record flag.
- `xor_bit_pattern_into_bitplane`: Toggles one bit per row across eight bit positions in two bitplane screen locations for each of 44 rows, with addresses taken from table values and record offsets.
- `swap_and_store_screen_pointers`: Swaps two longword screen pointers held in the record, computes a third pointer by adding a record offset, and writes the low and high words of these pointers into shared display pointer globals, along with a pointer offset by 44.
- `configure_cia_timer_interrupt`: Stores a handler routine address and a pointer in the record and clears a counter field there.
- `write_interrupt_control_sequence`: Clears one flag bit and writes a fixed sequence of control words to the interrupt enable and DMA registers, setting the low four bits last.
- `scale_four_values_into_record`: Scales four byte values by the global multiplier and a shift of six, storing each result in a record word at a fixed step.
- `increment_global_byte`: Adds one to a global byte.
- `store_scaled_step_difference`: Multiplies a shared value by a constant and divides by the same value, then stores in the record the byte difference between two successive scaled counter values.
- `run_indexed_handler_countdown`: Returns zero when a global flag is clear.
- `write_cia_timer_control_words`: Writes two fixed values and a table-based value to the CIA control area, then writes an interrupt request bit to the custom chip block.
- `reset_audio_channel_registers`: Adjusts a shared value by minus 40, then writes eight table entries to the pointer and length registers of the four audio channels, and finally writes a constant to the interrupt request register.
- `process_routine_without_pseudocode`: The decompiler timed out, so no pseudo-code is available.
- `decrease_position_with_floor`: Subtracts an input delta from a position field in the record and raises the position to 113 when it falls below that value.
- `increment_and_store_value`: Adds a word from d1 to a word at offset 16 of a structure in a1, clamps that value to a maximum of 856, and stores the result at offset 6 of another structure.
- `adjust_position_and_delta`: Calls another routine, then compares a byte in d1 to zero; if nonzero, it writes d1 to an offset of a1, performs arithmetic using values at offsets 16, 18, and 10 of a1, and branches based on the result.
- `add_delta_reset_to_reference`: Adds an input delta to a position field in the record and, when a second input value is below that delta, replaces the position with a reference field from the record.
- `update_scaled_offset_and_accumulator`: Calculates a signed value by multiplying a byte from a table with a masked byte from a structure, scales it down, and adds it to a 16-bit value at offset 6 of a second structure.
- `calculate_offset_increment`: If a zero flag is not set, it stores a byte from d1 into a structure in a1, then calculates a value using a table lookup and multiplication to add a result to a byte at offset 29 of the structure in a1.
- `frag_move_lsr_beq_add_cmpi_bmi_bra`: Short code fragment that copies d1 to d0, then shifts d1 right by 4, then branches if the last result was zero, then adds d1 to the memory at an offset from a1, then compares the memory at an offset from a1 with 64, then branches if the last result was negative, then copies 64 to the memory at an offset from a1, then jumps to another point in the code.
- `decrement_byte_with_floor`: Subtracts a 4-bit masked value from a byte at offset 19 of a structure and, if the result is negative, sets that byte to zero.
- `frag_move_rts_13`: Short code fragment that copies d1 to the memory at an offset from a1, then returns.
- `set_index_scaled_clear_counter`: Stores the input word multiplied by four into an index field of the record and resets a counter field to zero.
- `frag_cmpi_bcs_move_bra`: Short code fragment that compares d1 with 32, then branches if the carry flag is set, then copies d1 to a fixed memory address, then jumps to another point in the code.
- `frag_move_bsr_rts`: Short code fragment that copies d1 to a fixed memory address, then calls store_scaled_step_difference, then returns.
- `advance_position_by_velocity_byte`: Copies a nonzero byte from one record field into another, then moves a 16-bit position by the scaled negative of that byte and a 32-bit value by the byte multiplied by 256.
- `execute_jump_table`: Shifts d1 right by 4, doubles the result, uses it to fetch a word from a table, and jumps to the address contained in that word.
- `frag_ori_add_andi_or_rts`: Short code fragment that merges 65356 into the memory at a0 (advancing a0), then merges 70 into d0, then merges an address into the memory at a2, then adds d1 to d1, then masks a fixed memory address with 253, then merges d1 into a fixed memory address, then returns.
- `frag_move_lsl_add_rts`: Short code fragment that copies d1 to d0, then shifts d0 left by 6, then shifts d1 left by 3, then adds d0 to d1, then copies d1 to the memory at an offset from a1, then returns.
- `frag_move_sub_cmp_bne_clr_rts`: Short code fragment that copies the memory at an offset from a0 to d0, then subtracts the memory at an offset from a0 from d0, then compares d1 with d0, then branches if the last result was not zero, then clears the memory at an offset from a1, then returns.
- `update_position_and_flags`: If a condition is met, copies a word value from offset 20 of a structure to offset 150 of another structure, performs a bitwise OR operation with a memory location, and stores data from another structure into a memory area.
- `compare_and_update`: Compares a byte value with the difference between two bytes in memory, and if they are equal, copies a word value from offset 20 of a structure to offset 150 of another structure, performs a bitwise OR operation with a memory location, and stores data from another structure into a memory area.

### Holiday Lemmings 1994 (1994)(DMA Design)[cr PDX].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `jump_vector_entry`: Jump-table entry: a single absolute jump that passes control straight on to a fixed address elsewhere in memory.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `frag_tst_move_rte`: Short code fragment that tests a fixed memory address (2 times in a row), then copies 16271 to a fixed memory address, then returns from the exception.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `restore_runtime_context_return_minus_one`: Sets d0 to minus one, removes four stack bytes, stores a runtime pointer, restores d2 through d7 and a2 through a6, then returns.
