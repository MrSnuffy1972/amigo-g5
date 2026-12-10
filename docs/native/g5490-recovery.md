# Game 5490 (Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip]): code recovery summary

Step 1 of the native-port process: every byte of the game recovered into named, explained, reassemblable source on Ryzen (/srv/fast/amigo/recovery/05490). Source, disassembly, data and assets stay on Ryzen; this page has numbers and names only.

## Proofs

| proof | result |
|---|---|
| Bytes classified (901280 top-level bytes in 15 containers) | pass, 100.000%, 0 unknown |
| Byte-identical reassembly with vasm | pass, 10 of 10 units identical (bytes and relocations), 4 raw-word lines |
| Functions named and described | pass, 490 of 490 named (0 author symbols), 490 of 490 described (202 by rule, 177 by the local model) |
| Executed addresses (reference run) in recovered, described code | pass, 10 of 10 (100.00%) |
| Recovered without load address (counted in proof 1, flagged) | 0 bytes, 0 functions |
| Independent decoder cross-check (Ghidra against capstone) | 7910 of 7911 instructions identical in start and length, 0 mismatches |

## Bytes by class (top level)

| class | bytes |
|---|---|
| code | 23364 |
| data | 712237 |
| padding | 2863 |
| unused | 162816 |

## Code units

| file | hunks | instructions | functions |
|---|---|---|---|
| RTDD | 1 | 888 | 53 |
| SetPatch | 3 | 2168 | 136 |
| lowlevel.library | 1 | 1080 | 63 |
| freeanim.library | 1 | 4 | 2 |
| nonvolatile.library | 1 | 997 | 68 |
| CrM.library | 1 | 2738 | 164 |
| Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:game | 21 | 8 | 1 |
| Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:bootblock | 1 | 18 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 9 | 1 |
| run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM) | 1 | 1 | 1 |

## Cases handled

- Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip]/Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:amtunenew.bin: CrunchMania Data (xfd)-packed, unpacked with ancient (89528 -> 113048 bytes)
- Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip]/Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:allfiles: CrM2: Crunch-Mania LZH-mode-packed, unpacked with ancient (219906 -> 649380 bytes)
- reference run ref ends at a 68000 address error (odd PC an address after an address): the harness halted there, nothing after it ran (68000 HALTED: address error at odd PC an address after an address, vector 3 an address is not a handler in RAM (the 68000 double-faults and halts); run ended at frame 0)
- runtime segment an address: 10 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- runtime segment an address: 2 executed PCs in code the game unpacked, copied or loaded at run time, carved from reference-run RAM and recovered
- self-modifying operands (static SMC idiom recogniser, 12 Nov 2026): 5 instruction(s) whose operand field other code writes or takes the address of, to be lifted to variables (work/smc.json): 3 immediate, 1 jump target, 1 immediate+displacement
- Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip]/Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:game: a hunk has very high entropy (packed payload); its depacker is recovered as code, the payload as data

## Cracktros (kept, not protection)

- none

## Copy protection found

- `handle_library_operation` (CrM.library): Processes library commands based on a word value in d0, managing control flow and calling other routines conditionally, with specific handling for values 1, 2, and 3. Kind: password check. Pass path: branch where bne.b an address is not taken (i.e., d2 == 0 after bsr.w an address).
- `frag_tst_beq_lea_bsr_bne_addq_bra` (CrM.library): Short code fragment that tests d2, then branches if the last result was zero, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then branches if the last result was not zero, then adds 4 to a7, then jumps to another point in the code. Kind: copy protection. Pass path: branch where uVar2 == 0 (i.e., unaff_D2 == 0), leading to u5__sub_09AC() and u5__sub_08EC(), then param_1 = 2.
- `handle_password_validation` (CrM.library): Handles password validation by checking counter values, performing conditional branches based on comparison results, and managing string references for user interface messages. Kind: password check. Pass path: The routine returns with in_stack_00000000 set to 5, indicating a successful password validation and allowing execution to continue..
- `validate_and_compare_strings` (CrM.library): Performs bit testing operations, manages stack pointers for function calls, compares byte values from different memory locations, and handles conditional branching based on comparison results. Kind: password validation. Pass path: the routine proceeds to validate and compare strings, and if they match, it continues execution (likely loading data or proceeding with boot process).

## Functions


### RTDD

- `verify_library_installation`: Checks for the presence of a required library by attempting to open it and validating its version or signature.
- `find_null_terminated_string`: Iterates through a memory buffer to find a null terminator and then calls a function pointer stored in a global variable.
- `parse_data_structure`: Compares values from a pointer-based structure against specific constants and copies data to a destination if certain conditions are met.
- `update_structure_from_stack`: Checks if a structure matches specific criteria and, if so, replaces its contents with values from the stack.
- `frag_bra`: Short code fragment that jumps to another point in the code.
- `frag_movem_subq_bra`: Short code fragment that saves registers on the stack, then subtracts 8 from a7, then subtracts 6 from a7, then jumps to another point in the code.
- `initialize_memory_block`: Initializes a memory block by validating conditions based on bit tests and comparisons, then allocates memory and copies data from a source buffer to the allocated block.
- `copy_memory_blocks`: Performs two sequential memory copy operations using incrementing pointers and specific counts.
- `allocate_and_copy_memory`: Allocates memory using a system call, copies data between memory locations, updates pointers and counters, and manages memory allocation status flags during the process.
- `function_epilogue`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `undecodable_bytes`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_2`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `validate_identifier`: Validates an identifier by performing bit clearing operations on a value, comparing it against multiple constants, and returning a boolean result.
- `return_constant_one`: Returns the constant value one.
- `frag_subq_move_nop_jsr_tst_bne_addq_rts`: Short code fragment that subtracts 8 from a7, then copies d2 to the memory at an offset from a7, then pauses for one no-operation step, then calls another routine, then tests d0, then branches if the last result was not zero, then adds 8 to a7, then returns.
- `frag_subq_move_nop_jsr_tst_bne_addq_rts_2`: Short code fragment that subtracts 8 from a7, then copies d2 to the memory at an offset from a7, then pauses for one no-operation step, then calls another routine, then tests d0, then branches if the last result was not zero, then adds 8 to a7, then returns.
- `compare_and_convert_string`: Compares bytes from two memory locations and clears a flag when they match, then converts a string of digits to a longword value using base-16 arithmetic.
- `process_and_store_value`: Performs arithmetic on a byte, stores the result in a longword at an offset, and restores registers before returning.
- `frag_move_bset_rts`: Short code fragment that copies the memory at a0 (advancing a0) to d5, then sets bit 5 of d5, then returns.
- `validate_and_setup_structure`: Allocates memory through a library call, validates data against specific patterns, and sets up structure fields with calculated values before returning a status code.
- `update_structure_fields_and_call`: Stores d0 at the address pointed to by a5, updates fields at offsets 4 and 16 of that structure using d5 and a value from the stack, and then calls another routine.
- `free_structure_and_call_function`: Calls a routine to check a condition, and if met, copies a longword, calculates a size from two fields in a structure, calls a routine to free memory, calls another routine to free the structure itself, and finally calls a function pointer.
- `frag_lea_tst_beq_movea_cmp_bne_moveq_rt`: Short code fragment that loads the address of a location in the code into a2, then tests the memory at a2, then branches if the last result was zero, then copies a2 to a0, then copies the memory at a2 to a2, then compares d1 with the memory at an offset from a2, then branches if the last result was not zero, then loads 1 into d0, then returns.
- `return_constant`: Returns the constant an address in d0 to the caller without any other effect.
- `clamp_and_accumulate_value`: Loads a longword value from a structure, performs conditional arithmetic based on input parameters, clamps the result between zero and maximum bounds, then stores it back.
- `frag_move_bra`: Short code fragment that copies d2 to the memory at an offset from a2, then jumps to another point in the code.
- `clamp_value_between_bounds`: Adds a value from d2 to a longword at offset 12 of a structure in a2, then clamps the result between zero and a maximum value stored at offset 16 of that structure.
- `undecodable_bytes_3`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `undecodable_bytes_4`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `process_memory_operations`: Processes memory operations by saving registers, performing bit tests on address values, and executing function calls.
- `process_data_loop`: Processes data in a loop by decrementing counters, saving registers, calling a routine, and performing byte operations on memory locations.
- `frag_movem_move_lsr_eor_subq_bne`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then shifts d2 right by 2, then exclusive-ors d0 into the memory at a2 (advancing a2), then subtracts 1 from d2, then branches if the last result was not zero, then restores saved registers from the stack.
- `bit_shift_and_copy_bytes`: Shifts bits in a longword value based on a word offset, performs byte copying operations with loop control, and handles conditional branch logic for data manipulation.
- `frag_moveq_bsr_bcs_add_bra`: Short code fragment that loads 14 into d4, then loads 5 into d1, then calls another routine, then branches if the carry flag is set, then loads 14 into d1, then calls another routine, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 1 into d1, then loads 1 into d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_2`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 2 into d1, then loads 3 into d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_3`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 4 into d1, then loads 7 into d4, then jumps to another point in the code.
- `calculate_and_validate_sum`: Performs arithmetic operations on a word value, compares it against a threshold, and executes conditional branches based on the comparison results to determine further processing steps.
- `frag_bsr_bcs_moveq_bra_4`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 5 into d1, then loads 0 into d2, then jumps to another point in the code.
- `frag_moveq_move_bsr_add_lea_dbra_bra`: Short code fragment that loads 14 into d1, then copies 544 to d2, then calls another routine, then adds d2 to d0, then loads the address of an indexed entry from a1 into a3, then copies the memory just below a3 (moving a3 down) to the memory just below a1 (moving a1 down), then loops back while counting down d4, then jumps to another point in the code.
- `frag_subq_bne_moveq_move_lsr_swap_rts`: Short code fragment that subtracts 1 from d7, then branches if the last result was not zero, then loads 16 into d7, then copies d6 to d0, then shifts d6 right by 1, then swaps the halves of d6, then copies the memory just below a2 (moving a2 down) to d6, then swaps the halves of d6, then shifts d0 right by 1, then returns.
- `tiny_lsr_rts`: Small routine of 2 instructions that shifts d6 right by 1, then returns.
- `lookup_table_masked_value`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `empty_stub`: Empty routine: returns to the caller immediately without doing anything.
- `frag_movem_move_lsr_eor_subq_bne_2`: Short code fragment that saves registers on the stack, then copies a location in the code to d0, then shifts d2 right by 2, then exclusive-ors d0 into the memory at a2 (advancing a2), then subtracts 1 from d2, then branches if the last result was not zero, then restores saved registers from the stack.
- `initialize_and_process_tables_2`: Initializes table entries to zero, processes bit operations, and manages data movement between multiple arrays using indexed addressing modes.
- `search_bitstream_for_value`: Iterates through a bitstream by unpacking bits from a longword into a 16-bit value and comparing it against a sequence of 16-bit words in a buffer.
- `frag_moveq_move_jmp`: Short code fragment that loads 255 into d0, then copies a location in the code to d0, then loads 0 into d1, then jumps to another point in the code.
- `initialize_and_process_tables`: Clears table entries, fills tables with accumulated values from source arrays, processes bit operations, and manages data movement between memory locations using loop counters.
- `lookup_table_masked_value_2`: The routine reads a 16-bit value from a table using an index derived from the input word, and returns that value masked with an input mask.
- `fill_two_tables`: The routine calls another routine to obtain a count, then fills a short table with that many values returned by the same routine, accumulating the values.
- `fill_accumulated_code_tables`: Sets the first table entry to zero, then runs fifteen steps that accumulate counts from a source array into running sums, writing those sums into two tables at each index to prepare offsets for the symbol decoder.
- `empty_stub_2`: Empty routine: returns to the caller immediately without doing anything.

### SetPatch

- `verify_kickstart_and_patch_dos`: Checks the Kickstart version and, if it is lower than version 2.0, displays an error message.
- `frag_lea_jsr_tst_bne_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was not zero, then returns.
- `frag_btst_bne_moveq_rts`: Short code fragment that tests bit 3 of the memory at an offset from a6, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `allocate_copy_stub_and_install`: Allocates a memory block and copies a 51-word code stub into it, then calls several library routines to install the stub.
- `probe_memory_size_and_mask`: Checks a low-memory byte and, if it is not a fixed value, probes memory downward from a fixed high address to find where the self-addressing test stops matching.
- `frag_moveq_and_rts`: Short code fragment that loads 8 into d0, then masks d0 with the memory at an offset from a6, then returns.
- `free_patch_slots_clear_fields`: Clears a pointer field at offset 372 in a record and frees it through the library routine at offset minus 210 if it was set.
- `frag_cmpi_beq_movea_jmp`: Short code fragment that compares the memory at an offset from a1 with 28, then branches if the last result was zero, then compares the memory at an offset from a1 with 11, then branches if the last result was zero, then copies a location in the code to a0, then jumps to the address in a0.
- `update_and_reply_message`: Updates structure fields with values from another structure, clears specific flags and memory locations, then calls a library function to reply to a message before returning.
- `frag_tst_bne_bra`: Short code fragment that tests the memory at an offset from a1, then branches if the last result was not zero, then jumps to another point in the code.
- `allocate_and_setup`: Allocates memory through a library call, validates data integrity, sets up structure fields with calculated values, and returns a status code after processing.
- `frag_move_jsr_rts`: Short code fragment that copies d7 to the stack, then calls another routine, then copies the top of the stack to d7, then returns.
- `frag_cmpi_beq`: Short code fragment that compares the memory at an offset from a0 with 32860, then branches if the last result was zero.
- `undecodable_bytes_5`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `forward_record_fields_as_arguments`: Reads ten 32-bit fields from the record in the input address register, masks the upper word of the second field, and passes all ten values as arguments to one unnamed routine.
- `call_two_cia_routines`: Calls two other routines in turn and returns zero.
- `relink_flagged_list_entry`: Looks up an entry through a library routine at offset minus 276 and, if its top flag bit is set, unlinks it, clears the flag and relinks it between two library calls that disable and enable the system.
- `frag_cmpi_beq_2`: Short code fragment that compares the memory at an offset from a1 with 5, then branches if the last result was zero.
- `undecodable_bytes_6`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
- `call_jump_vector_stub`: Calls the routine reached through a jump-table entry, which passes control on to a fixed address, and returns with no result.
- `frag_link_movem_move_moveq_bra`: Short code fragment that creates a stack frame in a5, then saves registers on the stack, then copies d0 to d7, then copies several registers to or from memory, then loads 0 into d6, then jumps to another point in the code.
- `compare_and_calculate_difference`: Compares bytes from two memory locations in a loop, returns early when differences are found, otherwise calculates the difference between extended word values and returns it.
- `frag_addq_cmp_blt_moveq_movem_unlk_rts`: Short code fragment that adds 1 to d6, then compares d6 with d7, then branches if the comparison was less, then loads 0 into d0, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `frag_movem_movea_moveq_bra`: Short code fragment that saves registers on the stack, then copies a0 to a3, then loads 0 into d7, then jumps to another point in the code.
- `frag_addq_tst_bne_move_movem_rts`: Short code fragment that adds 1 to d7, then tests an indexed entry from a3, then branches if the last result was not zero, then copies d7 to d0, then restores saved registers from the stack, then returns.
- `probe_scsi_device_inquiry`: Opens the library resources and sends a six-byte SCSI command with opcode 18 (inquiry) through scsi.device, using a 256-byte reply buffer.
- `validate_and_mask_value`: Loads values from structure fields, performs conditional checks on flags and memory locations, applies bit masking operations, and returns either a calculated value or specific constants based on conditions.
- `frag_move_andi_beq_bra`: Short code fragment that copies d0 to d1, then masks d1 with 4096, then branches if the last result was zero, then copies the memory at an offset from a0 to d1, then masks d1 with 1024, then branches if the last result was zero, then copies 35908 to d1, then jumps to another point in the code.
- `frag_move_bra_2`: Short code fragment that copies 35844 to d1, then jumps to another point in the code.
- `frag_move_andi_beq_and_movem_rts`: Short code fragment that copies the memory at an offset from a0 to d1, then masks d1 with 32, then branches if the last result was zero, then copies an address to d1, then masks d0 with d1, then restores saved registers from the stack, then returns.
- `frag_move_andi_beq_movea_cmpi_jmp`: Short code fragment that copies the memory at an offset from a0 to d0, then masks d0 with 2048, then branches if the last result was zero, then copies the memory at an offset from a0 to a1, then copies the memory at an offset from a1 to a1, then compares the memory at an offset from a1 with 8, then branches if the last result was zero, then jumps to another point in the code.
- `rotate_record_words_around_call`: Moves eight 32-bit words inside a record by one pair of words, calls a routine through a global pointer, moves the words back the other way, and then calls a library routine.
- `process_collision_data_3`: Loads values from structure fields, performs conditional checks on flags and memory locations, and updates multiple structure fields based on calculated values.
- `process_collision_data_2`: Processes collision detection data by loading values from structure fields, performing conditional checks on flags and memory locations, and updating pointers based on comparison results.
- `frag_move_and_bne_cmpi_beq_addq_bra`: Short code fragment that copies the memory at a0 to d0, then masks d0 with d1, then branches if the last result was not zero, then copies the memory at an offset from a0 to d2, then masks d2 with d3, then compares d2 with 224, then branches if the last result was zero, then adds 6 to a0, then jumps to another point in the code.
- `update_collision_data`: Processes collision detection data by loading values from structure fields, performing conditional checks on flags and memory locations, applying bit masking operations, and storing results to specific offsets.
- `frag_movem_moveq_move_btst_beq_bra`: Short code fragment that copies several registers to or from memory, then loads 0 into d5, then copies the memory at an offset from a3 to d0, then tests bit 13 of d0, then branches if the last result was zero, then loads 0 into d2, then jumps to another point in the code.
- `process_position_updates`: Updates position coordinates for multiple structures using table lookups and arithmetic operations, then handles related data processing.
- `update_positions`: Processes position data for multiple structures by updating their coordinates based on table lookups and arithmetic operations, then handles conditional updates and calls related routines.
- `check_and_update`: Tests a value at offset 22 of a structure and branches to a specific location if zero, then compares a word value with another word in the same structure and branches based on the result.
- `update_structure_and_interrupts`: Modifies a structure by updating several fields based on a value at offset 288 of another structure, decrements a byte in a global variable, and updates the INTENA register.
- `frag_lea_jsr_tst_beq_movea_move_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then copies d0 to a1, then copies a1 to a fixed memory address, then copies the memory at an offset from a1 to a fixed memory address, then copies a6 to a fixed memory address, then returns.
- `frag_move_cmp_bhi`: Short code fragment that copies the top of the stack to d0, then compares d0 with a location in the code, then branches if the comparison was higher (unsigned).
- `frag_movea_jmp`: Short code fragment that copies a location in the code to a1, then jumps to the address in a1.
- `compare_and_execute`: Compares a register value with a global constant and branches if the register is greater, otherwise it saves registers, performs several operations including library calls and conditional jumps, then restores registers and returns.
- `store_incoming_pointer_a1`: It saves the pointer value passed in register A1 into a global variable and then returns.
- `process_and_clear`: Loads a value from a global pointer into a register and branches if zero, otherwise it saves registers, makes several library calls with parameters, processes a linked list structure, and clears a field in a data structure before returning.
- `frag_exg_movea_jsr_movem_moveq_rts`: Short code fragment that exchanges a5 and a6, then copies the top of the stack to a0, then calls another routine (2 times in a row), then restores saved registers from the stack, then loads 1 into d0, then returns.
- `handle_patch_operation`: Handles patch operations by managing register contents, performing library calls for system functions, checking conditions against global data, and updating pointers in a linked list structure.
- `frag_move_bra_3`: Short code fragment that copies a4 to the memory at an offset from a3, then copies 1033 to d2, then jumps to another point in the code.
- `process_patch_entry_2`: Reads a value from a global structure, performs conditional checks on multiple flags, and updates linked list pointers based on those conditions.
- `frag_moveq_cmp_blt_ble_bra`: Short code fragment that loads 1 into d0, then compares d6 with d0, then branches if the comparison was less, then loads 7 into d0, then compares d6 with d0, then branches if the comparison was less or equal, then loads 115 into d5, then jumps to another point in the code.
- `process_patch_entry`: Reads a value from a global structure, performs conditional checks on multiple flags, and updates linked list pointers based on those conditions.
- `process_patch_data`: Reads a value from a global structure, performs conditional checks on multiple flags, and updates linked list pointers based on those conditions.
- `update_patch_counter`: Increments a counter in a global variable and updates a linked list structure, then calls multiple library functions to handle patch management and returns a zero value.
- `adjust_and_copy_fields_2`: Adjusts a passed value to be even and subtracts it from a stored value, then copies several fields from one structure to another based on a switch condition.
- `adjust_and_copy_fields`: Adjusts a passed value to be even and subtracts it from a stored value, then copies several fields from one structure to another.
- `frag_movem_movea_jsr_rts`: Short code fragment that saves registers on the stack, then copies a7 to a2, then copies the memory at an offset from a0 to a0, then copies the memory at an offset from a0 to a3, then calls the routine whose address is in a3, then restores saved registers from the stack, then returns.
- `call_indirect_handler`: Invokes the routine stored at a fixed offset from a base pointer and returns.
- `store_offset_adjusted_lookup`: Chooses one of two constant offsets depending on whether a field equals 44, then calls the library routine at offset minus 96.
- `frag_movea_adda_move_cmp_bne_moveq_rts`: Short code fragment that copies d1 to a0, then adds a0 to a0 (2 times in a row), then copies the memory at an offset from a0 to d0, then compares d0 with a location in the code, then branches if the last result was not zero, then loads 255 into d0, then copies d0 to the memory at an offset from a0 (2 times in a row), then returns.
- `frag_movea_jmp_2`: Short code fragment that copies a location in the code to a0, then jumps to the address in a0.
- `update_target_position`: Updates the position of a target object by calculating offsets and storing new coordinates in memory, then sets a flag in a structure before returning.
- `function_epilogue_2`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `link_move_copy`: Links a stack frame, saves registers, copies data from a0 to a3 and from a1 to a2, then calls another routine with the value in a3.
- `frag_move_movea_jsr_movem_unlk_rts`: Short code fragment that copies a2 to the memory at a3, then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then restores saved registers from the stack, then removes the stack frame held in a5, then returns.
- `sum_longword_bytes_masked`: Adds the four bytes of the 32-bit value in the data register together and returns the sum masked to its low three bits.
- `increment_and_link`: Increments a counter at a specific offset in memory, then performs a linked list operation by updating pointers in a data structure.
- `set_bucket_head_record`: Calls an unnamed routine to get a bucket index and makes the given record the head of that bucket.
- `calculate_and_fetch`: Calculates an address based on input parameters, increments a counter, and fetches a value from a calculated location in memory.
- `search_list_for_matching_record`: Walks a linked list starting at the node passed in and stops at the first node whose key field equals the search value.
- `process_result_record_if_present`: Calls a library routine that returns a record pointer.
- `validate_and_dispatch`: Validates byte values at specific offsets in a structure and dispatches to different code paths based on comparison results.
- `frag_move_bsr_addq_movea_moveq_jsr_bra`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies a6 to the stack, then copies a3 to a1, then loads 34 into d0, then copies the memory at an offset from a6 to a6, then calls another routine, then copies the top of the stack to a6, then jumps to another point in the code.
- `frag_move_bsr_addq_movea_moveq_jsr_bra_2`: Short code fragment that copies a3 to the stack, then calls another routine, then adds 4 to a7, then copies a6 to the stack, then copies a3 to a1, then loads 58 into d0, then copies the memory at an offset from a6 to a6, then calls another routine, then copies the top of the stack to a6, then jumps to another point in the code.
- `frag_movea_jsr_movem_rts`: Short code fragment that copies a location in the code to a0, then calls the routine whose address is in a0, then restores saved registers from the stack, then returns.
- `check_and_jump`: Checks a bit in memory, calls a library function if the bit is set, and then jumps to an address stored in memory.
- `frag_move_movea_jsr_cmpi_bne_lea_rts`: Short code fragment that copies d0 to the stack, then copies a location in the code to a0, then calls the routine whose address is in a0, then copies the top of the stack to d1, then compares d1 with 4, then branches if the last result was not zero, then copies d0 to a0, then loads the address of a location in the code into a1, then copies a1 to the memory at an offset from a0, then returns.
- `frag_move_movea_jsr_moveq_rts`: Short code fragment that copies a6 to the stack, then copies a1 to a6, then calls another routine (2 times in a row), then copies 64 to a fixed memory address, then calls another routine, then copies the top of the stack to a6, then loads 1 into d0, then returns.
- `store_argument_and_return_one`: Saves the address-register input into a global variable and returns one.
- `update_table_and_fill_data`: Calls a routine, compares the result with a value at an offset from a table, and if they match and a specific bit is set, fills a block of memory with the constant a fixed address using a loop.
- `frag_lea_jsr_tst_beq_add_rts`: Short code fragment that loads the address of a location in the code into a1, then calls another routine, then tests d0, then branches if the last result was zero, then loads the address of a location in the code into a1, then adds d0 to the memory at a1, then loads the address of a location in the code into a1, then adds d0 to the memory at a1, then returns.
- `frag_cmpi_beq_addq_rts`: Short code fragment that compares the top of the stack with 95970, then branches if the last result was zero, then adds 1 to the memory at an offset from a6, then returns.
- `frag_cmpi_bne_movea_moveq_and_beq_move`: Short code fragment that compares the memory at an offset from a7 with 21264, then branches if the last result was not zero, then copies d3 to a0, then loads 24 into d0, then masks d0 with the memory at an offset from a0, then branches if the last result was zero, then copies the memory at an offset from a0 to the memory at an offset from a0, then jumps to another point in the code.
- `clear_flag_bit_then_call`: Takes a flag word from a library lookup when a configuration bit is set, or from a fixed low-memory address otherwise.
- `frag_move_cmpa_bne_clr_bra`: Short code fragment that copies a location in the code to the stack, then compares a0 with 0, then branches if the last result was not zero, then clears the stack, then copies d2 to the stack, then jumps to another point in the code.
- `frag_move_bra_4`: Short code fragment that copies a location in the code to the stack, then jumps to another point in the code.
- `frag_move_cmpa_bne_clr_bra_2`: Short code fragment that copies a location in the code to the stack, then compares a1 with 0, then branches if the last result was not zero, then clears the stack, then copies d0 to the stack, then jumps to another point in the code.
- `empty_stub_3`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_bra_5`: Short code fragment that copies a location in the code to the stack, then copies 2 to the stack, then jumps to another point in the code.
- `frag_move_cmpi_beq_bra`: Short code fragment that copies a location in the code to the stack, then compares d0 with an address, then branches if the last result was zero, then copies an address to the stack, then jumps to another point in the code.
- `frag_move_bra_6`: Short code fragment that copies a location in the code to the stack, then jumps to another point in the code.
- `compare_and_branch`: Compares a value with data from a linked list and branches based on equality of the comparison result.
- `frag_move_exg_jsr_movem_beq_addq_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then exchanges d0 and a6, then calls another routine, then exchanges d0 and a6, then copies a0 to d0, then restores saved registers from the stack, then branches if the last result was zero, then adds 8 to a7, then returns.
- `function_epilogue_3`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `open_and_compare`: Opens a file using a library call, then compares a value with data from the opened file structure.
- `call_library_vector_636`: Library stub: loads a library base from a global variable and calls the library function at offset minus 636 of that base, returning its result to the caller.
- `frag_movea_cmpi_beq_jmp`: Short code fragment that copies a location in the code to a0, then compares the memory at a0 with 24832, then branches if the last result was zero, then jumps to the address in a0.
- `forward_to_next_routine`: Calls one further routine and returns with no result, adding no other work.
- `allocate_and_copy_string`: Allocates memory using a library function, copies a string from one location to another while counting characters, and then clears a specific bit at a calculated offset before returning the allocated memory block.
- `copy_and_clear_string`: Copies a string backwards from one memory location to another while counting characters, then clears a bit at a calculated offset and jumps to an address.
- `copy_and_clear`: Copies bytes backwards from one memory location to another in a loop, then clears a bit at a calculated offset and jumps to an address.
- `function_epilogue_4`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, removes the stack frame with unlk, then returns to the caller.
- `store_argument_and_return_one_2`: Saves the address-register input into a global variable and returns one.
- `frag_pea_move_rts`: Short code fragment that pushes the address of a location in the code onto the stack, then copies a location in the code to the stack, then returns.
- `call_handler_on_bit_test`: Checks if bit 8 is set in a word at offset 20 of a structure pointed to by a register, and if so, calls a routine through a pointer at an offset from a global variable.
- `call_set_signal`: Library stub: loads its arguments and the exec library base, calls SetSignal and returns its result to the caller.
- `frag_addq_subq_bne_clr_bge_jmp`: Short code fragment that adds 1 to the memory at an offset from a6, then subtracts 1 from the memory at an offset from a0, then branches if the last result was not zero, then clears the memory at an offset from a0, then subtracts 1 from the memory at an offset from a0, then branches if the comparison was greater or equal, then jumps to another point in the code.
- `frag_bmi_subq_bra`: Short code fragment that branches if the last result was negative, then subtracts 1 from the memory at an offset from a0, then jumps to another point in the code.
- `frag_move_movem_movea_jsr_bra`: Short code fragment that copies a0 to the stack, then saves registers on the stack, then copies an address to d7, then copies a fixed memory address to a6, then calls another routine, then restores saved registers from the stack, then copies the top of the stack to a0, then calls another routine, then copies the top of the stack to a0, then jumps to another point in the code.
- `manage_linked_list_entry`: Processes entries in a linked list by updating pointers, clearing a specific bit in a structure, and calling library functions to handle list management operations.
- `manage_linked_list`: Manages a linked list by incrementing a counter, calling a library function, and updating pointers in a structure when a specific bit is cleared.
- `frag_addq_bne_jmp`: Short code fragment that adds 1 to the memory at an offset from a6, then adds 1 to the memory at an offset from a0, then branches if the last result was not zero, then adds 1 to the memory at an offset from a0, then jumps to another point in the code.
- `check_and_call`: Checks if a value is zero, performs bit clearing operations, and calls library functions before jumping to another address.
- `validate_and_call`: Validates stack bounds and a status word, then calls a handler function through a global pointer if validation fails.
- `call_stack_check_handler`: Performs stack-bounds and status-word test, calling a handler through a global pointer when the test fails, then returns.
- `store_library_base_globals`: Copies the second address register and the base register into two global slots and returns the value one.
- `frag_cmpi_beq_jmp`: Short code fragment that compares the memory at an offset from a1 with 2000, then branches if the last result was zero, then jumps to another point in the code.
- `check_and_set_timeout`: Compares a word value at offset 28 from a1 with 9, branches if not equal, then tests a long value at a1 and branches if not zero, finally loads 3000 into a memory location at offset 4 from a1.
- `release_semaphore_and_continue`: Loads a pointer from a table, calls it through a function pointer, then continues execution with a series of moves and comparisons.
- `tiny_movea_rts`: Small routine of 2 instructions that copies a1 to a6, then returns.
- `frag_tst_beq_lea_jsr_moveq_rts`: Short code fragment that tests d0, then branches if the last result was zero, then loads the address of the memory at an offset from a1 into a0, then calls another routine, then loads 1 into d0, then returns.
- `initialize_device_resources`: Allocates memory blocks for device initialization, copies data from a constant table to the first block, clears cache, allocates additional memory for device operations, opens a device, validates device parameters, and sets up device state information.
- `release_resources_and_close_device`: Calls a routine at an offset from a pointer in a global variable, then calls a routine at an offset from a global variable three times to free memory using the address in a6.
- `function_epilogue_5`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `frag_subq_beq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a1, then branches if the last result was zero, then loads 0 into d0, then returns.
- `update_and_validate_data`: Sets a byte value at offset 6 from a1 to 30, saves registers, loads data from a structure, compares it with another value, updates the structure when values don't match, clears a byte at offset 7 from a1, then branches to an exit point.
- `frag_tst_bne_move_bra`: Short code fragment that tests the memory at an offset from a4, then branches if the last result was not zero, then copies 1 to the memory at an offset from a4, then copies the memory at an offset from a6 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_cmpi_bne_move_cmp_bra`: Short code fragment that compares the memory at an offset from a4 with 1, then branches if the last result was not zero, then copies the memory at an offset from a6 to d0, then compares d0 with the memory at an offset from a4, then branches if the last result was not zero, then copies 2 to the memory at an offset from a4, then jumps to another point in the code.
- `validate_and_copy_data`: Checks multiple conditions in a data structure and copies bytes from one location to another when all conditions are met, then updates counters and status flags.
- `frag_cmpi_beq_jmp_2`: Short code fragment that compares the memory at an offset from a1 with 10, then branches if the last result was zero, then jumps to another point in the code.
- `frag_clr_move_movea_jsr_rts`: Short code fragment that clears the memory at an offset from a1 (2 times in a row), then copies a6 to the stack, then copies a fixed memory address to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_movem_jsr_rts`: Short code fragment that saves registers on the stack, then calls another routine, then restores saved registers from the stack, then returns.
- `manage_linked_list_operations`: Validates pointer conditions and memory boundaries before performing linked list node insertion operations, updating pointers in a structure and calling library functions for memory management.
- `frag_subq_move_movea_jmp`: Short code fragment that subtracts 4 from a1, then subtracts 8 from a1, then copies a1 to d0, then copies the memory at a1 (advancing a1) to a0, then copies the memory at a1 to a1, then copies a0 to the memory at a1, then copies a1 to the memory at an offset from a0, then copies d0 to a1, then jumps to another point in the code.
- `call_library_vector_108`: Library stub: loads a library base from a global variable and calls the library function at offset minus 108 of that base, returning its result to the caller.

### lowlevel.library

- `tiny_moveq_rts`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `return_constant_2`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_system_resources_2`: Initializes system resource structures by setting up pointers to various device handles, calling library functions to open devices, configur.
- `initialize_system_resources`: Initializes system resource structures by setting up pointers to various device handles, calling library functions to open devices, configuring timer and interrupt settings, and preparing system state variables.
- `frag_move_movea_jsr_lea_moveq_movem_rts`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a7, then copies a7 to a1, then calls another routine, then loads the address of the memory at an offset from a7 into a7, then copies the memory at an offset from a5 to a1, then calls another routine, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `frag_addq_move_rts`: Short code fragment that adds 1 to the memory at an offset from a6, then copies a6 to d0, then returns.
- `frag_subq_moveq_rts`: Short code fragment that subtracts 1 from the memory at an offset from a6, then loads 0 into d0, then returns.
- `update_display_and_state`: Updates display state information by clearing a bit in a status byte, conditionally setting another bit based on previous value, performing conditional library calls, and managing graphics operations.
- `update_display_state`: Clears bit 0 of a status byte at offset 109, conditionally sets bit 3 based on the previous value, and performs conditional calls to library functions based on bit states.
- `update_structure_byte_via_callback`: Writes a byte from register d1 into a structure at offset 52, then calls a function via a pointer found at offset 52 of a base structure and handles the result.
- `frag_movea_moveq_move_rts`: Short code fragment that copies the memory at an offset from a6 to a0, then loads 0 into d0, then copies the memory at an offset from a0 to d0, then returns.
- `tiny_addq_moveq_rts`: Small routine of 3 instructions that adds 1 to (a1), then loads 0 into d0, then returns.
- `frag_tst_bne_subq_bpl_bra`: Short code fragment that tests d1, then branches if the last result was not zero, then subtracts 1 from the memory at an offset from a5, then branches if the last result was not negative, then jumps to another point in the code.
- `frag_addq_bne_movea_move_jsr_rts`: Short code fragment that adds 1 to the memory at an offset from a5, then branches if the last result was not zero, then copies the memory at an offset from a5 to a1, then copies the memory at an offset from a5 to d0, then calls another routine, then copies d0 to the memory at an offset from a5, then returns.
- `decrement_and_execute`: Decrements a byte value at offset 36 of the structure in a6, and if the result is zero or negative, copies a 32-bit word from a location to another before calling another routine.
- `increment_and_call_if_zero`: Increments a byte value at offset 36 from a6, and if the result becomes zero, copies a 32-bit word from one location to another before calling a routine via a function pointer.
- `check_device_status`: Checks a signed value in a structure and calls a routine based on its sign; if positive, updates a buffer with the result of another call and performs conditional device state management.
- `initialize_device_and_interrupts`: Initializes device structures by setting up pointers and values, calls library functions to open devices, configures interrupt settings, and manages system state variables for device operations.
- `call_library_vector_570`: Library stub: loads a library base from a global variable and calls the library function at offset minus 570 of that base, returning its result to the caller.
- `return_tristate_check_result`: Library code that calls two library functions and returns zero, one or minus one, depending on whether the first and second checks succeed.
- `read_joystick_input_2`: Reads joystick input from hardware registers and stores the result in a structure, setting bits in a status byte based on the input.
- `read_joystick_input`: Reads joystick input from hardware registers and stores the result in a structure, setting bits in a status byte based on the input.
- `frag_or_move_bra`: Short code fragment that merges an address into d7, then copies d7 to the memory at a2, then jumps to another point in the code.
- `set_bit_and_process_input`: Sets bit 1 of a byte at offset 109 in a structure, then performs input processing based on hardware registers and status flags, modifying a global variable and returning its value.
- `set_bit_and_check_input`: Sets bit 30 of the long at a2, computes a value from d5 by combining it with its right-shifted-by-one form, then doubles and quadruples that result to produce two candidate values.
- `initialize_counter_2`: Sets bit 2 of a byte at offset 13 in a structure, modifies registers and memory locations, then calls a system routine before clearing additional bits.
- `clear_bit_and_loop`: Clears a bit in memory, performs a loop that modifies registers and memory locations, then calls a system routine before clearing additional bits and returning.
- `frag_move_bclr_movem_rts`: Short code fragment that copies d7 to the memory at an offset from a2, then clears bit 1 of the memory at an offset from a5, then copies d6 to d0, then restores saved registers from the stack, then returns.
- `frag_cmp_bne_or_move_bra`: Short code fragment that compares d7 with the memory at an offset from a2, then branches if the last result was not zero, then merges an address into d6, then copies 16384 to the memory at a2, then jumps to another point in the code.
- `initialize_counter`: Loads a word value from a global variable, compares it with 4096, and branches if equal.
- `frag_swap_move_bsr_or_ori_bra`: Short code fragment that swaps the halves of d3, then copies d3 to d6, then swaps the halves of d7, then copies an indexed entry from a3 to d7, then calls another routine, then merges d0 into d6, then merges an address into d6, then jumps to another point in the code.
- `update_collision_state`: Updates a collision-related state word at offset 2 of the structure in a2, then checks and modifies a global variable at offset 13 of the same structure based on comparison results.
- `frag_movea_move_andi_or_ori_bra`: Short code fragment that copies the memory at an offset from a5 to a0, then copies the memory at a0 to the memory at an offset from a2, then copies 8202 to d0, then copies d0 to the memory at a2, then masks the memory at an offset from a2 with 191, then merges d7 into d6, then merges an address into d6, then jumps to another point in the code.
- `frag_move_bsr_beq_bra`: Short code fragment that copies 12289 to the memory at a2, then calls another routine, then branches if the last result was zero, then copies 8202 to the memory at a2, then jumps to another point in the code.
- `frag_move_subq_cmp_bge_ori_bra`: Short code fragment that copies d0 to d6, then copies the memory at a2 to d0, then subtracts 1 from d0, then compares d0 with 12288, then branches if the comparison was greater or equal, then copies 12296 to d0, then copies d0 to the memory at a2, then merges an address into d6, then jumps to another point in the code.
- `process_bit_pattern_logic`: Performs bitwise logical operations on a 16-bit value from register d7 including shifts, XOR, AND, and OR operations, then returns the final result in register d1.
- `frag_btst_bne_movea_jmp`: Short code fragment that tests bit 2 of the memory at an offset from a1, then branches if the last result was not zero, then copies the memory at an offset from a1 to a1, then copies the memory at an offset from a1 to a5, then copies the memory at an offset from a1 to a1, then jumps to the address in a5.
- `return_constant_3`: Returns the constant an address in d0 to the caller without any other effect.
- `initialize_gameport`: Initializes gameport hardware by setting up device connections, configuring registers, and managing state flags while handling error conditions through library calls.
- `process_input_event_2`: Handles input events by shifting values, combining data with register contents, comparing memory values against constants, and managing event processing states.
- `process_input_event`: Shifts a value left by 12 bits, combines it with a word from register a3, compares a long value at a0 with a specific constant, and handles input event processing based on the comparison result.
- `frag_cmp_bne_moveq_move_movea_jsr_bra`: Short code fragment that compares d0 with 1, then branches if the last result was not zero, then loads 0 into d0, then copies 61440 to d0, then copies a6 to the stack, then copies the memory at an offset from a6 to a6, then calls another routine, then copies the top of the stack to a6, then calls another routine, then jumps to another point in the code.
- `calculate_lookup_index`: Performs bit shifting operations on data from register a3, calculates an index using memory values and shift operations, then loads a word from a calculated address and stores it at offset 60 of register a3.
- `frag_moveq_move_addq_movem_rts`: Short code fragment that loads 0 into d0, then copies d0 to the memory at an offset from a3, then adds 4 to a7, then loads 1 into d0, then restores saved registers from the stack, then returns.
- `update_linked_list_node`: Calls a routine to retrieve a pointer from a list, then updates a linked list by setting the first element of a structure to the retrieved pointer and setting the second element of that structure to the next pointer in the list, before calling two subsequent routines.
- `handle_keyboard_input`: Reads keyboard data from CIAA_SDR register, processes bit flags, calls a handler routine, and updates memory locations based on comparison results with specific values.
- `frag_btst_bne_move_bra`: Short code fragment that tests bit 7 of d2, then branches if the last result was not zero, then copies d2 to the memory at an offset from a4, then jumps to another point in the code.
- `frag_move_bclr_cmp_bne_ori_subi_bpl_mov`: Short code fragment that copies d2 to d1, then clears bit 7 of d1, then compares d1 with the memory at an offset from a4, then branches if the last result was not zero, then merges 255 into the memory at an offset from a4, then copies d2 to d0, then subtracts 249 from d2, then branches if the last result was not negative, then copies the memory at an offset from a4 to a1, then jumps to another point in the code.
- `call_each_handler_in_list`: Library code that walks a linked list of handler nodes from the given pointer, calling the function at offset 18 of each node until the list ends.
- `frag_move_rts`: Short code fragment that copies the memory at an offset from a6 to d0, then returns.
- `initialize_structure`: Allocates memory for a structure, sets up initial values, copies data to specific offsets, and calls library functions to initialize the structure's state.
- `frag_jsr_movea_exg_moveq_movem_rts`: Short code fragment that calls another routine, then copies 22 to a1, then exchanges d0 and a1, then calls another routine, then loads 0 into d0, then restores saved registers from the stack, then returns.
- `cleanup_structure`: Clears a memory location at offset 80 of register a5, calls library functions to release resources, and returns after performing cleanup operations.
- `function_epilogue_6`: Function exit sequence shared or jumped to by a routine: restores saved registers or drops stack space, then returns to the caller.
- `update_input_state`: Decrements a counter at offset 34 of register a5, resets it when zero, calls a routine to store state information, and compares current input with stored values to detect changes.
- `store_state_and_notify_changes`: Library code that stores a 32-bit state value at offset 46 of the structure, calling a routine first when the top nibble changes from a non-zero value.
- `frag_move_bmi_btst_beq_bne_bset_bra`: Short code fragment that copies the memory at a2 (advancing a2) to d0, then branches if the last result was negative, then copies the memory at a2 (advancing a2) to d1, then tests bit d0 of d2, then branches if the last result was zero, then tests bit d0 of d7, then branches if the last result was not zero, then sets bit 7 of d1, then jumps to another point in the code.
- `frag_move_asl_or_bsr_bra`: Short code fragment that copies the memory at an offset from a5 to the memory at an offset from a5, then copies the memory at an offset from a5 to d0, then shifts d0 left by 8, then merges d1 into d0, then calls another routine, then jumps to another point in the code.
- `post_input_event_message`: Library code that builds an input event record from the code in register D0, setting flag bits when D0 matches a stored value or equals 120, and sends it through library calls.
- `initialize_input_structure`: Initializes a data structure at an allocated memory location with pointers, values, and a function address, then sets up input device handling and coordinate calculations.
- `calculate_coordinates`: Performs arithmetic operations including multiplication, division, and addition on data from memory locations, updates coordinate values in a structure, and copies data between structures.
- `copy_and_iterate_structures`: Copies 48 bytes from a source buffer to a destination structure, updates a pointer at offset 40 of the destination with a value from a third structure, and then enters a loop that calls a function and copies 48 bytes of data for each iteration of a counter.
- `iterate_structure_elements`: If the input pointer is non-zero, it retrieves a secondary structure pointer, updates two bytes at offsets 68 and 69 of the primary structure, and executes a loop sixteen times calling two functions from the secondary structure before calling two final functions.

### freeanim.library

- `tiny_moveq_rts_2`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `return_constant_4`: Returns the constant an address in d0 to the caller without any other effect.

### nonvolatile.library

- `tiny_moveq_rts_3`: Small routine of 2 instructions that loads 255 into d0, then returns.
- `init_nonvolatile_structure`: Initializes a structure pointed to by d0 by storing the a0 and a6 registers at offsets 36 and 40, writes the value 36 to the word at offset 22, then calls the library at offset -558 in a6 twice with pointers from offsets 110 and 64 before calling another routine and returning the structure pointer in d0.
- `load_persistent_data_2`: Initializes persistent data storage by checking a counter at offset 32 of a structure, loading data using library functions when the counter is zero, and updating memory locations at offsets 48 and 52 of the same structure.
- `load_persistent_data`: Checks if a memory location at offset 44 of register a5 is zero, loads data using library functions when needed, and updates state information in the structure.
- `frag_tst_bne_bsr_addq_bclr_move_movem_r`: Short code fragment that tests the memory at an offset from a5, then branches if the last result was not zero, then calls another routine, then adds 1 to the memory at an offset from a5, then clears bit 3 of the memory at an offset from a5, then copies a5 to d0, then restores saved registers from the stack, then returns.
- `decrement_counter`: Decrements a counter in a structure, checks if it reaches zero, and if so, calls other routines to process data and clears bit 3 of the status byte at offset 14 of the structure.
- `frag_tst_beq_bset_moveq_rts`: Short code fragment that tests the memory at an offset from a6, then branches if the last result was zero, then sets bit 3 of the memory at an offset from a6, then loads 0 into d0, then returns.
- `process_structure_data`: Saves registers on the stack, retrieves pointers from a structure, calls library functions to process data, and returns a value from the structure's memory.
- `frag_movea_jsr_move`: Short code fragment that copies the memory at an offset from a5 to a1, then calls another routine, then copies 0 to the memory at an offset from a5.
- `frag_movea_jsr_move_2`: Short code fragment that copies the memory at an offset from a5 to a1, then calls another routine, then copies 0 to the memory at an offset from a5.
- `call_library_vector_414`: Library stub: loads a library base from a global variable and calls the library function at offset minus 414 of that base, returning its result to the caller.
- `return_constant_5`: Returns the constant an address in d0 to the caller without any other effect.
- `process_data_structure`: Processes a data structure by iterating through a buffer, updating pointers and counters, and performing arithmetic operations on values with specific memory access patterns.
- `process_structure_data_3`: Processes a data structure by iterating through a buffer, updating pointers and counters, and performing arithmetic operations on values within the structure.
- `process_structure_data_2`: Processes data in a structure by checking conditions on registers and pointers, calling library functions when specific memory locations are non-zero, and managing linked list operations through pointer manipulations.
- `copy_string_segment`: Copies bytes from a source buffer to a destination buffer in reverse order while checking for null terminators and advancing pointers through memory locations.
- `frag_move_tst_bne_bra`: Short code fragment that copies d3 to the memory at a4 (advancing a4), then tests the memory at a4, then branches if the last result was not zero, then jumps to another point in the code.
- `frag_addq_movem_rts`: Short code fragment that adds 1 to a3, then restores saved registers from the stack, then returns.
- `frag_move_and_beq_moveq_rts`: Short code fragment that copies d2 to d0, then masks d0 with an address, then branches if the last result was zero, then loads 0 into d0, then returns.
- `modify_file_permissions_2`: Modifies file permissions by reading file information, calculating permission values, updating file attributes, and setting protection bits when a condition is satisfied.
- `validate_path_segments_2`: Checks if path segments in two memory locations are valid and not longer than 31 characters, then performs several conditional operations based on the validation results.
- `validate_path_segments`: Checks if path segments in two memory locations are valid and not longer than 31 characters, then performs several conditional operations based on the results.
- `validate_and_process_files`: Validates input parameters for file operations, calls library functions to process files, and updates result values based on conditional checks before returning.
- `frag_suba_move_movem_addq_rts`: Short code fragment that subtracts a2 from a2, then copies a2 to d0, then restores saved registers from the stack, then adds 4 to a7, then returns.
- `free_structure_data`: If a pointer in a0 is not zero, retrieves a pointer from offset -4 of that structure and calls a routine using the library base in a6 to free it.
- `combine_file_operations`: Performs file operations by calling library functions to read and modify file attributes, combines results using bitwise OR operations, and returns the combined value.
- `frag_moveq_move_movem_addq_rts`: Short code fragment that loads 0 into d6, then copies d6 to d0, then restores saved registers from the stack, then adds 8 to a7, then returns.
- `empty_stub_4`: Empty routine: returns to the caller immediately without doing anything.
- `frag_move_movea_clr_rts`: Short code fragment that copies a0 to the stack, then copies d0 to a0, then clears the memory at a0, then clears the memory at an offset from a0, then copies the top of the stack to a0, then returns.
- `empty_stub_5`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_6`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_7`: Empty routine: returns to the caller immediately without doing anything.
- `return_constant_6`: Returns the constant an address in d0 to the caller without any other effect.
- `tiny_clr_rts`: Small routine of 2 instructions that clears (a2)+, then returns.
- `empty_stub_8`: Empty routine: returns to the caller immediately without doing anything.
- `empty_stub_9`: Empty routine: returns to the caller immediately without doing anything.
- `return_constant_7`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_8`: Returns the constant an address in d0 to the caller without any other effect.
- `return_constant_9`: Returns the constant an address in d0 to the caller without any other effect.
- `handle_file_operations_2`: Handles file operations by managing memory allocation, performing system calls to retrieve file information, and processing data through a series of conditional branches.
- `frag_moveq_bra`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_moveq_move_movea_movem_rts`: Short code fragment that loads 0 into d0, then copies d0 to d3, then copies the top of the stack to a0, then copies d3 to the memory at a0 (advancing a0), then copies d0 to the memory at a0 (advancing a0), then restores saved registers from the stack, then returns.
- `initialize_nvram`: Initializes non-volatile RAM storage by setting up a data structure, checking for valid pointers, and performing memory operations including copying data from a table to a buffer and calling a routine with a pointer to that buffer.
- `initialize_library_3`: Initializes a library routine by calling a function with a parameter, then checks if another global variable is non-zero before proceeding to initialize a table entry.
- `initialize_library`: Initializes a library routine by calling a function with a parameter, then checks if another global variable is non-zero before proceeding to call additional functions.
- `frag_move_beq_moveq_movea_jsr_rts`: Short code fragment that copies the memory at an offset from a5 to d1, then branches if the last result was zero, then copies a6 to the stack, then loads 0 into d0, then copies d0 to the memory at an offset from a5, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the top of the stack to a6, then returns.
- `frag_move_moveq_beq_tst_bne_bra`: Short code fragment that copies d7 to the stack, then loads 0 into d7, then copies the memory at an offset from a6 to d1, then branches if the last result was zero, then tests the memory at a0, then branches if the last result was not zero, then tests the memory at a1, then branches if the last result was not zero, then jumps to another point in the code.
- `read_and_process_data`: Reads data from files using library calls, processes the data through multiple operations including memory allocation and file handling, and returns a pointer to processed data.
- `frag_move_jsr_movea_moveq_bra`: Short code fragment that copies d5 to d1, then calls another routine, then copies d7 to a1, then copies the memory just below a1 (moving a1 down) to d0, then copies the memory at an offset from a5 to a6, then calls another routine, then copies the memory at an offset from a5 to a6, then loads 0 into d7, then jumps to another point in the code.
- `frag_move_jsr_movem_rts`: Short code fragment that copies d5 to d1, then calls another routine, then copies d6 to d1, then calls another routine, then copies a3 to d1, then calls another routine, then restores saved registers from the stack, then copies d7 to d0, then copies the top of the stack to d7, then returns.
- `validate_input_data`: Checks input data from two pointers for zero values and performs validation steps, updating a global variable with different return codes based on error conditions.
- `manage_library_calls`: Manages library function calls by executing multiple system routines, checking return values for specific error conditions, and updating global state variables based on operation results.
- `process_file_operations_2`: Processes file operations by copying data from input to output buffers, performing conditional jumps based on comparison results, and calling library functions for file operations.
- `check_library_errors`: Performs multiple comparisons of a register value against specific constants, branches to different locations based on equality results, and sets a global variable to a fixed value before branching to another location.
- `conditional_library_calls`: Performs conditional checks on register values before calling library functions, manages register states during execution, and branches based on comparison results.
- `frag_move_beq_jsr_movem_rts`: Short code fragment that copies d5 to d1, then branches if the last result was zero, then calls another routine, then copies d6 to d1, then calls another routine, then restores saved registers from the stack, then copies d7 to d0, then copies the top of the stack to d7, then returns.
- `frag_movem_moveq_move_beq_tst_bne_bra`: Short code fragment that saves registers on the stack, then loads 0 into d7, then copies the memory at an offset from a6 to d1, then branches if the last result was zero, then tests the memory at a0, then branches if the last result was not zero, then tests the memory at a1, then branches if the last result was not zero, then jumps to another point in the code.
- `dispatch_library_sequence`: Reads a base pointer from offset 44 of the structure in a5, calls the library routine at offset -126, then branches to a second block when the result is zero that calls the routines at offsets -84, -126, -72, -90, -126, -72, and -126 in sequence, returning the final result in d0.
- `enumerate_and_copy_files`: Enumerates files in a directory, copies file data to buffers, performs comparisons between file attributes, and advances pointers through memory locations during processing.
- `frag_lea_tst_beq_move_jsr_movem_rts`: Short code fragment that loads the address of the memory at an offset from a7 into a7, then tests d3, then branches if the last result was zero, then copies d4 to d1, then calls another routine, then restores saved registers from the stack, then returns.
- `update_file_attributes`: Updates file attributes by reading file information, modifying permission bits in a structure, and setting new file times using library functions.
- `handle_library_errors`: Handles library errors by checking error codes against specific constants, managing conditional branches based on file attribute checks, and handling different error conditions with appropriate returns.
- `process_file_operations`: Allocates memory, calls library functions for file operations, handles conditional branches based on file attribute checks, and manages data processing with a loop that continues until certain conditions are met.
- `call_library_vector_126`: Library stub: loads a library base from a global variable and calls the library function at offset minus 126 of that base, returning its result to the caller.
- `process_file_entries`: Processes file entries by calling library functions for file operations, handles conditional branches based on file attribute checks, and accumulates results in a register.
- `call_library_vector_90`: Library stub: loads a library base from a global variable and calls the library function at offset minus 90 of that base, returning its result to the caller.
- `modify_file_permissions`: Modifies file permissions by reading file information, calculating permission values, updating file attributes, and setting protection bits using multiple library calls.
- `frag_lea_moveq_jsr_movea_rts`: Short code fragment that loads the address of a location in the code into a1, then loads 0 into d0, then calls another routine, then copies d0 to a1, then calls another routine, then loads 0 into d0, then returns.

### CrM.library

- `return_constant_10`: Returns the constant an address in d0 to the caller without any other effect.
- `validate_and_compare_strings_2`: Validates data by copying from one memory location to another, performs a comparison with a fixed value, and branches based on the result of that comparison.
- `copy_and_validate_data`: Copies data from one memory location to another, performs a comparison with a fixed value, and branches based on the result of that comparison before continuing execution.
- `frag_cmpi_beq_move_jsr_bra`: Short code fragment that compares the memory at a0 (advancing a0) with 112, then branches if the last result was zero, then copies d7 to the stack, then copies an address to d7, then calls another routine, then copies the top of the stack to d7, then jumps to another point in the code.
- `handle_file_operations`: Handles file operations by copying data from input to output buffers, performing conditional jumps based on comparison results, and calling library functions for additional processing.
- `increment_counter_and_clear_flag`: The routine increments a 16-bit counter stored at an offset from a pointer in A6 and clears a single bit in a byte at another offset from the same pointer.
- `frag_subq_bne_btst`: Short code fragment that subtracts 1 from the memory at an offset from a6, then branches if the last result was not zero, then tests bit 3 of the memory at an offset from a6, then branches if the last result was not zero.
- `return_constant_11`: Returns the constant an address in d0 to the caller without any other effect.
- `restore_stub_release_library`: If the saved stub still jumps to one of two known routines, it writes back the saved bytes, then clears the cache, closes the library, frees the memory block and removes the library entry.
- `frag_bset_rts`: Short code fragment that sets bit 3 of the memory at an offset from a6, then returns.
- `frag_jsr_bra`: Short code fragment that calls another routine, then jumps to another point in the code.
- `fall_through_entry`: Entry point part-way through straight-line code: runs one instruction (moveq) and then falls through into the code that follows, with no return of its own.
- `match_crm_library_signature`: Looks up a library base through the system and checks the memory at the returned entry for the text CrM.library and a register-save opcode.
- `decrement_countdown_clear_cache`: Decrements a 16-bit countdown in the library record and calls a library routine to clear the processor cache.
- `advance_countdown_then_callback`: Decrements a byte countdown in the record and returns early while it is not yet zero.
- `decrement_value_loop`: This library routine decrements a 16-bit value in d6 in a loop until it reaches negative one.
- `copy_and_process_data`: Copies data from one memory location to another based on a counter, processes the copied data by shifting and subtracting values, then performs conditional operations on the processed data depending on a status flag.
- `tiny_move_rts`: Small routine of 2 instructions that copies d3 to d6, then returns.
- `shift_and_process_bits`: Processes bit manipulation operations including shifts and comparisons, uses loop counters for iterations, and handles conditional branching based on comparison results during data processing.
- `frag_moveq_bsr_bcs_add_bra_2`: Short code fragment that loads 14 into d4, then loads 5 into d1, then calls another routine, then branches if the carry flag is set, then loads 14 into d1, then calls another routine, then adds d0 to d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_5`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 1 into d1, then loads 1 into d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_6`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 2 into d1, then loads 3 into d4, then jumps to another point in the code.
- `frag_bsr_bcs_moveq_bra_7`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 4 into d1, then loads 7 into d4, then jumps to another point in the code.
- `calculate_shifted_value`: Calculates a shifted value through a series of arithmetic operations including addition, comparison with constants, and conditional branching to different execution paths.
- `frag_bsr_bcs_moveq_bra_8`: Short code fragment that calls another routine, then branches if the carry flag is set, then loads 5 into d1, then loads 0 into d2, then jumps to another point in the code.
- `shift_and_process_bits_2`: Processes bit manipulation operations including shifts and comparisons, uses loop counters for iterations, and handles conditional branching.
- `shift_and_loop`: Decrements a word counter in d7, branches back to the beginning of the routine if it's not zero, otherwise loads 16 into d7 and performs a series of bit shifts on d6 before returning.
- `tiny_lsr_rts_2`: Small routine of 2 instructions that shifts d6 right by 1, then returns.
- `lookup_table_masked_value_3`: Computes an offset from input word, fetches a 16-bit entry from a global table at that offset, and returns the result masked with an unmodified input mask.
- `empty_stub_10`: Empty routine: returns to the caller immediately without doing anything.
- `allocate_and_free_memory`: Allocates a memory block of 1248 bytes using system call, calls another routine with the allocated block, and then frees the memory block using system call.
- `frag_adda_move_moveq_sub_lsr_bra`: Short code fragment that adds d1 to a1, then adds d2 to a2, then copies the memory just below a2 (moving a2 down) to d0, then copies the memory just below a2 (moving a2 down) to d6, then loads 16 into d7, then subtracts d0 from d7, then shifts d6 right by d7, then copies d0 to d7, then loads 16 into d3, then jumps to another point in the code.
- `search_bitstream_for_value_2`: Iterates through a bitstream by unpacking bits from a longword into a 16-bit value and comparing it against a sequence of 16-bit words in a buffer.
- `frag_moveq_move_jmp_2`: Short code fragment that loads 255 into d0, then copies a location in the code to d0, then loads 0 into d1, then jumps to another point in the code.
- `initialize_and_fill_tables`: Initializes tables by clearing memory locations, fills data into arrays using loop counters, and performs bit manipulation operations on values before storing results.
- `lookup_table_masked_value_4`: Computes an offset from input word, fetches a 16-bit entry from a global table at that offset, and returns the result masked with an unmodified input mask.
- `fill_two_tables_2`: The routine calls another routine to obtain a count, then fills a short table with that many values returned by the same routine, accumulating the values.
- `fill_accumulated_code_tables_2`: Sets the first table entry to zero, then runs fifteen steps that accumulate counts from a source array into running sums, writing those sums into two tables at each index to prepare offsets for the symbol decoder.
- `empty_stub_11`: Empty routine: returns to the caller immediately without doing anything.
- `validate_library_header`: Checks a library header for specific signature values and sets flags based on bit tests, returning an identifier indicating the library version or features.
- `process_memory_blocks`: Validates memory block boundaries and performs bit manipulation operations including shifts and comparisons, handling conditional branching based on bit tests.
- `increment_and_compare`: Increments a counter value, performs byte arithmetic operations, and branches based on the result of those operations before returning to a previous location in the code.
- `copy_and_allocate_string`: Calculates string length, allocates memory block of specified size, copies data from input string to allocated block, and returns a pointer to the allocated block.
- `frag_moveq_bra_2`: Short code fragment that loads 0 into d0, then jumps to another point in the code.
- `frag_lea_bra`: Short code fragment that loads the address of the memory at an offset from a5 into a0, then jumps to another point in the code.
- `frag_movea_cmp_beq_tst_bne_moveq_rts`: Short code fragment that copies the memory at a0 to a0, then compares d0 with the memory at an offset from a0, then branches if the last result was zero, then tests the memory at a0, then branches if the last result was not zero, then loads 0 into d0, then returns.
- `return_constant_12`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_movem_bsr_beq_lea_bra`: Short code fragment that saves registers on the stack, then calls another routine, then branches if the last result was zero, then loads the address of the memory at an offset from a5 into a1, then jumps to another point in the code.
- `frag_movea_cmpa_beq_tst_bne_moveq_bra`: Short code fragment that copies the memory at a1 to a1, then compares a0 with the memory at a1, then branches if the last result was zero, then tests the memory at a1, then branches if the last result was not zero, then loads 0 into d0, then jumps to another point in the code.
- `copy_and_deallocate`: Copies data from one memory location to another, clears a specified number of bytes, then frees the original memory block using system call.
- `process_and_xor_data`: Processes pairs of words from two arrays by XORing and adding values, with conditional operations that depend on array contents and loop counters.
- `xor_and_add_data`: Processes pairs of words from two arrays by XORing and adding values, with conditional operations that depend on array contents and loop counters, similar to routine R8 but with different data flow.
- `frag_movem_moveq_move_beq_add_bra`: Short code fragment that saves registers on the stack, then loads 0 into d0, then loads 0 into d1, then copies the memory at a0 (advancing a0) to d0, then branches if the last result was zero, then adds d0 to d1, then adds d1 to d1 (2 times in a row), then jumps to another point in the code.
- `frag_move_andi_lsl_add_movem_rts`: Short code fragment that copies d1 to d0, then masks d0 with 65520, then masks d1 with 15, then shifts d1 left by 4, then adds d1 to d0, then restores saved registers from the stack, then returns.
- `handle_library_operation`: Processes library commands based on a word value in d0, managing control flow and calling other routines conditionally, with specific handling for values 1, 2, and 3.
- `handle_library_operations`: Compares register values against specific constants, calls other routines conditionally, and manages control flow with multiple conditional branches based on comparison results.
- `frag_addq_moveq_move_beq_movea_bsr_bra`: Short code fragment that adds 4 to a7, then loads 3 into d0, then copies d0 to the top of the stack, then copies the memory at an offset from a5 to d0, then branches if the last result was zero, then copies d0 to a0, then copies the memory at an offset from a0 to d0, then calls another routine, then jumps to another point in the code.
- `frag_tst_beq_lea_bsr_bne_addq_bra`: Short code fragment that tests d2, then branches if the last result was zero, then loads the address of a location in the code into a0, then loads the address of a location in the code into a1, then calls another routine, then branches if the last result was not zero, then adds 4 to a7, then jumps to another point in the code.
- `handle_and_return`: Decrements a long counter in d0, branches back to the beginning if it's not zero, otherwise restores registers from stack, calls two routines, and returns with a value loaded into d0.
- `initialize_library_2`: Initializes a library by opening and closing libraries, clearing memory, and setting up data structures before returning a status value.
- `frag_addq_bsr_moveq_bra`: Short code fragment that adds 4 to a7, then calls another routine, then loads 0 into d0, then jumps to another point in the code.
- `open_intuition_library`: Opens the intuition.library using OldOpenLibrary, calls a function from the library if it succeeds, then closes it with CloseLibrary.
- `open_and_initialize_library`: Saves registers to the stack, opens a library using a fixed string reference, stores the result in memory, and returns with conditional branching based on the operation's success.
- `close_library_and_cleanup`: Closes a library and performs cleanup operations based on conditional checks, then returns a status value.
- `process_password_input`: Copies input data from a source pointer to a local buffer, performs validation checks on the copied data, and updates a global status flag based on comparison results.
- `handle_password_validation`: Handles password validation by checking counter values, performing conditional branches based on comparison results, and managing string references for user interface messages.
- `frag_lea_move_subq_andi_movea_bsr_bclr`: Short code fragment that loads the address of the memory at an offset from a0 into a4, then copies the memory at an offset from a3 to d0, then subtracts 2 from d0, then masks an indexed entry from a1 with 15, then copies a1 to a0, then copies a4 to a1, then calls another routine, then clears bit 5 of the memory at a3, then loads 5 into d0, then jumps to another point in the code.
- `validate_and_compare_strings`: Performs bit testing operations, manages stack pointers for function calls, compares byte values from different memory locations, and handles conditional branching based on comparison results.
- `process_and_xor_data_2`: Processes pairs of words from two arrays by XORing and adding values, with conditional operations that depend on array contents and loop counters for iterations.
- `frag_addq_bra`: Short code fragment that adds 4 to a7, then jumps to another point in the code.
- `frag_movem_suba_moveq_bsr_tst_rts`: Short code fragment that saves registers on the stack, then subtracts a1 from a1, then loads 6 into d0, then calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `frag_movem_movea_suba_moveq_bsr_tst_rts`: Short code fragment that saves registers on the stack, then copies a0 to a1, then subtracts a0 from a0, then loads 7 into d0, then calls another routine, then restores saved registers from the stack, then tests d0, then returns.
- `frag_movem_movea_clr_cmpi_beq_tst_rts`: Short code fragment that saves registers on the stack, then copies a0 to a2, then clears the top of the stack, then compares d0 with 6, then branches if the last result was zero, then compares d0 with 7, then branches if the last result was zero, then restores saved registers from the stack, then tests d0, then returns.
- `allocate_memory_block`: Allocates memory using AllocMem, initializes various fields in the allocated block, and processes a parameter list to set additional values.
- `frag_move_bra_7`: Short code fragment that copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_cmp_ble_bra`: Short code fragment that copies 32766 to d0, then compares d1 with d0, then branches if the comparison was less or equal, then copies d0 to d1, then copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_move_bra_8`: Short code fragment that copies d1 to the memory at an offset from a5, then jumps to another point in the code.
- `frag_movea_bsr_beq_move_bra`: Short code fragment that copies a5 to a0, then calls another routine, then branches if the last result was zero, then copies a5 to the top of the stack, then jumps to another point in the code.
- `frag_move_beq_movea_bsr_jsr_bra`: Short code fragment that copies a1 to d0, then branches if the last result was zero, then copies a1 to a5, then copies a5 to a0, then calls another routine, then copies a5 to a1, then copies 76 to d0, then copies a fixed memory address to a6, then calls another routine, then jumps to another point in the code.
- `initialize_resource_allocation`: Allocates multiple memory blocks for resource management, sets up parameters based on configuration flags, and performs calculations for memory sizing.
- `frag_movea_bsr_moveq_rts`: Short code fragment that copies a5 to a0, then calls another routine, then loads 0 into d0, then returns.
- `free_allocated_resources`: Frees multiple allocated memory blocks in a specific order, clearing their pointers after each free operation.
- `update_memory_structure`: Updates memory-related fields in a data structure based on bit flags and input values, then stores computed results into specific offsets of the structure.
- `empty_stub_12`: Empty routine: returns to the caller immediately without doing anything.
- `frag_subq_move_sub_bne_rts`: Short code fragment that subtracts 1 from d7, then copies the memory at a0 (advancing a0) to d0, then copies the memory at a0 to d1, then copies d1 to d2, then subtracts d0 from d2, then copies d2 to the memory at a0 (advancing a0), then copies d1 to d0, then subtracts 1 from d7, then branches if the last result was not zero, then returns.
- `populate_pointer_table`: Populates a table of pointers with calculated offsets from a base address and returns a success indicator.
- `return_constant_13`: Returns the constant an address in d0 to the caller without any other effect.
- `frag_move_movea_cmpi_bcs_jsr_rts`: Short code fragment that copies a6 to the stack, then copies a fixed memory address to a6, then compares the memory at an offset from a6 with 37, then branches if the carry flag is set, then calls another routine, then copies the top of the stack to a6, then returns.
- `initialize_memory_table`: Initializes a memory table with zero values and sets up pointers for data processing, then performs a series of operations including clearing registers and managing memory offsets before returning.
- `compare_memory_data`: Compares memory data by reading word values from a table, performing byte comparisons, and managing register contents while handling conditional branches based on comparison results.
- `frag_adda_suba_bra`: Short code fragment that adds the memory at an offset from a7 to a0, then subtracts a2 from a2, then jumps to another point in the code.
- `compare_memory_blocks`: Compares memory blocks by performing byte-by-byte comparisons, handling conditional branches based on comparison results, and managing loop counters for block traversal.
- `frag_suba_sub_cmp_bgt_bra`: Short code fragment that subtracts a1 from a6, then subtracts a6 from d7, then compares d7 with d3, then branches if the comparison was greater, then jumps to another point in the code.
- `frag_sub_cmp_ble_cmpa_blt_move_movea_br`: Short code fragment that subtracts d2 from d7, then compares d7 with d3, then branches if the comparison was less or equal, then compares a1 with a6, then branches if the comparison was less, then copies d7 to d3, then copies d0 to a4, then copies the memory just below a5 (moving a5 down) to d4, then copies the memory just below a5 (moving a5 down) to d5, then jumps to another point in the code.
- `frag_moveq_bra_3`: Short code fragment that loads 0 into d3, then jumps to another point in the code.
- `handle_input_event`: Processes input events by reading from memory locations, performing comparisons, and handling conditional branches based on event data and system state.
- `encode_data_stream`: Processes data by copying word values between memory locations in pairs, handling bit manipulation and arithmetic operations while managing counters and offsets.
- `update_hash_table_entries_3`: Updates hash table entries by reading from memory locations, performing arithmetic operations including multiplication and bit shifting, and writing modified values back to specific offsets.
- `update_hash_entry`: Updates a hash table entry by reading from one location and writing to another based on computed offsets, with conditional checks and counter updates.
- `update_hash_table_entry`: Updates a hash table entry by reading from one location, clearing it, comparing with another value, and conditionally writing back a modified version.
- `update_hash_table_entries_2`: Updates hash table entries with data from memory locations, performs comparisons between values, and manages a counter value during the update process.
- `frag_move_bra_9`: Short code fragment that copies d0 to an indexed entry from a4, then jumps to another point in the code.
- `frag_move_bra_10`: Short code fragment that copies d0 to an indexed entry from a3, then jumps to another point in the code.
- `frag_move_bra_11`: Short code fragment that copies d0 to an indexed entry from a3, then copies d0 to an indexed entry from a4, then jumps to another point in the code.
- `frag_movem_move_bra`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `update_hash_table_entries`: Updates entries in two hash tables based on comparison results, clears specific entries, and manages a counter value.
- `call_function_with_parameters`: Saves registers to the stack, prepares parameters for a function call, executes a function through a function pointer, and handles conditional branching based on the function's return value.
- `frag_movem_move_moveq_bra`: Short code fragment that restores saved registers from the stack, then copies 97 to the memory at an offset from a7, then loads 1 into d7, then jumps to another point in the code.
- `frag_move_bra_12`: Short code fragment that copies 110 to the memory at an offset from a7, then jumps to another point in the code.
- `copy_word_pairs_2`: Copies word values from one memory location to another in pairs, processing 15 such pairs, then copies 8 long words from a second source to a destination.
- `frag_moveq_move_lea_tst_rts`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d1, then loads the address of the memory at an offset from a7 into a7, then tests d0, then returns.
- `bitwise_shift_and_store`: Performs bitwise operations including left shift, OR with a register value, adds to a counter, compares with a constant, and stores the result in memory.
- `copy_word_pairs`: Copies word values from one memory location to another in pairs, processing 15 such pairs, then copies 8 long words from a second source to a destination, and finally performs bitwise operations on data from a global structure.
- `perform_bitwise_operations`: Performs bitwise operations including clearing bits, calling helper routines for calculations, and managing pointer arithmetic with conditional execution paths based on register values.
- `calculate_weighted_sum_2_2`: Processes a sequence of word values from a memory location, accumulates their sum in a counter, and performs bitwise operations on the result with a register value.
- `function_epilogue_7`: Function exit sequence shared or jumped to by a routine: puts the result in d0, restores saved registers or drops stack space, then returns to the caller.
- `calculate_weighted_sum_2`: Processes a sequence of word values from a memory location, accumulates their sum in a counter, and performs bitwise operations on the result before returning it.
- `initialize_arrays`: Initializes arrays by copying word values from an input buffer to a target location, managing counters and handling special cases when no values are copied, and then performs additional operations on the initialized data.
- `initialize_and_adjust_arrays`: Initializes memory locations with specific values, performs loop operations to adjust weighted values in arrays, and manages bit shifting operations based on input parameters.
- `frag_movem_moveq_lsr_roxl_dbra_rts`: Short code fragment that saves registers on the stack, then loads 14 into d7, then loads 0 into d2, then shifts d5 right by 1, then rotates d2 left through the extend flag by 1, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `update_array_elements_2`: Iterates through an array to find minimum values, updates specific elements by decrementing and incrementing their values, and performs bit manipulation operations on array entries.
- `frag_move_clr_bra`: Short code fragment that copies d0 to the memory at a3 (advancing a3), then clears the memory at a3 (advancing a3), then jumps to another point in the code.
- `frag_tst_subq_bra`: Short code fragment that tests the memory at a3 (advancing a3), then subtracts 1 from the memory at a3 (advancing a3), then jumps to another point in the code.
- `update_array_elements`: Iterates through an array to find minimum values, updates specific elements by decrementing and incrementing their values, and performs bit shifts on data at the end of the routine.
- `frag_add_dbra_movem_rts`: Short code fragment that adds d0 to d0, then loops back while counting down d7, then restores saved registers from the stack, then returns.
- `calculate_weighted_sum`: Calculates a weighted sum by iterating through arrays, performing arithmetic operations, and accumulating results based on loop conditions.
- `frag_move_add_mulu_movem_rts`: Short code fragment that copies d1 to d0, then adds d0 to d0, then adds an indexed entry from a3 to d2, then copies d2 to d0, then adds d0 to d0, then copies an indexed entry from a4 to d0, then multiplies d0 by d1 (unsigned), then adds d5 to d0, then restores saved registers from the stack, then returns.
- `frag_movem_moveq_move_dbra_rts`: Short code fragment that saves registers on the stack, then loads 0 into d0, then copies 262 to d6, then copies d0 to the memory at a0 (advancing a0), then loops back while counting down d6, then copies d0 to the memory at a0 (advancing a0), then restores saved registers from the stack, then returns.
- `initialize_collision_data`: Initializes collision-related data structures by clearing memory regions and setting up pointers, then processes collision detection parameters based on movement vectors.
- `process_collision_data`: Reads collision data from a table using a index from d0, compares it with a value in d2, and if they match, processes the data by loading bytes from a buffer and updating registers accordingly.
- `frag_moveq_movea_move_suba_bra`: Short code fragment that loads 2 into d3, then copies d0 to a4, then copies the memory at a0 (advancing a0) to d5 (2 times in a row), then copies the memory at a0 (advancing a0) to d4, then copies d4 to d6, then copies the memory at an offset from a7 to a2, then copies a0 to d1, then subtracts a2 from a0, then jumps to another point in the code.
- `frag_adda_suba_bra_2`: Short code fragment that adds the memory at an offset from a7 to a0, then subtracts a2 from a2, then jumps to another point in the code.
- `compare_byte_sequences`: Compares byte sequences from two memory locations using a loop that decrements a counter and checks for equality, then branches back to the beginning of the comparison loop.
- `frag_suba_sub_cmp_bgt_bra_2`: Short code fragment that subtracts a1 from a6, then subtracts a6 from d7, then compares d7 with d3, then branches if the comparison was greater, then jumps to another point in the code.
- `process_data_entries`: Processes data entries by performing arithmetic operations on word values, comparing results with constants, and branching based on comparison outcomes.
- `frag_sub_bpl_add_rts`: Short code fragment that subtracts the memory at an offset from a7 from d2, then branches if the last result was not negative, then adds the memory at an offset from a7 to d2, then returns.
- `frag_movem_moveq_move_bsr_movea_bra`: Short code fragment that saves registers on the stack, then loads 1 into d3, then copies a4 to d2, then calls another routine, then copies d2 to d0, then restores saved registers from the stack, then copies d0 to a4, then copies d3 to the memory at an offset from a7, then jumps to another point in the code.
- `process_bitwise_operations`: Processes bitwise operations on a memory location by shifting bits, performing comparisons, and storing results while managing a counter that decrements through a loop.
- `update_bitwise_values`: Updates bitwise values through shift operations and comparisons, managing data flow between registers and memory locations.
- `process_bitwise_operations_2`: Processes bitwise operations on a memory location by shifting bits, performing comparisons, and storing results while managing a counter that tracks operation progress.
- `frag_subi_cmpi_bgt_moveq_add_bra`: Short code fragment that subtracts 32 from d0, then compares d0 with 511, then branches if the comparison was greater, then loads 10 into d3, then adds d0 to d0, then jumps to another point in the code.
- `shift_and_process_data`: Performs bitwise operations including left shift, OR with a register value, adds to a counter, compares with a constant, and stores the result.
- `frag_subq_cmpi_bgt_moveq_lsl_addq_bra`: Short code fragment that subtracts 2 from d0, then compares d0 with 3, then branches if the comparison was greater, then loads 4 into d3, then shifts d0 left by 2, then adds 1 to d0, then jumps to another point in the code.
- `frag_subq_cmpi_bgt_moveq_lsl_addq_bra_2`: Short code fragment that subtracts 4 from d0, then compares d0 with 15, then branches if the comparison was greater, then loads 7 into d3, then shifts d0 left by 3, then adds 3 to d0, then jumps to another point in the code.
- `process_data_blocks`: Processes data blocks by performing bitwise shifts and operations, manages loop counters and memory addresses, and handles conditional execution based on comparison results with global variables.
- `update_hash_table_values`: Updates hash table values by reading from memory locations, performing arithmetic operations including multiplication and bit shifting, and writing modified values back to specific offsets with conditional logic.
- `update_table_entries_2`: Updates table entries by copying word values between memory locations, performing arithmetic operations on byte data, and updating index values based on comparisons.
- `clear_and_update_table`: Clears table entries and updates them by copying word values from one location to another, performing comparisons, and storing updated values based on conditional checks.
- `manage_table_entries`: Manages table entries by copying word values from one location to another, performing arithmetic operations on byte data, and updating indexed table entries.
- `frag_move_bra_13`: Short code fragment that copies d0 to an indexed entry from a4, then jumps to another point in the code.
- `frag_move_bra_14`: Short code fragment that copies d0 to an indexed entry from a3, then jumps to another point in the code.
- `frag_move_bra_15`: Short code fragment that copies d0 to an indexed entry from a3, then copies d0 to an indexed entry from a4, then jumps to another point in the code.
- `frag_movem_move_bra_2`: Short code fragment that saves registers on the stack, then copies the memory at an offset from a7 to d0, then jumps to another point in the code.
- `update_table_entries`: Updates indexed table entries based on comparison results and manages data flow between multiple tables using indexed addressing modes.
- `frag_addq_tst_beq_bchg_bra`: Short code fragment that adds 1 to the memory at an offset from a7, then tests the memory at an offset from a7, then branches if the last result was zero, then flips bit 1 of a fixed memory address, then jumps to another point in the code.
- `execute_function_call`: Executes a function call by saving registers on the stack, preparing parameters, and invoking a routine through a function pointer.
- `frag_movem_move_moveq_bra_2`: Short code fragment that restores saved registers from the stack, then copies 97 to the memory at an offset from a7, then loads 1 into d7, then jumps to another point in the code.
- `manage_memory_allocation`: Saves register contents to stack, adjusts pointers, compares values, and updates a global memory counter if the comparison result is less than or equal.
- `frag_move_bra_16`: Short code fragment that copies 110 to the memory at an offset from a7, then jumps to another point in the code.
- `update_and_store_word`: Increments a pointer, calls another routine, swaps and shifts a value before storing two words at an address, then conditionally adjusts the address and stores it in a global variable.
- `frag_moveq_move_lea_tst_rts_2`: Short code fragment that loads 0 into d0, then copies the memory at an offset from a7 to d2, then copies the memory at an offset from a7 to d1, then loads the address of the memory at an offset from a7 into a7, then tests d0, then returns.
- `frag_movem_movea_subq_lsl_adda_moveq_bs`: Short code fragment that saves registers on the stack, then copies a0 to a6, then copies a6 to a5, then subtracts 1 from d7, then shifts d7 left by 2, then adds d7 to a5, then loads 252 into d5, then calls another routine, then restores saved registers from the stack, then returns.
- `sort_table_elements`: Performs sorting operations on table elements using comparison and swapping logic with recursive subdivision of data ranges.
- `frag_movem_movea_bsr_bra`: Short code fragment that saves registers on the stack, then copies a2 to a5, then calls another routine, then restores saved registers from the stack, then copies a3 to a6, then jumps to another point in the code.

### Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:game

- `frag_movem_lea_movea_jsr_move_beq`: Short code fragment that saves registers on the stack, then loads the address of a location in the code into a1, then copies a fixed memory address to a6, then calls another routine, then copies d0 to a6, then copies a6 to d0, then branches if the last result was zero, then calls another routine.

### Speedball 2 - Brutal Deluxe CD32 (1995)(Renegade)(AGA)[CD32 rip].adf:bootblock

- `boot_entry`: Disk boot block code run by Kickstart at boot: finds the dos.library resident module and returns its entry so the system boots AmigaDOS from this disk.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_7`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.

### run-time segment (code the game unpacked, copied or loaded; carved from reference-run RAM)

- `undecodable_bytes_8`: Undecodable bytes (unverified code): the bytes at this entry do not decode as valid 68000 code, so the decompiler stopped here and no behaviour is claimed.
